using System.Text.Json;
using Confluent.Kafka;

namespace CargoRouter.Service;

/// <summary>Publishes a reroute command, updates the shipment and writes the audit record.</summary>
public sealed class RerouteDecider : IDisposable
{
    private readonly Repository _repository;
    private readonly Settings _settings;
    private readonly ILogger<RerouteDecider> _log;
    private readonly IProducer<string, string> _producer;

    public RerouteDecider(Repository repository, Settings settings, ILogger<RerouteDecider> log)
    {
        (_repository, _settings, _log) = (repository, settings, log);
        _producer = new ProducerBuilder<string, string>(
            new ProducerConfig { BootstrapServers = settings.KafkaBootstrapServers }).Build();
    }

    public void Act(ShipmentRecord shipment, Recommendation advice)
    {
        var previousRoute = shipment.CurrentRoute;
        var newRoute = advice.NewRoute;
        _log.LogInformation("Rerouting {Id} | {Old} -> {New}", shipment.ShipmentId, previousRoute, newRoute);

        var command = JsonSerializer.Serialize(new
        {
            shipmentId = shipment.ShipmentId,
            driverId = shipment.DriverId,
            previousRoute,
            recommendedRoute = newRoute,
            riskScore = advice.NewRisk,
            trigger = advice.Trigger,
            issuedAt = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() / 1000.0, // epoch seconds, as Java writes it
        });
        _producer.Produce(_settings.KafkaOutboundTopic,
            new Message<string, string> { Key = shipment.ShipmentId, Value = command });

        shipment.CurrentRoute = newRoute;
        shipment.Status = "REROUTED";
        _repository.Reroute(shipment, new RouteDecision
        {
            ShipmentId = shipment.ShipmentId,
            DriverId = shipment.DriverId,
            PreviousRoute = previousRoute,
            NewRoute = newRoute,
            PreviousRisk = advice.PreviousRisk,
            NewRisk = advice.NewRisk,
            Trigger = advice.Trigger,
        });
    }

    public void Dispose()
    {
        _producer.Flush(TimeSpan.FromSeconds(10));
        _producer.Dispose();
    }
}

/// <summary>Scheduled loop: monitor, assess, predict, act. Fixed delay, so cycles never overlap.</summary>
public sealed class AgenticLoop(Repository repository, Router router,
    RerouteDecider decider, Settings settings, ILogger<AgenticLoop> log) : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stopping)
    {
        while (!stopping.IsCancellationRequested)
        {
            try
            {
                await CycleAsync(stopping);
            }
            catch (Exception error) when (!stopping.IsCancellationRequested)
            {
                log.LogError(error, "Agent cycle failed");
            }
            await Task.Delay(settings.AgentIntervalMs, stopping);
        }
    }

    private async Task CycleAsync(CancellationToken cancel)
    {
        var shipments = repository.MonitoredShipments();
        if (shipments.Count == 0) return;
        log.LogInformation("Agent cycle started - evaluating {Count} shipment(s)", shipments.Count);
        foreach (var shipment in shipments) await EvaluateAsync(shipment, cancel);
        log.LogInformation("Agent cycle complete.");
    }

    private async Task EvaluateAsync(ShipmentRecord shipment, CancellationToken cancel)
    {
        var route = shipment.CurrentRoute;
        if (string.IsNullOrWhiteSpace(route))
        {
            log.LogWarning("Shipment {Id} has no current route - skipping", shipment.ShipmentId);
            return;
        }

        var advice = await router.RecommendAsync(route, shipment.ShipmentId, cancel);
        if (advice is not null) decider.Act(shipment, advice);
    }
}

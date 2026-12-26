using System.Text.Json;
using Confluent.Kafka;

namespace CargoRouter;

public sealed record AssessmentResult(double RiskScore, string Trigger);

public interface IRiskAssessor
{
    Task<AssessmentResult> ScoreAsync(string[] waypoints, CancellationToken cancel = default);
}

/// <summary>Route risk: the worst single waypoint dominates.</summary>
public sealed class RiskAssessor(WeatherMonitor weather) : IRiskAssessor
{
    public async Task<AssessmentResult> ScoreAsync(string[] waypoints, CancellationToken cancel = default)
    {
        var (maxRisk, worstCode, worstWind) = (0.0, 0, 0.0);
        var worstCity = waypoints.Length > 0 ? waypoints[0] : "UNKNOWN";
        foreach (var city in waypoints)
        {
            var report = await weather.AssessAsync(city.Trim(), cancel);
            if (report.RiskScore > maxRisk)
                (maxRisk, worstCity, worstCode, worstWind) = (report.RiskScore, city, report.WeatherCode, report.WindSpeedKph);
        }
        return new AssessmentResult(maxRisk, BuildTrigger(worstCode, worstWind, worstCity));
    }

    private static string BuildTrigger(int code, double wind, string city)
    {
        var condition = code switch
        {
            >= 95 => "THUNDERSTORM",
            >= 85 => "SNOW_SHOWERS",
            >= 80 => "RAIN_SHOWERS",
            >= 71 => "HEAVY_SNOW",
            >= 51 => "RAIN",
            >= 45 => "FOG",
            _ => wind > 80 ? "HIGH_WINDS" : "CLEAR",
        };
        return $"WEATHER_{condition}@{city.ToUpperInvariant().Replace(' ', '_')}";
    }
}

/// <summary>Ranks alternative routes with a min-heap; O(k log k).</summary>
public sealed class RouteRanker(IRiskAssessor assessor, IShipmentAggregator aggregator, ILogger<RouteRanker> log)
{
    private const double HoursPerHop = 1.5;

    public async Task<RouteCandidate?> RankAsync(string shipmentId, string currentRoute, int baselineHops,
        CancellationToken cancel = default)
    {
        // Ties go to the candidate offered first, as in Java's PriorityQueue.
        var heap = new PriorityQueue<RouteCandidate, (double, int)>();
        var order = 0;
        foreach (var waypoints in aggregator.BuildAlternatives(currentRoute))
        {
            var assessment = await assessor.ScoreAsync(waypoints, cancel);
            var candidate = new RouteCandidate(shipmentId, waypoints, assessment.RiskScore,
                (waypoints.Length - baselineHops) * HoursPerHop);
            heap.Enqueue(candidate, (candidate.CompositeScore, order++));
        }
        if (!heap.TryDequeue(out var best, out _)) return null;
        log.LogInformation("Best alternative for {Id}: {Route} (score={Score})",
            shipmentId, best.WaypointsAsString(), best.CompositeScore);
        return best;
    }
}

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

    public void Act(ShipmentRecord shipment, RouteCandidate best, double currentRisk, string trigger)
    {
        var improvement = currentRisk - best.WeatherRisk;
        if (improvement < _settings.MinImprovementThreshold)
        {
            _log.LogInformation("Reroute skipped for {Id} - improvement {Improvement} below threshold",
                shipment.ShipmentId, improvement);
            return;
        }

        var previousRoute = shipment.CurrentRoute;
        var newRoute = string.Join(",", best.Waypoints);
        _log.LogInformation("Rerouting {Id} | {Old} -> {New}", shipment.ShipmentId, previousRoute, newRoute);

        var command = JsonSerializer.Serialize(new
        {
            shipmentId = shipment.ShipmentId,
            driverId = shipment.DriverId,
            previousRoute,
            recommendedRoute = newRoute,
            riskScore = best.WeatherRisk,
            trigger,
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
            PreviousRisk = currentRisk,
            NewRisk = best.WeatherRisk,
            Trigger = trigger,
        });
    }

    public void Dispose()
    {
        _producer.Flush(TimeSpan.FromSeconds(10));
        _producer.Dispose();
    }
}

/// <summary>Scheduled loop: monitor, assess, predict, act. Fixed delay, so cycles never overlap.</summary>
public sealed class AgenticLoop(Repository repository, IRiskAssessor assessor, RouteRanker ranker,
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
        var waypoints = route.Split(',');

        var assessment = await assessor.ScoreAsync(waypoints, cancel);
        log.LogInformation("Shipment {Id} - current route risk: {Risk} ({Trigger})",
            shipment.ShipmentId, assessment.RiskScore, assessment.Trigger);
        if (assessment.RiskScore < settings.RiskThreshold) return;

        var best = await ranker.RankAsync(shipment.ShipmentId, route, waypoints.Length, cancel);
        if (best is null)
        {
            log.LogWarning("No alternative routes found for shipment {Id}", shipment.ShipmentId);
            return;
        }
        decider.Act(shipment, best, assessment.RiskScore, assessment.Trigger);
    }
}

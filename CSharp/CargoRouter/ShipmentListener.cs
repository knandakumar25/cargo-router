using System.Text.Json;
using Confluent.Kafka;

namespace CargoRouter;

/// <summary>Kafka consumer: validates cargo events, builds the initial route and stores the shipment.</summary>
public sealed class ShipmentListener(Repository repository, ShipmentAggregator aggregator, Settings settings,
    ILogger<ShipmentListener> log) : BackgroundService
{
    protected override Task ExecuteAsync(CancellationToken stopping) => Task.Run(() => Consume(stopping), stopping);

    private void Consume(CancellationToken stopping)
    {
        using var consumer = new ConsumerBuilder<Ignore, string>(new ConsumerConfig
        {
            BootstrapServers = settings.KafkaBootstrapServers,
            GroupId = settings.KafkaGroupId,
            AutoOffsetReset = Enum.Parse<AutoOffsetReset>(settings.KafkaAutoOffsetReset, ignoreCase: true),
        }).Build();
        consumer.Subscribe(settings.KafkaInboundTopic);
        try
        {
            while (!stopping.IsCancellationRequested)
            {
                try
                {
                    Handle(consumer.Consume(stopping).Message.Value);
                }
                catch (Exception error) when (error is not OperationCanceledException)
                {
                    log.LogError("Dropping unprocessable message: {Error}", error.Message);
                }
            }
        }
        catch (OperationCanceledException)
        {
            // shutting down
        }
        consumer.Close();
    }

    private void Handle(string payload)
    {
        using var document = JsonDocument.Parse(payload);
        var message = document.RootElement;

        var shipmentId = Text(message, "shipmentId");
        if (string.IsNullOrWhiteSpace(shipmentId))
        {
            log.LogWarning("Dropping shipment with null/empty ID");
            return;
        }
        var origin = Text(message, "originWarehouse");
        var destination = Text(message, "destinationStore");
        if (origin is null || destination is null)
        {
            log.LogWarning("Dropping shipment {Id} - missing origin or destination", shipmentId);
            return;
        }
        if (repository.FindShipment(shipmentId) is not null) return; // duplicate event

        var route = aggregator.BuildInitialRoute(origin, destination);
        var products = message.TryGetProperty("products", out var list) && list.ValueKind == JsonValueKind.Array
            ? string.Join(",", list.EnumerateArray().Select(p => p.ToString()))
            : "";
        repository.AddShipment(new ShipmentRecord
        {
            ShipmentId = shipmentId,
            OriginWarehouse = origin,
            DestinationStore = destination,
            DriverId = Text(message, "driverId")!, // NOT NULL in the table
            Products = products,
            TotalQuantity = int.TryParse(Text(message, "totalQuantity"), out var quantity) ? quantity : 0,
            CurrentRoute = route,
        });
        log.LogInformation("Persisted shipment {Id} with route: {Route}", shipmentId, route);
    }

    /// <summary>Accepts strings and numbers, as Jackson does for String fields.</summary>
    private static string? Text(JsonElement message, string name) =>
        !message.TryGetProperty(name, out var value) || value.ValueKind == JsonValueKind.Null ? null
        : value.ValueKind is JsonValueKind.String or JsonValueKind.Number ? value.ToString()
        : throw new FormatException($"{name} must be a string");
}

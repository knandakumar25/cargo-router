namespace CargoRouter.Service;

public sealed class ShipmentRecord
{
    public required string ShipmentId { get; set; }
    public required string OriginWarehouse { get; set; }
    public required string DestinationStore { get; set; }
    public required string DriverId { get; set; }
    public required string Products { get; set; }
    public int TotalQuantity { get; set; }
    public required string CurrentRoute { get; set; }
    public string Status { get; set; } = "ACTIVE"; // ACTIVE, REROUTED or DELIVERED
    public DateTime CreatedAt { get; set; } = DateTime.UtcNow;
    public DateTime LastUpdatedAt { get; set; } = DateTime.UtcNow;
}

public sealed class RouteDecision
{
    public long Id { get; set; }
    public required string ShipmentId { get; set; }
    public required string DriverId { get; set; }
    public required string PreviousRoute { get; set; }
    public required string NewRoute { get; set; }
    public double PreviousRisk { get; set; }
    public double NewRisk { get; set; }
    public required string Trigger { get; set; }
    public DateTime DecidedAt { get; set; } = DateTime.UtcNow;
}

using Microsoft.Data.Sqlite;
using Microsoft.EntityFrameworkCore;

namespace CargoRouter.Service;

public sealed class CargoContext(DbContextOptions<CargoContext> options) : DbContext(options)
{
    public DbSet<ShipmentRecord> Shipments => Set<ShipmentRecord>();
    public DbSet<RouteDecision> Decisions => Set<RouteDecision>();

    protected override void OnModelCreating(ModelBuilder model)
    {
        model.Entity<ShipmentRecord>().ToTable("shipment_record").HasKey(s => s.ShipmentId);
        model.Entity<RouteDecision>().ToTable("route_decision");
    }

    // SQLite drops the DateTimeKind; restore UTC so JSON keeps the trailing Z.
    protected override void ConfigureConventions(ModelConfigurationBuilder configuration) =>
        configuration.Properties<DateTime>().HaveConversion<UtcConverter>();

    private sealed class UtcConverter() : Microsoft.EntityFrameworkCore.Storage.ValueConversion.ValueConverter<DateTime, DateTime>(
        value => value, value => DateTime.SpecifyKind(value, DateTimeKind.Utc));
}

/// <summary>In-memory SQLite storage. One open connection keeps the database alive; a lock serialises access.</summary>
public sealed class Repository : IDisposable
{
    private readonly SqliteConnection _connection = new("Data Source=:memory:");
    private readonly DbContextOptions<CargoContext> _options;
    private readonly Lock _lock = new();

    public Repository()
    {
        _connection.Open();
        _options = new DbContextOptionsBuilder<CargoContext>().UseSqlite(_connection).Options;
        using var db = new CargoContext(_options);
        db.Database.EnsureCreated();
    }

    public ShipmentRecord? FindShipment(string id) => Run(db => db.Shipments.Find(id));

    /// <summary>ACTIVE shipments followed by REROUTED ones.</summary>
    public List<ShipmentRecord> MonitoredShipments() => Run(db => new[] { "ACTIVE", "REROUTED" }
        .SelectMany(status => db.Shipments.Where(s => s.Status == status).ToList())
        .ToList());

    public void AddShipment(ShipmentRecord record) => Run(db =>
    {
        db.Shipments.Add(record);
        return db.SaveChanges();
    });

    public void Reroute(ShipmentRecord shipment, RouteDecision decision) => Run(db =>
    {
        shipment.LastUpdatedAt = DateTime.UtcNow;
        db.Shipments.Update(shipment);
        db.Decisions.Add(decision);
        return db.SaveChanges();
    });

    /// <summary>Newest first.</summary>
    public List<RouteDecision> Decisions(string shipmentId) => Run(db => db.Decisions
        .Where(d => d.ShipmentId == shipmentId)
        .OrderByDescending(d => d.DecidedAt)
        .ToList());

    private T Run<T>(Func<CargoContext, T> work)
    {
        lock (_lock)
        {
            using var db = new CargoContext(_options);
            return work(db);
        }
    }

    public void Dispose() => _connection.Dispose();
}

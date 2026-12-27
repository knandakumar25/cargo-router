using CargoRouter;
using CargoRouter.Service;

var builder = WebApplication.CreateBuilder(args);
builder.Logging.AddFilter("Microsoft", LogLevel.Warning);
builder.Logging.AddFilter("System", LogLevel.Warning);

var settings = Settings.FromEnvironment();
builder.WebHost.UseUrls($"http://0.0.0.0:{settings.ServerPort}");

builder.Services.AddSingleton(settings);
builder.Services.AddSingleton(new HttpClient { Timeout = TimeSpan.FromSeconds(10) });
builder.Services.AddSingleton<Repository>();
builder.Services.AddSingleton<IWeatherSource>(services => new WeatherMonitor(
    services.GetRequiredService<HttpClient>(), settings.WeatherApiUrl,
    services.GetRequiredService<ILogger<WeatherMonitor>>()));
builder.Services.AddSingleton(services => new Router(
    services.GetRequiredService<IWeatherSource>(), services.GetRequiredService<ILogger<RouteRanker>>())
{
    RiskThreshold = settings.RiskThreshold,
    MinImprovement = settings.MinImprovementThreshold,
});
builder.Services.AddSingleton<RerouteDecider>();
builder.Services.AddHostedService<ShipmentListener>();
builder.Services.AddHostedService<AgenticLoop>();

var app = builder.Build();

app.MapGet("/shipment/active", (Repository repository) => repository.MonitoredShipments());
app.MapGet("/shipment/{id}/route", (string id, Repository repository) =>
    repository.FindShipment(id) is { } record ? Results.Ok(record) : Results.NotFound());
app.MapGet("/shipment/{id}/decisions", (string id, Repository repository) => repository.Decisions(id));

app.Run();

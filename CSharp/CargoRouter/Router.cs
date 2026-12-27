using Microsoft.Extensions.Logging;

namespace CargoRouter;

/// <summary>A route worth switching to.</summary>
public sealed record Recommendation(string PreviousRoute, string NewRoute, double PreviousRisk, double NewRisk, string Trigger);

/// <summary>
/// The library's entry point. Routes are comma-separated city names, such as
/// "Chicago,Indianapolis,Louisville,Nashville".
/// </summary>
public sealed class Router
{
    private readonly ShipmentAggregator _aggregator = new();
    private readonly RiskAssessor _assessor;
    private readonly RouteRanker _ranker;

    /// <param name="weather">Where weather comes from; see <see cref="WeatherMonitor"/> for Open-Meteo.</param>
    /// <param name="logger">Optional.</param>
    public Router(IWeatherSource weather, ILogger<RouteRanker>? logger = null)
    {
        _assessor = new RiskAssessor(weather);
        _ranker = new RouteRanker(_assessor, _aggregator, logger);
    }

    /// <summary>Routes scoring below this are kept.</summary>
    public double RiskThreshold { get; init; } = 0.65;

    /// <summary>How much lower an alternative's risk must be.</summary>
    public double MinImprovement { get; init; } = 0.10;

    /// <summary>A route between two cities or warehouse IDs.</summary>
    public string BuildRoute(string? originId, string? destinationId) =>
        _aggregator.BuildInitialRoute(originId, destinationId);

    /// <summary>Scores a route.</summary>
    public Task<AssessmentResult> AssessAsync(string route, CancellationToken cancel = default) =>
        _assessor.ScoreAsync(route.Split(','), cancel);

    /// <summary>Null if the route is below the threshold or no alternative is enough of an improvement.</summary>
    public async Task<Recommendation?> RecommendAsync(string route, string shipmentId = "",
        CancellationToken cancel = default)
    {
        var current = await AssessAsync(route, cancel);
        if (current.RiskScore < RiskThreshold) return null;
        var best = await _ranker.RankAsync(shipmentId, route, route.Split(',').Length, cancel);
        if (best is null || current.RiskScore - best.WeatherRisk < MinImprovement) return null;
        return new Recommendation(route, string.Join(",", best.Waypoints), current.RiskScore, best.WeatherRisk,
            current.Trigger);
    }
}

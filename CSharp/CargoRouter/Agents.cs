using Microsoft.Extensions.Logging;

namespace CargoRouter;

public sealed record AssessmentResult(double RiskScore, string Trigger);

public interface IRiskAssessor
{
    Task<AssessmentResult> ScoreAsync(string[] waypoints, CancellationToken cancel = default);
}

/// <summary>Route risk: the worst single waypoint dominates.</summary>
public sealed class RiskAssessor(IWeatherSource weather) : IRiskAssessor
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
public sealed class RouteRanker(IRiskAssessor assessor, IShipmentAggregator aggregator, ILogger<RouteRanker>? log = null)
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
        log?.LogInformation("Best alternative for {Id}: {Route} (score={Score})",
            shipmentId, best.WaypointsAsString(), best.CompositeScore);
        return best;
    }
}

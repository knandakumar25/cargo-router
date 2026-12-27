namespace CargoRouter;

/// <summary>CompositeScore = weatherRisk * 0.70 + normalised delay * 0.30; lower is better.</summary>
public sealed record RouteCandidate(string ShipmentId, string[] Waypoints, double WeatherRisk, double EstimatedDelayHrs)
{
    public double CompositeScore { get; } =
        (WeatherRisk * 0.70) + (Math.Clamp(EstimatedDelayHrs, 0.0, 24.0) / 24.0 * 0.30);

    public string WaypointsAsString() => string.Join(" → ", Waypoints);
}

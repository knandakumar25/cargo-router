using Microsoft.Extensions.Logging.Abstractions;

namespace CargoRouter.Tests;

public class RouteRankerTests
{
    private sealed class FakeAggregator(List<string[]> alternatives) : IShipmentAggregator
    {
        public List<string[]> BuildAlternatives(string currentRoute) => alternatives;
    }

    private sealed class FakeAssessor(Func<string[], double> risk) : IRiskAssessor
    {
        public Task<AssessmentResult> ScoreAsync(string[] waypoints, CancellationToken cancel = default) =>
            Task.FromResult(new AssessmentResult(risk(waypoints), "TEST"));
    }

    private static RouteRanker Ranker(List<string[]> alternatives, Func<string[], double> risk) =>
        new(new FakeAssessor(risk), new FakeAggregator(alternatives), NullLogger<RouteRanker>.Instance);

    private static string[] Route(string letters) => [.. letters.Select(c => c.ToString())];

    private static double Composite(double risk, int count, int baseline) =>
        risk * 0.70 + Math.Clamp((count - baseline) * 1.5, 0.0, 24.0) / 24.0 * 0.30;

    [Theory]
    [InlineData("")]
    [InlineData("Chicago")]
    [InlineData(" ")]
    public async Task EmptyOrSingleWaypointReturnsNull(string route) =>
        Assert.Null(await Ranker([], _ => 0).RankAsync("SHP-EMPTY", route, 1));

    [Theory]
    [InlineData(new[] { 2 })]
    [InlineData(new[] { 2, 4 })]
    [InlineData(new[] { 2, 3, 4, 5 })]
    [InlineData(new[] { 2, 3, 4, 5, 6, 7, 8, 9 })]
    public async Task PowerOfTwoCandidatesWithIdenticalRiskPopMinimumScore(int[] lengths)
    {
        var candidates = lengths.Select(n => Route("ABCDEFGHI"[..n])).ToList();

        var best = await Ranker(candidates, _ => 0.5).RankAsync("SHP-HEAP", "X,Y,Z", 3);

        Assert.NotNull(best);
        Assert.Equal(lengths.Min(n => Composite(0.5, n, 3)), best.CompositeScore, 1e-9);
        Assert.Equal(0.5, best.WeatherRisk, 1e-9);
    }

    [Fact]
    public async Task VaryingRiskReturnsLowestCompositeScore()
    {
        var risks = new Dictionary<string, double> { ["ABC"] = 0.9, ["ADE"] = 0.1, ["AFGH"] = 0.5 };
        var candidates = risks.Keys.Select(Route).ToList();

        var best = await Ranker(candidates, w => risks[string.Concat(w)]).RankAsync("SHP-RISK", "X,Y,Z", 3);

        Assert.Equal(0.1, best!.WeatherRisk, 1e-9);
    }

    [Fact]
    public async Task SingleAlternativeIsAlwaysReturned()
    {
        var only = Route("ABC");

        var best = await Ranker([only], _ => 0.75).RankAsync("SHP-SOLO", "X,Y,Z", 3);

        Assert.Equal(only, best!.Waypoints);
    }
}

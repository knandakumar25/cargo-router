namespace CargoRouter.Tests;

public class RouterTests
{
    private const string Route = "Chicago,Indianapolis,Louisville,Nashville";

    private sealed class Storm(string city) : IWeatherSource
    {
        public Task<WeatherReport> AssessAsync(string name, CancellationToken cancel = default) =>
            Task.FromResult(new WeatherReport(name, WeatherCode: 95, RiskScore: name == city ? 0.9 : 0));
    }

    [Fact]
    public async Task RecommendsSaferRouteAroundStorm()
    {
        var advice = await new Router(new Storm("Indianapolis")).RecommendAsync(Route);
        Assert.NotNull(advice);
        Assert.NotEqual("Indianapolis", advice.NewRoute.Split(',')[1]);
        Assert.Equal("WEATHER_THUNDERSTORM@INDIANAPOLIS", advice.Trigger);
        Assert.True(advice.NewRisk < advice.PreviousRisk);
    }

    [Theory]
    [InlineData("")]
    [InlineData("Chicago")]
    public async Task KeepsRouteWhenNothingIsBetter(string stormCity) =>
        Assert.Null(await new Router(new Storm(stormCity)).RecommendAsync(Route));

    [Fact]
    public void BuildsRoute() =>
        Assert.EndsWith("Nashville", new Router(new Storm("")).BuildRoute("Chicago", "Nashville"));
}

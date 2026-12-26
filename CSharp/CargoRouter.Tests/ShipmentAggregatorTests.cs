namespace CargoRouter.Tests;

public class ShipmentAggregatorTests
{
    private const string Chicago = "d5566b15-b071-4acf-8e8e-c98433083b2d";
    private const string Nashville = "50d33715-4c77-4dd9-8b9d-ff1ca372a2a2";
    private const string FullRoute = "Chicago,Indianapolis,Louisville,Nashville";

    private readonly ShipmentAggregator _aggregator = new();

    [Theory]
    [InlineData("")]
    [InlineData("Chicago")]
    [InlineData(" ")]
    public void AlternativesForEmptyOrSingleWaypointAreEmpty(string route) =>
        Assert.Empty(_aggregator.BuildAlternatives(route));

    [Fact]
    public void AlternativesForValidRouteAreNotEmpty() =>
        Assert.NotEmpty(_aggregator.BuildAlternatives("Chicago,Nashville"));

    [Fact]
    public void AlternativesDoNotRepeatCurrentFirstHop()
    {
        var alternatives = _aggregator.BuildAlternatives(FullRoute);
        Assert.NotEmpty(alternatives);
        Assert.All(alternatives, alt => Assert.NotEqual("Indianapolis", alt[1]));
    }

    [Fact]
    public void AlternativesShareOriginAndDestination() =>
        Assert.All(_aggregator.BuildAlternatives(FullRoute), alt =>
        {
            Assert.Equal("Chicago", alt[0]);
            Assert.Equal("Nashville", alt[^1]);
        });

    [Theory]
    [InlineData(null)]
    [InlineData("")]
    public void ResolveCityDefaultsForNullOrEmpty(string? id) => Assert.Equal("Chicago", _aggregator.ResolveCity(id));

    [Theory]
    [InlineData("a")]
    [InlineData("ab")]
    [InlineData("abc")]
    [InlineData("abcd")]
    [InlineData("abcde")]
    public void ResolveCityDefaultsForShortId(string id) => Assert.Equal("Chicago", _aggregator.ResolveCity(id));

    [Theory]
    [InlineData(Chicago, "Chicago")]
    [InlineData("c42f0de8-b4f0-4167-abd1-ae79e5e18eea", "Dallas")]
    [InlineData("b145f396-de9b-42f1-9cc9-f5b52c3a941c", "Atlanta")]
    [InlineData("f4372224-759f-43b3-bc83-ca6106bba1af", "Los Angeles")]
    [InlineData(Nashville, "Nashville")]
    [InlineData("172eb8f3-1033-4fb6-b66b-d0df09df3161", "Houston")]
    [InlineData("65e4544d-42ae-4751-9580-bdcb90e5fcda", "Denver")]
    [InlineData("745bee4e-710c-4538-8df1-5c146e1092a6", "Philadelphia")]
    public void ResolveCityMapsKnownCatalogId(string id, string city) => Assert.Equal(city, _aggregator.ResolveCity(id));

    [Theory]
    [InlineData(null, Nashville)]
    [InlineData(Chicago, null)]
    [InlineData(null, null)]
    public void InitialRouteWithNullFieldsDoesNotThrow(string? origin, string? destination) =>
        Assert.NotEmpty(_aggregator.BuildInitialRoute(origin, destination));

    [Theory]
    [InlineData(Chicago, Nashville, "Chicago", "Nashville")]
    [InlineData("c42f0de8-b4f0-4167-abd1-ae79e5e18eea", "172eb8f3-1033-4fb6-b66b-d0df09df3161", "Dallas", "Houston")]
    public void InitialRouteStartsAndEndsCorrectly(string origin, string destination, string first, string last)
    {
        var hops = _aggregator.BuildInitialRoute(origin, destination).Split(',');
        Assert.Equal(first, hops[0]);
        Assert.Equal(last, hops[^1]);
    }

    [Fact]
    public void InitialRouteHasAtLeastTwoHops() =>
        Assert.True(_aggregator.BuildInitialRoute(Chicago, Nashville).Split(',').Length >= 2);
}

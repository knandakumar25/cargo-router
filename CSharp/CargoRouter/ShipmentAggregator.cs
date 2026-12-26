namespace CargoRouter;

public interface IShipmentAggregator
{
    List<string[]> BuildAlternatives(string currentRoute);
}

/// <summary>Builds multi-hop routes from a static corridor graph and resolves warehouse IDs to cities.</summary>
public sealed class ShipmentAggregator : IShipmentAggregator
{
    private const string DefaultCity = "Chicago";

    private static readonly Dictionary<string, string[]> SegmentIndex = new()
    {
        ["Chicago"] = ["Indianapolis", "Milwaukee", "St. Louis"],
        ["Indianapolis"] = ["Louisville", "Columbus", "Cincinnati"],
        ["Louisville"] = ["Nashville", "Lexington", "Cincinnati"],
        ["Nashville"] = ["Atlanta", "Memphis", "Knoxville"],
        ["Atlanta"] = ["Charlotte", "Birmingham", "Savannah"],
        ["Memphis"] = ["Little Rock", "Jackson", "Nashville"],
        ["Dallas"] = ["Oklahoma City", "Austin", "Houston"],
        ["Houston"] = ["San Antonio", "Baton Rouge", "Austin"],
        ["Denver"] = ["Albuquerque", "Colorado Springs", "Salt Lake City"],
        ["Salt Lake City"] = ["Las Vegas", "Boise", "Denver"],
        ["Los Angeles"] = ["San Diego", "Las Vegas", "Phoenix"],
        ["Seattle"] = ["Portland", "Boise", "Spokane"],
        ["New York"] = ["Philadelphia", "Boston", "Newark"],
        ["Philadelphia"] = ["Baltimore", "New York", "Pittsburgh"],
        ["Pittsburgh"] = ["Cleveland", "Columbus", "Philadelphia"],
        ["Columbus"] = ["Indianapolis", "Cleveland", "Pittsburgh"],
        ["Cleveland"] = ["Pittsburgh", "Detroit", "Columbus"],
        ["Detroit"] = ["Cleveland", "Chicago", "Toledo"],
        ["Milwaukee"] = ["Chicago", "Madison", "Green Bay"],
        ["St. Louis"] = ["Kansas City", "Memphis", "Chicago"],
        ["Kansas City"] = ["St. Louis", "Omaha", "Wichita"],
    };

    // Warehouse/store UUID prefixes -> city
    private static readonly Dictionary<string, string> WaypointCatalog = new()
    {
        ["d5566b"] = "Chicago",
        ["c42f0d"] = "Dallas",
        ["b145f3"] = "Atlanta",
        ["f43722"] = "Los Angeles",
        ["50d337"] = "Nashville",
        ["172eb8"] = "Houston",
        ["65e454"] = "Denver",
        ["745bee"] = "Philadelphia",
    };

    public string BuildInitialRoute(string? originId, string? destinationId)
    {
        var origin = ResolveCity(originId);
        var destination = ResolveCity(destinationId);
        var path = FindPath(origin, destination, [], 8);
        return string.Join(",", path.Count > 0 ? path : [origin, destination]);
    }

    /// <summary>Alternative routes, each using a different first hop from the origin.</summary>
    public List<string[]> BuildAlternatives(string currentRoute)
    {
        var waypoints = currentRoute.Split(',');
        List<string[]> alternatives = [];
        if (waypoints.Length < 2) return alternatives;

        var origin = waypoints[0].Trim();
        var destination = waypoints[^1].Trim();

        foreach (var via in SegmentIndex.GetValueOrDefault(origin, []))
        {
            if (via == waypoints[1].Trim()) continue;
            List<string> path = [origin, via];
            var remainder = FindPath(via, destination, [origin, via], 6);
            // remainder repeats earlier cities; kept as is to match the Java output.
            path.AddRange(remainder.Count > 0 ? remainder.Skip(1) : [destination]);
            alternatives.Add([.. path]);
        }
        return alternatives;
    }

    /// <summary>Depth-first search; returns an empty list if unreachable within depth.</summary>
    private static List<string> FindPath(string current, string destination, List<string> visited, int depth)
    {
        if (current == destination) return [.. visited, destination];
        if (depth == 0) return [];
        foreach (var next in SegmentIndex.GetValueOrDefault(current, []))
        {
            if (visited.Contains(next)) continue;
            var result = FindPath(next, destination, [.. visited, current], depth - 1);
            if (result.Count > 0) return result;
        }
        return [];
    }

    public string ResolveCity(string? locationId)
    {
        if (string.IsNullOrWhiteSpace(locationId)) return DefaultCity;
        if (SegmentIndex.ContainsKey(locationId)) return locationId;
        if (locationId.Length < 6) return DefaultCity;
        if (WaypointCatalog.TryGetValue(locationId[..6].ToLowerInvariant(), out var city)) return city;

        var first = locationId.Replace('-', ' ').Trim().Split(' ')[0];
        return first[..1].ToUpperInvariant() + first[1..].ToLowerInvariant();
    }
}

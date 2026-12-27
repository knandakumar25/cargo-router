using System.Globalization;
using System.Text.Json;
using Microsoft.Extensions.Logging;

namespace CargoRouter;

public sealed record WeatherReport(string Location, double WindSpeedKph = 0, int WeatherCode = 0, double RiskScore = 0);

/// <summary>Supplies the weather for a city. Implement it to replace Open-Meteo.</summary>
public interface IWeatherSource
{
    Task<WeatherReport> AssessAsync(string city, CancellationToken cancel = default);
}

/// <summary>Live weather per waypoint city from Open-Meteo (no API key required).</summary>
public sealed class WeatherMonitor(HttpClient http, string apiUrl = WeatherMonitor.OpenMeteoUrl,
    ILogger<WeatherMonitor>? log = null) : IWeatherSource
{
    public const string OpenMeteoUrl = "https://api.open-meteo.com/v1/forecast";

    private static readonly Dictionary<string, (double Lat, double Lon)> CityCoords = new()
    {
        ["Chicago"] = (41.8781, -87.6298), ["Indianapolis"] = (39.7684, -86.1581), ["Louisville"] = (38.2527, -85.7585),
        ["Nashville"] = (36.1627, -86.7816), ["Atlanta"] = (33.7490, -84.3880), ["Memphis"] = (35.1495, -90.0490),
        ["Dallas"] = (32.7767, -96.7970), ["Houston"] = (29.7604, -95.3698), ["Denver"] = (39.7392, -104.9903),
        ["Salt Lake City"] = (40.7608, -111.8910), ["Los Angeles"] = (34.0522, -118.2437), ["Seattle"] = (47.6062, -122.3321),
        ["New York"] = (40.7128, -74.0060), ["Philadelphia"] = (39.9526, -75.1652), ["Pittsburgh"] = (40.4406, -79.9959),
        ["Columbus"] = (39.9612, -82.9988), ["Cleveland"] = (41.4993, -81.6944), ["Detroit"] = (42.3314, -83.0458),
        ["Milwaukee"] = (43.0389, -87.9065), ["St. Louis"] = (38.6270, -90.1994), ["Kansas City"] = (39.0997, -94.5786),
        ["Cincinnati"] = (39.1031, -84.5120), ["Charlotte"] = (35.2271, -80.8431), ["Birmingham"] = (33.5186, -86.8104),
        ["Little Rock"] = (34.7465, -92.2896), ["Oklahoma City"] = (35.4676, -97.5164), ["Austin"] = (30.2672, -97.7431),
        ["San Antonio"] = (29.4241, -98.4936), ["Albuquerque"] = (35.0844, -106.6504), ["Las Vegas"] = (36.1699, -115.1398),
        ["Phoenix"] = (33.4484, -112.0740), ["Portland"] = (45.5051, -122.6750), ["Boston"] = (42.3601, -71.0589),
        ["Baltimore"] = (39.2904, -76.6122),
    };

    /// <summary>Fails open: any API problem yields a zero-risk report.</summary>
    public async Task<WeatherReport> AssessAsync(string city, CancellationToken cancel = default)
    {
        if (!CityCoords.TryGetValue(city, out var coords)) return new WeatherReport(city);
        try
        {
            var url = string.Create(CultureInfo.InvariantCulture,
                $"{apiUrl}?latitude={coords.Lat}&longitude={coords.Lon}&current_weather=true");
            using var body = JsonDocument.Parse(await http.GetStringAsync(url, cancel));
            if (!body.RootElement.TryGetProperty("current_weather", out var current) || current.ValueKind != JsonValueKind.Object)
            {
                log?.LogWarning("Null weather response for {City} - returning zero-risk", city);
                return new WeatherReport(city);
            }
            var code = current.TryGetProperty("weathercode", out var c) ? c.GetInt32() : 0;
            var wind = current.TryGetProperty("windspeed", out var w) ? w.GetDouble() : 0.0;
            return new WeatherReport(city, wind, code, CodeToRisk(code, wind));
        }
        catch (Exception error) when (error is not OperationCanceledException || !cancel.IsCancellationRequested)
        {
            log?.LogWarning("Weather API unavailable for {City} ({Error}), defaulting to zero risk", city, error.Message);
            return new WeatherReport(city);
        }
    }

    /// <summary>WMO weather code plus wind speed, mapped to a [0, 1] risk score.</summary>
    public static double CodeToRisk(int code, double windKph)
    {
        var baseRisk = code switch
        {
            >= 95 => 0.90, // thunderstorm / hail
            >= 85 => 0.75, // snow showers
            >= 80 => 0.50, // rain showers
            >= 71 => 0.70, // snow
            >= 51 => 0.45, // drizzle / rain
            >= 45 => 0.30, // fog
            _ => 0.05,     // clear / cloudy
        };
        return Math.Min(baseRisk + Math.Min(windKph / 80.0 * 0.15, 0.15), 1.0);
    }
}

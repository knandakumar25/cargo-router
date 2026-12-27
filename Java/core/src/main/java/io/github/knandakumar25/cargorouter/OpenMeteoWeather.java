package io.github.knandakumar25.cargorouter;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;

import java.util.Map;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;


/**
 * Fetches live weather for a waypoint city via Open-Meteo (no API key required).
 * WMO weather code → risk: clear=0.05, fog=0.30, rain=0.45, snow=0.70,
 *   showers=0.50, snow showers=0.75, thunderstorm=0.90. Wind adds up to +0.15.
 */
public class OpenMeteoWeather implements WeatherSource {

    private static final Logger log = LoggerFactory.getLogger(OpenMeteoWeather.class);

    /** Lat/lon for each freight hub city. */
    private static final Map<String, double[]> CITY_COORDS = Map.ofEntries(
            Map.entry("Chicago",         new double[]{41.8781, -87.6298}),
            Map.entry("Indianapolis",    new double[]{39.7684, -86.1581}),
            Map.entry("Louisville",      new double[]{38.2527, -85.7585}),
            Map.entry("Nashville",       new double[]{36.1627, -86.7816}),
            Map.entry("Atlanta",         new double[]{33.7490, -84.3880}),
            Map.entry("Memphis",         new double[]{35.1495, -90.0490}),
            Map.entry("Dallas",          new double[]{32.7767, -96.7970}),
            Map.entry("Houston",         new double[]{29.7604, -95.3698}),
            Map.entry("Denver",          new double[]{39.7392, -104.9903}),
            Map.entry("Salt Lake City",  new double[]{40.7608, -111.8910}),
            Map.entry("Los Angeles",     new double[]{34.0522, -118.2437}),
            Map.entry("Seattle",         new double[]{47.6062, -122.3321}),
            Map.entry("New York",        new double[]{40.7128, -74.0060}),
            Map.entry("Philadelphia",    new double[]{39.9526, -75.1652}),
            Map.entry("Pittsburgh",      new double[]{40.4406, -79.9959}),
            Map.entry("Columbus",        new double[]{39.9612, -82.9988}),
            Map.entry("Cleveland",       new double[]{41.4993, -81.6944}),
            Map.entry("Detroit",         new double[]{42.3314, -83.0458}),
            Map.entry("Milwaukee",       new double[]{43.0389, -87.9065}),
            Map.entry("St. Louis",       new double[]{38.6270, -90.1994}),
            Map.entry("Kansas City",     new double[]{39.0997, -94.5786}),
            Map.entry("Cincinnati",      new double[]{39.1031, -84.5120}),
            Map.entry("Charlotte",       new double[]{35.2271, -80.8431}),
            Map.entry("Birmingham",      new double[]{33.5186, -86.8104}),
            Map.entry("Little Rock",     new double[]{34.7465, -92.2896}),
            Map.entry("Oklahoma City",   new double[]{35.4676, -97.5164}),
            Map.entry("Austin",          new double[]{30.2672, -97.7431}),
            Map.entry("San Antonio",     new double[]{29.4241, -98.4936}),
            Map.entry("Albuquerque",     new double[]{35.0844, -106.6504}),
            Map.entry("Las Vegas",       new double[]{36.1699, -115.1398}),
            Map.entry("Phoenix",         new double[]{33.4484, -112.0740}),
            Map.entry("Portland",        new double[]{45.5051, -122.6750}),
            Map.entry("Boston",          new double[]{42.3601, -71.0589}),
            Map.entry("Baltimore",       new double[]{39.2904, -76.6122})
    );

    /** The public Open-Meteo forecast endpoint. */
    public static final String DEFAULT_URL = "https://api.open-meteo.com/v1/forecast";

    private static final Duration TIMEOUT = Duration.ofSeconds(10);

    private final HttpClient http = HttpClient.newBuilder().connectTimeout(TIMEOUT).build();
    private final ObjectMapper json = new ObjectMapper();
    private final String apiUrl;

    public OpenMeteoWeather() {
        this(DEFAULT_URL);
    }

    public OpenMeteoWeather(String apiUrl) {
        this.apiUrl = apiUrl;
    }

    /**
     * Query live weather for a waypoint city and return a normalised WeatherReport.
     * On any API failure the method returns a zero-risk report (fail-open) so a
     * transient network error does not halt the caller.
     */
    @Override
    public WeatherReport assess(String city) {
        double[] coords = CITY_COORDS.get(city);
        if (coords == null) {
            log.debug("No coordinates for city '{}' — returning zero-risk report", city);
            return new WeatherReport(city, 0.0, 0, 0.0, 0.0);
        }

        try {
            URI uri = URI.create(apiUrl
                    + "?latitude=" + coords[0]
                    + "&longitude=" + coords[1]
                    + "&current_weather=true");
            HttpResponse<String> response = http.send(
                    HttpRequest.newBuilder(uri).timeout(TIMEOUT).build(),
                    HttpResponse.BodyHandlers.ofString());
            if (response.statusCode() != 200) {
                throw new IOException("HTTP " + response.statusCode());
            }

            JsonNode current = json.readTree(response.body()).path("current_weather");
            if (!current.isObject()) {
                log.warn("Null weather response for {} — returning zero-risk", city);
                return new WeatherReport(city, 0.0, 0, 0.0, 0.0);
            }

            int    code = current.path("weathercode").asInt();
            double wind = current.path("windspeed").asDouble();
            double risk = codeToRisk(code, wind);

            log.debug("Weather for {}: code={}, wind={}kph, risk={}", city, code, wind, risk);
            return new WeatherReport(city, wind, code, 0.0, risk);

        } catch (IOException | IllegalArgumentException e) {
            log.warn("Weather API unavailable for {} ({}), defaulting to zero risk", city, e.getMessage());
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
        return new WeatherReport(city, 0.0, 0, 0.0, 0.0);
    }

    /** Map WMO weather code + wind speed to a [0,1] risk score. */
    double codeToRisk(int code, double windKph) {
        double baseRisk;
        if      (code >= 95)              baseRisk = 0.90;  // thunderstorm / hail
        else if (code >= 85)              baseRisk = 0.75;  // snow showers
        else if (code >= 80)              baseRisk = 0.50;  // rain showers
        else if (code >= 71)              baseRisk = 0.70;  // snow
        else if (code >= 51)              baseRisk = 0.45;  // drizzle / rain
        else if (code >= 45)              baseRisk = 0.30;  // fog
        else                              baseRisk = 0.05;  // clear / cloudy

        // High winds (> 80 kph) add up to 0.15 extra risk
        double windPenalty = Math.min((windKph / 80.0) * 0.15, 0.15);
        return Math.min(baseRisk + windPenalty, 1.0);
    }
}

"""Live weather per waypoint city from Open-Meteo (no API key required)."""
import logging
from dataclasses import dataclass

import httpx

log = logging.getLogger(__name__)

CITY_COORDS = {
    "Chicago": (41.8781, -87.6298), "Indianapolis": (39.7684, -86.1581), "Louisville": (38.2527, -85.7585),
    "Nashville": (36.1627, -86.7816), "Atlanta": (33.7490, -84.3880), "Memphis": (35.1495, -90.0490),
    "Dallas": (32.7767, -96.7970), "Houston": (29.7604, -95.3698), "Denver": (39.7392, -104.9903),
    "Salt Lake City": (40.7608, -111.8910), "Los Angeles": (34.0522, -118.2437), "Seattle": (47.6062, -122.3321),
    "New York": (40.7128, -74.0060), "Philadelphia": (39.9526, -75.1652), "Pittsburgh": (40.4406, -79.9959),
    "Columbus": (39.9612, -82.9988), "Cleveland": (41.4993, -81.6944), "Detroit": (42.3314, -83.0458),
    "Milwaukee": (43.0389, -87.9065), "St. Louis": (38.6270, -90.1994), "Kansas City": (39.0997, -94.5786),
    "Cincinnati": (39.1031, -84.5120), "Charlotte": (35.2271, -80.8431), "Birmingham": (33.5186, -86.8104),
    "Little Rock": (34.7465, -92.2896), "Oklahoma City": (35.4676, -97.5164), "Austin": (30.2672, -97.7431),
    "San Antonio": (29.4241, -98.4936), "Albuquerque": (35.0844, -106.6504), "Las Vegas": (36.1699, -115.1398),
    "Phoenix": (33.4484, -112.0740), "Portland": (45.5051, -122.6750), "Boston": (42.3601, -71.0589),
    "Baltimore": (39.2904, -76.6122),
}


@dataclass(frozen=True)
class WeatherReport:
    location: str
    wind_speed_kph: float = 0.0
    weather_code: int = 0
    risk_score: float = 0.0


def code_to_risk(code: int, wind_kph: float) -> float:
    """WMO weather code plus wind speed, mapped to a [0, 1] risk score."""
    if code >= 95:
        base = 0.90  # thunderstorm / hail
    elif code >= 85:
        base = 0.75  # snow showers
    elif code >= 80:
        base = 0.50  # rain showers
    elif code >= 71:
        base = 0.70  # snow
    elif code >= 51:
        base = 0.45  # drizzle / rain
    elif code >= 45:
        base = 0.30  # fog
    else:
        base = 0.05  # clear / cloudy
    return min(base + min((wind_kph / 80.0) * 0.15, 0.15), 1.0)


class WeatherMonitor:
    def __init__(self, api_url: str):
        self._api_url = api_url
        self._client = httpx.Client(timeout=10.0)

    def assess(self, city: str) -> WeatherReport:
        """Fails open: any API problem yields a zero-risk report."""
        coords = CITY_COORDS.get(city)
        if coords is None:
            return WeatherReport(city)
        try:
            response = self._client.get(
                self._api_url,
                params={"latitude": coords[0], "longitude": coords[1], "current_weather": "true"},
            )
            response.raise_for_status()
            current = response.json().get("current_weather")
            if current is None:
                log.warning("Null weather response for %s - returning zero-risk", city)
                return WeatherReport(city)
            code, wind = int(current.get("weathercode", 0)), float(current.get("windspeed", 0.0))
        except (httpx.HTTPError, ValueError, TypeError, AttributeError) as error:
            log.warning("Weather API unavailable for %s (%s), defaulting to zero risk", city, error)
            return WeatherReport(city)
        return WeatherReport(city, wind, code, code_to_risk(code, wind))

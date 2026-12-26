"""Route risk: the worst single waypoint dominates."""
from dataclasses import dataclass


@dataclass(frozen=True)
class AssessmentResult:
    risk_score: float
    trigger: str


class RiskAssessor:
    def __init__(self, weather_monitor):
        self._weather = weather_monitor

    def score(self, waypoints: list[str]) -> AssessmentResult:
        max_risk, worst_code, worst_wind = 0.0, 0, 0.0
        worst_city = waypoints[0] if waypoints else "UNKNOWN"
        for city in waypoints:
            report = self._weather.assess(city.strip())
            if report.risk_score > max_risk:
                max_risk, worst_city = report.risk_score, city
                worst_code, worst_wind = report.weather_code, report.wind_speed_kph
        return AssessmentResult(max_risk, build_trigger(worst_code, worst_wind, worst_city))


def build_trigger(code: int, wind: float, city: str) -> str:
    if code >= 95:
        condition = "THUNDERSTORM"
    elif code >= 85:
        condition = "SNOW_SHOWERS"
    elif code >= 80:
        condition = "RAIN_SHOWERS"
    elif code >= 71:
        condition = "HEAVY_SNOW"
    elif code >= 51:
        condition = "RAIN"
    elif code >= 45:
        condition = "FOG"
    elif wind > 80:
        condition = "HIGH_WINDS"
    else:
        condition = "CLEAR"
    return f"WEATHER_{condition}@{city.upper().replace(' ', '_')}"

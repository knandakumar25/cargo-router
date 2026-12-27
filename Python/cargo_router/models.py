"""Value objects."""
from dataclasses import dataclass, field


@dataclass(frozen=True)
class RouteCandidate:
    """composite_score = weather_risk * 0.70 + normalised delay * 0.30; lower is better."""

    shipment_id: str
    waypoints: list[str]
    weather_risk: float
    estimated_delay_hrs: float
    composite_score: float = field(init=False)

    def __post_init__(self):
        normalised = max(0.0, min(self.estimated_delay_hrs, 24.0)) / 24.0
        object.__setattr__(self, "composite_score", self.weather_risk * 0.70 + normalised * 0.30)

    def waypoints_as_string(self) -> str:
        return " → ".join(self.waypoints)

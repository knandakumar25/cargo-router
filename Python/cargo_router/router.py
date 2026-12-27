"""The library's entry point: build a route, assess it, recommend a better one."""
from dataclasses import dataclass

from .aggregator import ShipmentAggregator
from .ranker import RouteRanker
from .risk import AssessmentResult, RiskAssessor
from .weather import WeatherMonitor

OPEN_METEO_URL = "https://api.open-meteo.com/v1/forecast"


@dataclass(frozen=True)
class Recommendation:
    previous_route: str
    new_route: str
    previous_risk: float
    new_risk: float
    trigger: str


class CargoRouter:
    """Routes are comma-separated city names, such as "Chicago,Indianapolis,Louisville,Nashville".

    weather is any object with assess(city) -> WeatherReport; the default calls Open-Meteo.
    """

    def __init__(self, weather=None, *, risk_threshold: float = 0.65, min_improvement: float = 0.10):
        self._aggregator = ShipmentAggregator()
        self._assessor = RiskAssessor(weather or WeatherMonitor(OPEN_METEO_URL))
        self._ranker = RouteRanker(self._assessor, self._aggregator)
        self._threshold = risk_threshold
        self._min_improvement = min_improvement

    def build_route(self, origin_id: str | None, destination_id: str | None) -> str:
        """origin_id and destination_id are city names or warehouse IDs."""
        return self._aggregator.build_initial_route(origin_id, destination_id)

    def assess(self, route: str) -> AssessmentResult:
        return self._assessor.score(route.split(","))

    def recommend(self, route: str, shipment_id: str = "") -> Recommendation | None:
        """None if the route is below the risk threshold or no alternative is enough of an improvement."""
        current = self.assess(route)
        if current.risk_score < self._threshold:
            return None
        best = self._ranker.rank(shipment_id, route, len(route.split(",")))
        if best is None or current.risk_score - best.weather_risk < self._min_improvement:
            return None
        return Recommendation(route, ",".join(best.waypoints), current.risk_score, best.weather_risk, current.trigger)

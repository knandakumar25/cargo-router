"""Weather-aware cargo routing.

    from cargo_router import CargoRouter

    router = CargoRouter()
    route = router.build_route("Chicago", "Nashville")
    advice = router.recommend(route)  # None when the current route should be kept
"""
from .aggregator import ShipmentAggregator
from .models import RouteCandidate
from .risk import AssessmentResult
from .router import CargoRouter, Recommendation
from .weather import WeatherMonitor, WeatherReport, code_to_risk

__all__ = [
    "AssessmentResult", "CargoRouter", "Recommendation", "RouteCandidate",
    "ShipmentAggregator", "WeatherMonitor", "WeatherReport", "code_to_risk",
]
__version__ = "0.1.0"

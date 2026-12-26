"""Ranks alternative routes with a min-heap; O(k log k)."""
import heapq
import logging

from .models import RouteCandidate

log = logging.getLogger(__name__)

HOURS_PER_HOP = 1.5


class RouteRanker:
    def __init__(self, risk_assessor, aggregator):
        self._assessor = risk_assessor
        self._aggregator = aggregator

    def rank(self, shipment_id: str, current_route: str, baseline_hops: int) -> RouteCandidate | None:
        heap = []
        for order, waypoints in enumerate(self._aggregator.build_alternatives(current_route)):
            assessment = self._assessor.score(waypoints)
            delay = (len(waypoints) - baseline_hops) * HOURS_PER_HOP
            candidate = RouteCandidate(shipment_id, waypoints, assessment.risk_score, delay)
            heapq.heappush(heap, (candidate.composite_score, order, candidate))
        if not heap:
            return None
        best = heapq.heappop(heap)[2]
        log.info("Best alternative for %s: %s (score=%s)", shipment_id, best.waypoints_as_string(), best.composite_score)
        return best

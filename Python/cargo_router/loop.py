"""Scheduled loop: monitor, assess, predict, act."""
import logging

log = logging.getLogger(__name__)


class AgenticLoop:
    def __init__(self, repository, risk_assessor, route_ranker, decider, settings):
        self._repository = repository
        self._assessor = risk_assessor
        self._ranker = route_ranker
        self._decider = decider
        self._threshold = settings.risk_threshold
        self._interval = settings.agent_interval_ms / 1000

    def run(self, stop) -> None:
        """Fixed delay between cycles, so cycles never overlap."""
        while not stop.is_set():
            try:
                self.cycle()
            except Exception:
                log.exception("Agent cycle failed")
            stop.wait(self._interval)

    def cycle(self) -> None:
        shipments = self._repository.monitored_shipments()
        if not shipments:
            return
        log.info("Agent cycle started - evaluating %d shipment(s)", len(shipments))
        for shipment in shipments:
            self._evaluate(shipment)
        log.info("Agent cycle complete.")

    def _evaluate(self, shipment) -> None:
        route = shipment.currentRoute
        if not route or not route.strip():
            log.warning("Shipment %s has no current route - skipping", shipment.shipmentId)
            return
        waypoints = route.split(",")

        assessment = self._assessor.score(waypoints)
        log.info("Shipment %s - current route risk: %s (%s)",
                 shipment.shipmentId, assessment.risk_score, assessment.trigger)
        if assessment.risk_score < self._threshold:
            return

        best = self._ranker.rank(shipment.shipmentId, route, len(waypoints))
        if best is None:
            log.warning("No alternative routes found for shipment %s", shipment.shipmentId)
            return
        self._decider.act(shipment, best, assessment.risk_score, assessment.trigger)

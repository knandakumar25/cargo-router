"""Scheduled loop: monitor, assess, predict, act."""
import logging

log = logging.getLogger(__name__)


class AgenticLoop:
    def __init__(self, repository, router, decider, settings):
        self._repository = repository
        self._router = router
        self._decider = decider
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
        advice = self._router.recommend(route, shipment.shipmentId)
        if advice is not None:
            self._decider.act(shipment, advice)

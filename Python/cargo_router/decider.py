"""Publishes a reroute command, updates the shipment and writes the audit record."""
import json
import logging
import time

from confluent_kafka import Producer

from .models import RouteDecision

log = logging.getLogger(__name__)


class RerouteDecider:
    def __init__(self, repository, settings):
        self._repository = repository
        self._topic = settings.kafka_outbound_topic
        self._min_improvement = settings.min_improvement_threshold
        self._producer = Producer({"bootstrap.servers": settings.kafka_bootstrap_servers})

    def act(self, shipment, best, current_risk: float, trigger: str) -> None:
        improvement = current_risk - best.weather_risk
        if improvement < self._min_improvement:
            log.info("Reroute skipped for %s - improvement %s below threshold %s",
                     shipment.shipmentId, improvement, self._min_improvement)
            return

        previous_route = shipment.currentRoute
        new_route = ",".join(best.waypoints)
        log.info("Rerouting %s | %s -> %s | riskDelta=%s", shipment.shipmentId, previous_route, new_route, -improvement)

        command = {
            "shipmentId": shipment.shipmentId,
            "driverId": shipment.driverId,
            "previousRoute": previous_route,
            "recommendedRoute": new_route,
            "riskScore": best.weather_risk,
            "trigger": trigger,
            "issuedAt": time.time(),  # epoch seconds, as the Java serializer writes it
        }
        self._producer.produce(self._topic, key=shipment.shipmentId.encode(), value=json.dumps(command).encode())
        self._producer.poll(0)

        shipment.currentRoute = new_route
        shipment.status = "REROUTED"
        self._repository.reroute(shipment, RouteDecision(
            shipmentId=shipment.shipmentId, driverId=shipment.driverId,
            previousRoute=previous_route, newRoute=new_route,
            previousRisk=current_risk, newRisk=best.weather_risk, trigger=trigger,
        ))

    def close(self) -> None:
        self._producer.flush(10)

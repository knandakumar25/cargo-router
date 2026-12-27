"""Publishes a reroute command, updates the shipment and writes the audit record."""
import json
import logging
import time

from confluent_kafka import Producer

from .tables import RouteDecision

log = logging.getLogger(__name__)


class RerouteDecider:
    def __init__(self, repository, settings):
        self._repository = repository
        self._topic = settings.kafka_outbound_topic
        self._producer = Producer({"bootstrap.servers": settings.kafka_bootstrap_servers})

    def act(self, shipment, advice) -> None:
        previous_route, new_route = shipment.currentRoute, advice.new_route
        log.info("Rerouting %s | %s -> %s | riskDelta=%s",
                 shipment.shipmentId, previous_route, new_route, advice.new_risk - advice.previous_risk)

        command = {
            "shipmentId": shipment.shipmentId,
            "driverId": shipment.driverId,
            "previousRoute": previous_route,
            "recommendedRoute": new_route,
            "riskScore": advice.new_risk,
            "trigger": advice.trigger,
            "issuedAt": time.time(),  # epoch seconds, as the Java serializer writes it
        }
        self._producer.produce(self._topic, key=shipment.shipmentId.encode(), value=json.dumps(command).encode())
        self._producer.poll(0)

        shipment.currentRoute = new_route
        shipment.status = "REROUTED"
        self._repository.reroute(shipment, RouteDecision(
            shipmentId=shipment.shipmentId, driverId=shipment.driverId,
            previousRoute=previous_route, newRoute=new_route,
            previousRisk=advice.previous_risk, newRisk=advice.new_risk, trigger=advice.trigger,
        ))

    def close(self) -> None:
        self._producer.flush(10)

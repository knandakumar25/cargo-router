"""Kafka consumer: validates cargo events, builds the initial route and stores the shipment."""
import json
import logging

from confluent_kafka import Consumer

from .models import ShipmentRecord

log = logging.getLogger(__name__)


def _text(value) -> str | None:
    """Accept strings and numbers, as Jackson does for String fields."""
    if value is None or isinstance(value, str):
        return value
    if isinstance(value, (int, float)):
        return json.dumps(value)
    raise ValueError(f"expected a string, got {type(value).__name__}")


class ShipmentListener:
    def __init__(self, repository, aggregator, settings):
        self._repository = repository
        self._aggregator = aggregator
        self._settings = settings

    def run(self, stop) -> None:
        consumer = Consumer({
            "bootstrap.servers": self._settings.kafka_bootstrap_servers,
            "group.id": self._settings.kafka_group_id,
            "auto.offset.reset": self._settings.kafka_auto_offset_reset,
        })
        consumer.subscribe([self._settings.kafka_inbound_topic])
        try:
            while not stop.is_set():
                message = consumer.poll(0.5)
                if message is None:
                    continue
                if message.error():
                    log.warning("Kafka error: %s", message.error())
                    continue
                try:
                    self.handle(message.value())
                except Exception:
                    log.exception("Dropping unprocessable message")
        finally:
            consumer.close()

    def handle(self, payload: bytes) -> None:
        event = json.loads(payload)
        shipment_id = _text(event.get("shipmentId"))
        if shipment_id is None or not shipment_id.strip():
            log.warning("Dropping shipment with null/empty ID")
            return
        origin = _text(event.get("originWarehouse"))
        destination = _text(event.get("destinationStore"))
        if origin is None or destination is None:
            log.warning("Dropping shipment %s - missing origin or destination", shipment_id)
            return
        if self._repository.find_shipment(shipment_id) is not None:
            return  # duplicate event

        route = self._aggregator.build_initial_route(origin, destination)
        self._repository.add_shipment(ShipmentRecord(
            shipmentId=shipment_id, originWarehouse=origin, destinationStore=destination,
            driverId=_text(event.get("driverId")),  # NOT NULL in the table
            products=",".join(str(p) for p in event.get("products") or []),
            totalQuantity=int(event.get("totalQuantity") or 0),
            currentRoute=route,
        ))
        log.info("Persisted shipment %s with route: %s", shipment_id, route)

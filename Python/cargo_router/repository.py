"""In-memory SQLite storage. One shared connection, guarded by a lock."""
import threading

from sqlalchemy import create_engine, select
from sqlalchemy.orm import Session
from sqlalchemy.pool import StaticPool

from .models import Base, RouteDecision, ShipmentRecord, utc_now


class Repository:
    def __init__(self):
        self._engine = create_engine("sqlite://", connect_args={"check_same_thread": False}, poolclass=StaticPool)
        self._lock = threading.Lock()
        Base.metadata.create_all(self._engine)

    def _session(self) -> Session:
        return Session(self._engine, expire_on_commit=False)

    def find_shipment(self, shipment_id: str) -> ShipmentRecord | None:
        with self._lock, self._session() as session:
            return session.get(ShipmentRecord, shipment_id)

    def monitored_shipments(self) -> list[ShipmentRecord]:
        """ACTIVE shipments followed by REROUTED ones."""
        with self._lock, self._session() as session:
            return [
                row
                for status in ("ACTIVE", "REROUTED")
                for row in session.scalars(select(ShipmentRecord).where(ShipmentRecord.status == status))
            ]

    def add_shipment(self, record: ShipmentRecord) -> None:
        with self._lock, self._session() as session:
            session.add(record)
            session.commit()

    def reroute(self, shipment: ShipmentRecord, decision: RouteDecision) -> None:
        with self._lock, self._session() as session:
            shipment.lastUpdatedAt = utc_now()
            session.merge(shipment)
            session.add(decision)
            session.commit()

    def decisions(self, shipment_id: str) -> list[RouteDecision]:
        """Newest first."""
        query = (
            select(RouteDecision)
            .where(RouteDecision.shipmentId == shipment_id)
            .order_by(RouteDecision.decidedAt.desc())
        )
        with self._lock, self._session() as session:
            return list(session.scalars(query))

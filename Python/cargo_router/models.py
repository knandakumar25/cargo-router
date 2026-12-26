"""Database tables and value objects."""
from dataclasses import dataclass, field
from datetime import datetime, timezone

from sqlalchemy import String
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


def utc_now() -> str:
    """ISO-8601 UTC timestamp, the format the Java REST API returns."""
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%fZ")


class Base(DeclarativeBase):
    pass


class ShipmentRecord(Base):
    __tablename__ = "shipment_record"

    shipmentId: Mapped[str] = mapped_column(String, primary_key=True)
    originWarehouse: Mapped[str]
    destinationStore: Mapped[str]
    driverId: Mapped[str]
    products: Mapped[str]
    totalQuantity: Mapped[int]
    currentRoute: Mapped[str]
    status: Mapped[str] = mapped_column(default="ACTIVE")  # ACTIVE, REROUTED or DELIVERED
    createdAt: Mapped[str] = mapped_column(default=utc_now)
    lastUpdatedAt: Mapped[str] = mapped_column(default=utc_now)


class RouteDecision(Base):
    __tablename__ = "route_decision"

    id: Mapped[int] = mapped_column(primary_key=True, autoincrement=True)
    shipmentId: Mapped[str]
    driverId: Mapped[str]
    previousRoute: Mapped[str]
    newRoute: Mapped[str]
    previousRisk: Mapped[float]
    newRisk: Mapped[float]
    trigger: Mapped[str]
    decidedAt: Mapped[str] = mapped_column(default=utc_now)


def as_dict(row: Base) -> dict:
    return {column.name: getattr(row, column.name) for column in row.__table__.columns}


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

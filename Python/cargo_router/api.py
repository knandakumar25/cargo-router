"""REST API for shipment state and decision history."""
from fastapi import FastAPI, Response

from .models import as_dict


def create_app(repository, lifespan=None) -> FastAPI:
    app = FastAPI(title="cargo-router", lifespan=lifespan)

    @app.get("/shipment/active")
    def active():
        return [as_dict(row) for row in repository.monitored_shipments()]

    @app.get("/shipment/{shipment_id}/route")
    def route(shipment_id: str):
        record = repository.find_shipment(shipment_id)
        return Response(status_code=404) if record is None else as_dict(record)

    @app.get("/shipment/{shipment_id}/decisions")
    def decisions(shipment_id: str):
        return [as_dict(row) for row in repository.decisions(shipment_id)]

    return app

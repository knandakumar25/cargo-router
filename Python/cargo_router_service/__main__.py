"""Entry point: wires the components, then serves the REST API."""
import logging
import threading
from contextlib import asynccontextmanager

import uvicorn

from cargo_router.router import CargoRouter
from cargo_router.weather import WeatherMonitor
from .api import create_app
from .config import Settings
from .decider import RerouteDecider
from .listener import ShipmentListener
from .loop import AgenticLoop
from .repository import Repository


def main() -> None:
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(name)s - %(message)s")
    logging.getLogger("httpx").setLevel(logging.WARNING)
    settings = Settings.from_env()

    repository = Repository()
    router = CargoRouter(WeatherMonitor(settings.weather_api_url),
                         risk_threshold=settings.risk_threshold,
                         min_improvement=settings.min_improvement_threshold)
    decider = RerouteDecider(repository, settings)
    loop = AgenticLoop(repository, router, decider, settings)
    listener = ShipmentListener(repository, router, settings)

    @asynccontextmanager
    async def lifespan(_app):
        stop = threading.Event()
        threads = [threading.Thread(target=target, args=(stop,), daemon=True) for target in (listener.run, loop.run)]
        for thread in threads:
            thread.start()
        yield
        stop.set()
        for thread in threads:
            thread.join(timeout=15)
        decider.close()

    uvicorn.run(create_app(repository, lifespan), host="0.0.0.0", port=settings.server_port)


if __name__ == "__main__":
    main()

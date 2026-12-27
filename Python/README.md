# cargo-router (Python)

Weather-aware cargo routing as a library: build a route, assess its weather risk, and get a safer one when it
is worth switching. Python 3.11+, MIT license.

## Use it as a library

```
pip install cargo-router
```

```python
from cargo_router import CargoRouter

router = CargoRouter()  # risk_threshold=0.65, min_improvement=0.10
route = router.build_route("Chicago", "Nashville")
print(router.assess(route))  # risk score and trigger
advice = router.recommend(route)  # None: keep the current route
if advice:
    print(advice.new_route, advice.new_risk)
```

Routes are comma-separated city names. Only the built-in freight hubs are known.
Weather comes from the free [Open-Meteo API](https://open-meteo.com/en/terms) (check its terms for commercial use).
To use your own source, pass any object with `assess(city) -> WeatherReport` to `CargoRouter`.
If the weather cannot be fetched, the city counts as zero risk.

## The service

The [repository](https://github.com/knandakumar25/cargo-router/tree/main/Python) also has a Kafka service with a REST API built on this library, a port of the
[Java service](https://github.com/knandakumar25/cargo-router/tree/main/Java). It is not part of the package.

## Develop

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
python -m venv .venv
.venv\Scripts\activate          # macOS / Linux: source .venv/bin/activate
pip install -r requirements.txt
python -m pytest                # 40 tests, no broker needed
python -m cargo_router_service
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

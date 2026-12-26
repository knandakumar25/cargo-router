# cargo-router (Python)

Python port of the [Java service](../Java/README.md): same port, endpoints, Kafka topics, JSON and routing rules.
Built with FastAPI, confluent-kafka and SQLAlchemy over in-memory SQLite. Needs Python 3.11 or newer.

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
python -m venv .venv
.venv\Scripts\activate          # macOS / Linux: source .venv/bin/activate
pip install -r requirements.txt
python -m pytest                # 36 tests, no broker needed
python -m cargo_router
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

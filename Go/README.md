# cargo-router (Go)

Go port of the [Java service](../Java/README.md): same port, endpoints, Kafka topics, JSON and routing rules.
Built with net/http, franz-go and modernc SQLite (no C compiler needed).

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
go test ./...      # no broker needed
go run .
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

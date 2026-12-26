# cargo-router (Node.js)

Node.js port of the [Java service](../Java/README.md): same port, endpoints, Kafka topics, JSON and routing rules.
Built with the built-in HTTP server and SQLite, plus Confluent's Kafka client. Needs Node.js 24 or newer.

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
npm ci        # downloads the Kafka client's prebuilt native library
npm test      # 36 tests, no broker needed
npm start
```

Send the sample shipment and query it with steps 5-6 of the Java README.

`npm audit` reports advisories against `tar`, which the Kafka client's installer uses to unpack that library.
Forcing a newer `tar` breaks the installer, so it is left as published.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

# cargo-router (Rust)

Rust port of the [Java service](../Java/README.md): same port, endpoints, Kafka topics, JSON and routing rules.
Built with axum, tokio, rdkafka and rusqlite.

Building compiles librdkafka and SQLite from source, so you need a C/C++ compiler and **CMake** on `PATH`.
On Windows that means the Visual Studio C++ build tools plus CMake 4.2 or newer (`winget install Kitware.CMake`).

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
cargo test        # 36 tests, no broker needed
cargo run --release
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

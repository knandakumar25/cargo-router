# cargo-router (Rust)

Weather-aware cargo routing as a library: build a route, assess its weather risk, and get a safer one when it
is worth switching. MIT license.

## Use it as a library

```
cargo add cargo-router
```

```rust
use cargo_router::{OpenMeteo, Router};

let router = Router::new(OpenMeteo::new(OpenMeteo::URL)?); // threshold 0.65, min improvement 0.10
let route = router.build_route("Chicago", "Nashville").ok_or("unknown city")?;
println!("{}", router.assess(&route).await.risk_score);
if let Some(advice) = router.recommend(&route).await {
    println!("{} {}", advice.new_route, advice.new_risk);
}
```

The calls are async and need a Tokio runtime. Routes are comma-separated city names. Only the built-in freight
hubs are known.
Weather comes from the free [Open-Meteo API](https://open-meteo.com/en/terms) (check its terms for commercial use).
To use your own source, implement `WeatherSource`. If the weather cannot be fetched, the city counts as zero risk.

## The service

The [repository](https://github.com/knandakumar25/cargo-router/tree/main/Rust) also has a Kafka service with a REST API built on this library, a port of the
[Java service](https://github.com/knandakumar25/cargo-router/tree/main/Java). It is the unpublished `service/` crate. It builds Kafka's C library, so it needs a
C++ compiler and CMake.

## Develop

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
cargo test        # 40 tests, no broker needed
cargo run --release -p cargo-router-service
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

# cargo-router (Go)

Weather-aware cargo routing as a library: build a route, assess its weather risk, and get a safer one when it
is worth switching. The library itself uses only the standard library. MIT license.

## Use it as a library

```
go get github.com/knandakumar25/cargo-router/Go
```

```go
import cargorouter "github.com/knandakumar25/cargo-router/Go"

router := cargorouter.New() // RiskThreshold 0.65, MinImprovement 0.10
route, err := router.BuildRoute("Chicago", "Nashville")
if err != nil {
    return err
}
fmt.Println(router.Assess(ctx, route)) // risk score and trigger
if advice, ok := router.Recommend(ctx, route); ok {
    fmt.Println(advice.NewRoute, advice.NewRisk)
}
```

Routes are comma-separated city names. Only the built-in freight hubs are known.
Weather comes from the free [Open-Meteo API](https://open-meteo.com/en/terms) (check its terms for commercial use).
To use your own source, set `router.Weather` to any `WeatherSource`. If the weather cannot be fetched, the city
counts as zero risk.

## The service

The [repository](https://github.com/knandakumar25/cargo-router/tree/main/Go) also has a Kafka service with a REST API built on this library, a port of the
[Java service](https://github.com/knandakumar25/cargo-router/tree/main/Java). It is a separate module in `service/`, so importing the library adds no dependencies.

## Develop

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
go test ./...      # no broker needed
cd service
go run .
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

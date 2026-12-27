# cargo-router (C#)

Weather-aware cargo routing as a library: build a route, assess its weather risk, and get a safer one when it
is worth switching. .NET 11, MIT license.

## Use it as a library

```
dotnet add package CargoRouter
```

```csharp
using CargoRouter;

var router = new Router(new WeatherMonitor(new HttpClient())); // threshold 0.65, min improvement 0.10
var route = router.BuildRoute("Chicago", "Nashville");
Console.WriteLine(await router.AssessAsync(route));
var advice = await router.RecommendAsync(route); // null: keep the current route
if (advice is not null) Console.WriteLine($"{advice.NewRoute} {advice.NewRisk}");
```

Routes are comma-separated city names. Only the built-in freight hubs are known.
Weather comes from the free [Open-Meteo API](https://open-meteo.com/en/terms) (check its terms for commercial use).
To use your own source, implement `IWeatherSource`. If the weather cannot be fetched, the city counts as zero risk.

## The service

The [repository](https://github.com/knandakumar25/cargo-router/tree/main/CSharp) also has a Kafka service with a
REST API built on this library, a port of the
[Java service](https://github.com/knandakumar25/cargo-router/tree/main/Java). It is the `CargoRouter.Service`
project and is not part of the package.

## Develop

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
dotnet test CargoRouter.Tests      # 40 tests, no broker needed
dotnet run --project CargoRouter.Service
```

Send the sample shipment and query it with steps 5-6 of the Java README.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

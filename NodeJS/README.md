# cargo-router (Node.js)

Weather-aware cargo routing as a library: build a route, assess its weather risk, and get a safer one when it
is worth switching. Node.js 24+, ES modules, TypeScript types included, MIT license.

## Use it as a library

```
npm install cargo-router
```

```js
import { createCargoRouter } from 'cargo-router';

const router = createCargoRouter(); // riskThreshold: 0.65, minImprovement: 0.1
const route = router.buildRoute('Chicago', 'Nashville');
console.log(await router.assess(route)); // { riskScore, trigger }
const advice = await router.recommend(route); // null: keep the current route
if (advice) console.log(advice.newRoute, advice.newRisk);
```

Routes are comma-separated city names. Only the built-in freight hubs are known.
Weather comes from the free [Open-Meteo API](https://open-meteo.com/en/terms) (check its terms for commercial use).
To use your own source, pass `weather: { async assess(city) { ... } }`. If the weather cannot be fetched, the city
counts as zero risk. Pass `logger: console` to see what it does.

## The service

The [repository](https://github.com/knandakumar25/cargo-router/tree/main/NodeJS) also has a Kafka service with a REST API built on this library, a port of the
[Java service](https://github.com/knandakumar25/cargo-router/tree/main/Java). It is not part of the package.

## Develop

Start Kafka and create the topics with steps 1-3 of the Java README, then from this folder:

```powershell
npm ci        # downloads the Kafka client's prebuilt native library
npm test      # 40 tests, no broker needed
npm start
```

Send the sample shipment and query it with steps 5-6 of the Java README.

`npm audit` reports advisories against `tar`, which the Kafka client's installer uses to unpack that library.
Forcing a newer `tar` breaks the installer, so it is left as published.

Settings are environment variables: `SERVER_PORT`, `KAFKA_BOOTSTRAP_SERVERS`, `KAFKA_GROUP_ID`,
`KAFKA_AUTO_OFFSET_RESET`, `KAFKA_INBOUND_TOPIC`, `KAFKA_OUTBOUND_TOPIC`, `WEATHER_API_URL`,
`AGENT_INTERVAL_MS`, `RISK_THRESHOLD`, `MIN_IMPROVEMENT_THRESHOLD`.

There is no H2 web console; that exists only in the Java version.

# cargo-router

A weather-aware cargo routing library, implemented six times. Give it a route and it checks the weather along it,
then recommends a safer route when one is worth switching to. Each folder also has a runnable Kafka service built on
the library.

## Libraries

| Language | Install | Docs |
|---|---|---|
| Java | `io.github.knandakumar25:cargo-router:0.1.0` | [Java/](Java/README.md) |
| Python | `pip install cargo-router` | [Python/](Python/README.md) |
| C# | `dotnet add package CargoRouter` | [CSharp/](CSharp/README.md) |
| Go | `go get github.com/knandakumar25/cargo-router/Go` | [Go/](Go/README.md) |
| Rust | `cargo add cargo-router` | [Rust/](Rust/README.md) |
| Node.js | `npm install cargo-router` | [NodeJS/](NodeJS/README.md) |

The packages are not published yet; [RELEASING.md](RELEASING.md) has the steps. All are MIT licensed.

## Services

| Folder | Stack |
|---|---|
| [`Java/`](Java/README.md) | Spring Boot (the original) |
| [`Python/`](Python/README.md) | FastAPI, confluent-kafka, SQLAlchemy |
| [`CSharp/`](CSharp/README.md) | ASP.NET Core, Confluent.Kafka, EF Core |
| [`Go/`](Go/README.md) | net/http, franz-go, modernc SQLite |
| [`Rust/`](Rust/README.md) | axum, rdkafka, rusqlite |
| [`NodeJS/`](NodeJS/README.md) | node:http, Confluent's Kafka client, node:sqlite |

All six services use port 28500, the same REST endpoints, Kafka topics and consumer group, so **run one at a time**.
The [Java README](Java/README.md) describes the design and the Kafka setup that every service shares.

## Quick start

1. Start Kafka and create the two topics: [steps 1-3 of the Java README](Java/README.md#step-1--initialize-kafka-kraft-storage).
   The Kafka broker needs Java (17 or newer), whichever version of the app you run.
2. Start one version from its folder, using the commands below.
3. Send the sample shipment and query the results: steps 5-6 of the Java README.

| Folder | You need | Test | Run |
|---|---|---|---|
| `Java/` | JDK 25 | `.\mvnw test` | `.\mvnw install -DskipTests`, then `.\mvnw -f service/pom.xml spring-boot:run` |
| `Python/` | Python 3.11+ | `python -m pytest` | `python -m cargo_router_service` |
| `CSharp/` | .NET 11 SDK | `dotnet test CargoRouter.Tests` | `dotnet run --project CargoRouter.Service` |
| `Go/` | Go 1.27+ | `go test ./...` | `cd service; go run .` |
| `Rust/` | Rust, a C++ compiler, CMake | `cargo test` | `cargo run --release -p cargo-router-service` |
| `NodeJS/` | Node.js 24+ | `npm test` | `npm start` |

Commands are for PowerShell; on macOS or Linux use `./mvnw` for Java. Python needs its packages installed first
(`pip install -r requirements.txt`, ideally in a virtual environment), and Node.js needs `npm ci`.

Each version has 40 tests that run without a Kafka broker.

## Configuration

The defaults are the same everywhere. Java reads `Java/service/src/main/resources/application.yml`; the other versions
read environment variables, listed in their READMEs. The H2 web console exists only in the Java version.

## Known behavior shared by all versions

The alternative-route builder can repeat cities, for example
`Chicago,St. Louis,St. Louis,St. Louis,Memphis,Nashville`. The repeats count as extra hops, which raises that
route's delay score, and they are stored if the route is chosen. This comes from the Java original and the ports
reproduce it deliberately, so that all six give the same results.

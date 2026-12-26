//! Entry point: wires the components, starts Kafka, the agent loop and the REST API.
use std::sync::Arc;
use std::time::Duration;

use cargo_router::agents::{AgenticLoop, RerouteDecider, WeatherRiskAssessor};
use cargo_router::config::Settings;
use cargo_router::repository::Repository;
use cargo_router::weather::WeatherMonitor;
use cargo_router::{api, listener};
use rdkafka::ClientConfig;
use rdkafka::producer::{Producer, ThreadedProducer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let settings = Settings::from_env();
    let repository = Arc::new(Repository::new()?);

    let producer: Arc<ThreadedProducer<_>> = Arc::new(
        ClientConfig::new()
            .set("bootstrap.servers", &settings.kafka_bootstrap_servers)
            .create::<ThreadedProducer<rdkafka::producer::DefaultProducerContext>>()?,
    );
    let consumer = listener::consumer(&settings)?;
    tokio::spawn(listener::listen(consumer, repository.clone()));

    let agent = AgenticLoop {
        repository: repository.clone(),
        assessor: WeatherRiskAssessor::new(WeatherMonitor::new(&settings.weather_api_url)?),
        decider: RerouteDecider::new(repository.clone(), producer.clone(), &settings),
        interval: Duration::from_millis(settings.agent_interval_ms),
        risk_threshold: settings.risk_threshold,
    };
    tokio::spawn(agent.run());

    let address = format!("0.0.0.0:{}", settings.server_port);
    let server = tokio::net::TcpListener::bind(&address).await?;
    log::info!("cargo-router listening on port {}", settings.server_port);
    axum::serve(server, api::router(repository))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    producer.flush(Duration::from_secs(10))?;
    Ok(())
}

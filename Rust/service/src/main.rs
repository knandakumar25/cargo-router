//! Entry point: wires the components, starts Kafka, the agent loop and the REST API.
mod agents;
mod api;
mod config;
mod listener;
mod repository;

use std::sync::Arc;
use std::time::Duration;

use agents::{AgenticLoop, RerouteDecider};
use cargo_router::{OpenMeteo, Router};
use config::Settings;
use rdkafka::ClientConfig;
use rdkafka::producer::{Producer, ThreadedProducer};
use repository::Repository;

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

    let mut router = Router::new(OpenMeteo::new(&settings.weather_api_url)?);
    router.risk_threshold = settings.risk_threshold;
    router.min_improvement = settings.min_improvement_threshold;
    let agent = AgenticLoop {
        repository: repository.clone(),
        router,
        decider: RerouteDecider::new(repository.clone(), producer.clone(), &settings),
        interval: Duration::from_millis(settings.agent_interval_ms),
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

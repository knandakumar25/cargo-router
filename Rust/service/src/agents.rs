//! Rerouting and the scheduled loop.
use std::sync::Arc;
use std::time::Duration;

use rdkafka::producer::{BaseRecord, DefaultProducerContext, ThreadedProducer};
use serde::Serialize;

use crate::config::Settings;
use crate::repository::{Repository, RouteDecision, ShipmentRecord};
use cargo_router::{Recommendation, Router};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RerouteCommand<'a> {
    shipment_id: &'a str,
    driver_id: &'a str,
    previous_route: &'a str,
    recommended_route: &'a str,
    risk_score: f64,
    trigger: &'a str,
    /// Epoch seconds, as the Java serializer writes it.
    issued_at: f64,
}

/// Publishes a reroute command, updates the shipment and writes the audit record.
pub struct RerouteDecider {
    repository: Arc<Repository>,
    producer: Arc<ThreadedProducer<DefaultProducerContext>>,
    topic: String,
}

impl RerouteDecider {
    pub fn new(
        repository: Arc<Repository>,
        producer: Arc<ThreadedProducer<DefaultProducerContext>>,
        settings: &Settings,
    ) -> Self {
        Self {
            repository,
            producer,
            topic: settings.kafka_outbound_topic.clone(),
        }
    }

    fn act(&self, shipment: &ShipmentRecord, advice: &Recommendation) -> rusqlite::Result<()> {
        let new_route = advice.new_route.clone();
        log::info!(
            "Rerouting {} | {} -> {new_route}",
            shipment.shipment_id,
            shipment.current_route
        );

        let command = RerouteCommand {
            shipment_id: &shipment.shipment_id,
            driver_id: &shipment.driver_id,
            previous_route: &shipment.current_route,
            recommended_route: &new_route,
            risk_score: advice.new_risk,
            trigger: &advice.trigger,
            issued_at: chrono::Utc::now().timestamp_micros() as f64 / 1e6,
        };
        let payload = serde_json::to_string(&command).expect("a command always serialises");
        let record = BaseRecord::to(&self.topic)
            .key(&shipment.shipment_id)
            .payload(&payload);
        if let Err((error, _)) = self.producer.send(record) {
            log::error!(
                "Publishing reroute for {} failed: {error}",
                shipment.shipment_id
            );
        }

        self.repository.reroute(&RouteDecision {
            id: 0,
            shipment_id: shipment.shipment_id.clone(),
            driver_id: shipment.driver_id.clone(),
            previous_route: shipment.current_route.clone(),
            new_route,
            previous_risk: advice.previous_risk,
            new_risk: advice.new_risk,
            trigger: advice.trigger.clone(),
            decided_at: String::new(),
        })
    }
}

pub struct AgenticLoop {
    pub repository: Arc<Repository>,
    pub router: Router,
    pub decider: RerouteDecider,
    pub interval: Duration,
}

impl AgenticLoop {
    /// Waits a fixed delay after each cycle, so cycles never overlap.
    pub async fn run(self) {
        loop {
            if let Err(error) = self.cycle().await {
                log::error!("Agent cycle failed: {error}");
            }
            tokio::time::sleep(self.interval).await;
        }
    }

    async fn cycle(&self) -> rusqlite::Result<()> {
        for shipment in self.repository.monitored_shipments()? {
            if shipment.current_route.trim().is_empty() {
                log::warn!(
                    "Shipment {} has no current route - skipping",
                    shipment.shipment_id
                );
                continue;
            }
            if let Some(advice) = self.router.recommend(&shipment.current_route).await {
                self.decider.act(&shipment, &advice)?;
            }
        }
        Ok(())
    }
}

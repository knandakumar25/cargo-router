//! Risk assessment, route ranking, rerouting and the scheduled loop.
use std::sync::Arc;
use std::time::Duration;

use rdkafka::producer::{BaseRecord, DefaultProducerContext, ThreadedProducer};
use serde::Serialize;

use crate::aggregator::build_alternatives;
use crate::config::Settings;
use crate::repository::{Repository, RouteDecision, ShipmentRecord};
use crate::weather::{WeatherMonitor, WeatherReport};

const HOURS_PER_HOP: f64 = 1.5;

#[derive(Clone)]
pub struct Assessment {
    pub risk_score: f64,
    pub trigger: String,
}

pub trait RiskAssessor {
    fn score(&self, waypoints: &[String]) -> impl Future<Output = Assessment> + Send;
}

/// The worst single waypoint dominates the route.
pub struct WeatherRiskAssessor {
    weather: WeatherMonitor,
}

impl WeatherRiskAssessor {
    pub fn new(weather: WeatherMonitor) -> Self {
        Self { weather }
    }
}

impl RiskAssessor for WeatherRiskAssessor {
    async fn score(&self, waypoints: &[String]) -> Assessment {
        let mut worst = WeatherReport::default();
        let mut worst_city = waypoints.first().map_or("UNKNOWN", String::as_str);
        for city in waypoints {
            let report = self.weather.assess(city.trim()).await;
            if report.risk_score > worst.risk_score {
                (worst, worst_city) = (report, city);
            }
        }
        Assessment {
            risk_score: worst.risk_score,
            trigger: build_trigger(worst.weather_code, worst.wind_speed_kph, worst_city),
        }
    }
}

fn build_trigger(code: i64, wind: f64, city: &str) -> String {
    let condition = match code {
        95.. => "THUNDERSTORM",
        85.. => "SNOW_SHOWERS",
        80.. => "RAIN_SHOWERS",
        71.. => "HEAVY_SNOW",
        51.. => "RAIN",
        45.. => "FOG",
        _ if wind > 80.0 => "HIGH_WINDS",
        _ => "CLEAR",
    };
    format!(
        "WEATHER_{condition}@{}",
        city.to_uppercase().replace(' ', "_")
    )
}

/// Scored as weather_risk * 0.70 + normalised delay * 0.30; lower is better.
pub struct RouteCandidate {
    pub waypoints: Vec<String>,
    pub weather_risk: f64,
    pub composite_score: f64,
}

impl RouteCandidate {
    pub fn new(waypoints: Vec<String>, weather_risk: f64, delay_hrs: f64) -> Self {
        let normalised = delay_hrs.clamp(0.0, 24.0) / 24.0;
        Self {
            waypoints,
            weather_risk,
            composite_score: weather_risk * 0.70 + normalised * 0.30,
        }
    }
}

/// A single pass for the minimum; ties go to the first candidate, as in the Java heap.
pub async fn rank<A: RiskAssessor>(
    assessor: &A,
    alternatives: Vec<Vec<String>>,
    baseline_hops: usize,
) -> Option<RouteCandidate> {
    let mut best: Option<RouteCandidate> = None;
    for waypoints in alternatives {
        let risk = assessor.score(&waypoints).await.risk_score;
        let delay = (waypoints.len() as f64 - baseline_hops as f64) * HOURS_PER_HOP;
        let candidate = RouteCandidate::new(waypoints, risk, delay);
        if best
            .as_ref()
            .is_none_or(|b| candidate.composite_score < b.composite_score)
        {
            best = Some(candidate);
        }
    }
    best
}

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
    min_improvement: f64,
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
            min_improvement: settings.min_improvement_threshold,
        }
    }

    fn act(
        &self,
        shipment: &ShipmentRecord,
        best: &RouteCandidate,
        current: &Assessment,
    ) -> rusqlite::Result<()> {
        let improvement = current.risk_score - best.weather_risk;
        if improvement < self.min_improvement {
            log::info!(
                "Reroute skipped for {} - improvement {improvement} below threshold",
                shipment.shipment_id
            );
            return Ok(());
        }
        let new_route = best.waypoints.join(",");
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
            risk_score: best.weather_risk,
            trigger: &current.trigger,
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
            previous_risk: current.risk_score,
            new_risk: best.weather_risk,
            trigger: current.trigger.clone(),
            decided_at: String::new(),
        })
    }
}

pub struct AgenticLoop<A> {
    pub repository: Arc<Repository>,
    pub assessor: A,
    pub decider: RerouteDecider,
    pub interval: Duration,
    pub risk_threshold: f64,
}

impl<A: RiskAssessor> AgenticLoop<A> {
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
            let waypoints: Vec<String> = shipment
                .current_route
                .split(',')
                .map(String::from)
                .collect();
            let current = self.assessor.score(&waypoints).await;
            log::info!(
                "Shipment {} - current route risk: {} ({})",
                shipment.shipment_id,
                current.risk_score,
                current.trigger
            );
            if current.risk_score < self.risk_threshold {
                continue;
            }
            let alternatives = build_alternatives(&shipment.current_route);
            match rank(&self.assessor, alternatives, waypoints.len()).await {
                Some(best) => self.decider.act(&shipment, &best, &current)?,
                None => log::warn!(
                    "No alternative routes found for shipment {}",
                    shipment.shipment_id
                ),
            }
        }
        Ok(())
    }
}

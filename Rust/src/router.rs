//! The library's entry point.
use crate::agents::{Assessment, RiskAssessor, WeatherRiskAssessor, rank};
use crate::aggregator::{build_alternatives, build_initial_route};
use crate::weather::{OpenMeteo, WeatherSource};

/// A route worth switching to.
#[derive(Debug, Clone, PartialEq)]
pub struct Recommendation {
    pub previous_route: String,
    pub new_route: String,
    pub previous_risk: f64,
    pub new_risk: f64,
    pub trigger: String,
}

/// Routes are comma-separated city names, such as "Chicago,Indianapolis,Louisville,Nashville".
pub struct Router<W = OpenMeteo> {
    assessor: WeatherRiskAssessor<W>,
    pub risk_threshold: f64,
    pub min_improvement: f64,
}

impl<W: WeatherSource + Sync> Router<W> {
    /// Uses a 0.65 risk threshold and a 0.10 minimum improvement.
    pub fn new(weather: W) -> Self {
        Self {
            assessor: WeatherRiskAssessor::new(weather),
            risk_threshold: 0.65,
            min_improvement: 0.10,
        }
    }

    /// A route between two cities or warehouse IDs; `None` if no city can be derived from an ID.
    pub fn build_route(&self, origin_id: &str, destination_id: &str) -> Option<String> {
        build_initial_route(Some(origin_id), Some(destination_id))
    }

    pub async fn assess(&self, route: &str) -> Assessment {
        let waypoints: Vec<String> = route.split(',').map(String::from).collect();
        self.assessor.score(&waypoints).await
    }

    /// `None` if the route is below the threshold or no alternative is enough of an improvement.
    pub async fn recommend(&self, route: &str) -> Option<Recommendation> {
        let current = self.assess(route).await;
        if current.risk_score < self.risk_threshold {
            return None;
        }
        let hops = route.split(',').count();
        let best = rank(&self.assessor, build_alternatives(route), hops).await?;
        if current.risk_score - best.weather_risk < self.min_improvement {
            return None;
        }
        Some(Recommendation {
            previous_route: route.to_string(),
            new_route: best.waypoints.join(","),
            previous_risk: current.risk_score,
            new_risk: best.weather_risk,
            trigger: current.trigger,
        })
    }
}

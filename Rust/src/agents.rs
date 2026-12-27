//! Risk assessment and route ranking.
use crate::weather::{WeatherReport, WeatherSource};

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
pub struct WeatherRiskAssessor<W> {
    weather: W,
}

impl<W> WeatherRiskAssessor<W> {
    pub fn new(weather: W) -> Self {
        Self { weather }
    }
}

impl<W: WeatherSource + Sync> RiskAssessor for WeatherRiskAssessor<W> {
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

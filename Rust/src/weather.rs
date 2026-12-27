//! Live weather per waypoint city from Open-Meteo (no API key required).
use std::time::Duration;

use serde::Deserialize;

fn coordinates(city: &str) -> Option<(f64, f64)> {
    Some(match city {
        "Chicago" => (41.8781, -87.6298),
        "Indianapolis" => (39.7684, -86.1581),
        "Louisville" => (38.2527, -85.7585),
        "Nashville" => (36.1627, -86.7816),
        "Atlanta" => (33.7490, -84.3880),
        "Memphis" => (35.1495, -90.0490),
        "Dallas" => (32.7767, -96.7970),
        "Houston" => (29.7604, -95.3698),
        "Denver" => (39.7392, -104.9903),
        "Salt Lake City" => (40.7608, -111.8910),
        "Los Angeles" => (34.0522, -118.2437),
        "Seattle" => (47.6062, -122.3321),
        "New York" => (40.7128, -74.0060),
        "Philadelphia" => (39.9526, -75.1652),
        "Pittsburgh" => (40.4406, -79.9959),
        "Columbus" => (39.9612, -82.9988),
        "Cleveland" => (41.4993, -81.6944),
        "Detroit" => (42.3314, -83.0458),
        "Milwaukee" => (43.0389, -87.9065),
        "St. Louis" => (38.6270, -90.1994),
        "Kansas City" => (39.0997, -94.5786),
        "Cincinnati" => (39.1031, -84.5120),
        "Charlotte" => (35.2271, -80.8431),
        "Birmingham" => (33.5186, -86.8104),
        "Little Rock" => (34.7465, -92.2896),
        "Oklahoma City" => (35.4676, -97.5164),
        "Austin" => (30.2672, -97.7431),
        "San Antonio" => (29.4241, -98.4936),
        "Albuquerque" => (35.0844, -106.6504),
        "Las Vegas" => (36.1699, -115.1398),
        "Phoenix" => (33.4484, -112.0740),
        "Portland" => (45.5051, -122.6750),
        "Boston" => (42.3601, -71.0589),
        "Baltimore" => (39.2904, -76.6122),
        _ => return None,
    })
}

#[derive(Default, Clone, Copy)]
pub struct WeatherReport {
    pub wind_speed_kph: f64,
    pub weather_code: i64,
    pub risk_score: f64,
}

/// WMO weather code plus wind speed, mapped to a [0, 1] risk score.
pub fn code_to_risk(code: i64, wind_kph: f64) -> f64 {
    let base: f64 = match code {
        95.. => 0.90, // thunderstorm / hail
        85.. => 0.75, // snow showers
        80.. => 0.50, // rain showers
        71.. => 0.70, // snow
        51.. => 0.45, // drizzle / rain
        45.. => 0.30, // fog
        _ => 0.05,    // clear / cloudy
    };
    (base + ((wind_kph / 80.0) * 0.15).min(0.15)).min(1.0)
}

#[derive(Deserialize)]
struct Response {
    current_weather: Option<Current>,
}

#[derive(Deserialize)]
struct Current {
    #[serde(default)]
    weathercode: i64,
    #[serde(default)]
    windspeed: f64,
}

/// Supplies the weather for a city. Implement it to replace Open-Meteo.
pub trait WeatherSource {
    fn assess(&self, city: &str) -> impl Future<Output = WeatherReport> + Send;
}

/// The default [`WeatherSource`].
pub struct OpenMeteo {
    api_url: String,
    client: reqwest::Client,
}

impl OpenMeteo {
    pub const URL: &str = "https://api.open-meteo.com/v1/forecast";

    pub fn new(api_url: &str) -> reqwest::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(Self {
            api_url: api_url.into(),
            client,
        })
    }

    async fn fetch(
        &self,
        latitude: f64,
        longitude: f64,
    ) -> Result<Option<Current>, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!(
            "{}?latitude={latitude}&longitude={longitude}&current_weather=true",
            self.api_url
        );
        let body = self
            .client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        Ok(serde_json::from_str::<Response>(&body)?.current_weather)
    }
}

impl WeatherSource for OpenMeteo {
    /// Fails open: any API problem yields a zero-risk report.
    async fn assess(&self, city: &str) -> WeatherReport {
        let Some((latitude, longitude)) = coordinates(city) else {
            return WeatherReport::default();
        };
        match self.fetch(latitude, longitude).await {
            Ok(Some(current)) => WeatherReport {
                wind_speed_kph: current.windspeed,
                weather_code: current.weathercode,
                risk_score: code_to_risk(current.weathercode, current.windspeed),
            },
            Ok(None) => {
                log::warn!("Null weather response for {city} - returning zero-risk");
                WeatherReport::default()
            }
            Err(error) => {
                log::warn!("Weather API unavailable for {city} ({error}), defaulting to zero risk");
                WeatherReport::default()
            }
        }
    }
}

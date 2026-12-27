//! Runtime settings from environment variables. Defaults match the Java application.yml.
use std::str::FromStr;

pub struct Settings {
    pub server_port: u16,
    pub kafka_bootstrap_servers: String,
    pub kafka_group_id: String,
    pub kafka_auto_offset_reset: String,
    pub kafka_inbound_topic: String,
    pub kafka_outbound_topic: String,
    pub weather_api_url: String,
    pub agent_interval_ms: u64,
    pub risk_threshold: f64,
    pub min_improvement_threshold: f64,
}

fn env(name: &str, fallback: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

fn number<T: FromStr>(name: &str, fallback: &str) -> T {
    env(name, fallback)
        .parse()
        .unwrap_or_else(|_| panic!("{name} is not a valid number"))
}

impl Settings {
    pub fn from_env() -> Self {
        Self {
            server_port: number("SERVER_PORT", "28500"),
            kafka_bootstrap_servers: env("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092"),
            kafka_group_id: env("KAFKA_GROUP_ID", "cargo-router-group"),
            kafka_auto_offset_reset: env("KAFKA_AUTO_OFFSET_RESET", "latest"),
            kafka_inbound_topic: env("KAFKA_INBOUND_TOPIC", "cargo-updates"),
            kafka_outbound_topic: env("KAFKA_OUTBOUND_TOPIC", "reroute-commands"),
            weather_api_url: env("WEATHER_API_URL", "https://api.open-meteo.com/v1/forecast"),
            agent_interval_ms: number("AGENT_INTERVAL_MS", "60000"),
            risk_threshold: number("RISK_THRESHOLD", "0.65"),
            min_improvement_threshold: number("MIN_IMPROVEMENT_THRESHOLD", "0.10"),
        }
    }
}

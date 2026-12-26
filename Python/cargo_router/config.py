"""Runtime settings, read from environment variables. Defaults match the Java application.yml."""
import os
from dataclasses import dataclass


@dataclass(frozen=True)
class Settings:
    server_port: int = 28500
    kafka_bootstrap_servers: str = "localhost:9092"
    kafka_group_id: str = "cargo-router-group"
    kafka_auto_offset_reset: str = "latest"
    kafka_inbound_topic: str = "cargo-updates"
    kafka_outbound_topic: str = "reroute-commands"
    weather_api_url: str = "https://api.open-meteo.com/v1/forecast"
    agent_interval_ms: int = 60000
    risk_threshold: float = 0.65
    min_improvement_threshold: float = 0.10

    @classmethod
    def from_env(cls) -> "Settings":
        overrides = {}
        for name, field in cls.__dataclass_fields__.items():
            value = os.environ.get(name.upper())
            if value:
                overrides[name] = type(field.default)(value)
        return cls(**overrides)

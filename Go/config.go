package main

import (
	"log"
	"os"
	"strconv"
	"time"
)

// Settings come from environment variables; defaults match the Java application.yml.
type Settings struct {
	ServerPort              string
	KafkaBootstrapServers   string
	KafkaGroupID            string
	KafkaAutoOffsetReset    string
	KafkaInboundTopic       string
	KafkaOutboundTopic      string
	WeatherAPIURL           string
	AgentInterval           time.Duration
	RiskThreshold           float64
	MinImprovementThreshold float64
}

func env(name, fallback string) string {
	if value := os.Getenv(name); value != "" {
		return value
	}
	return fallback
}

func number(name, fallback string) float64 {
	value, err := strconv.ParseFloat(env(name, fallback), 64)
	if err != nil {
		log.Fatalf("%s: %v", name, err)
	}
	return value
}

func loadSettings() Settings {
	return Settings{
		ServerPort:              env("SERVER_PORT", "28500"),
		KafkaBootstrapServers:   env("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092"),
		KafkaGroupID:            env("KAFKA_GROUP_ID", "cargo-router-group"),
		KafkaAutoOffsetReset:    env("KAFKA_AUTO_OFFSET_RESET", "latest"),
		KafkaInboundTopic:       env("KAFKA_INBOUND_TOPIC", "cargo-updates"),
		KafkaOutboundTopic:      env("KAFKA_OUTBOUND_TOPIC", "reroute-commands"),
		WeatherAPIURL:           env("WEATHER_API_URL", "https://api.open-meteo.com/v1/forecast"),
		AgentInterval:           time.Duration(number("AGENT_INTERVAL_MS", "60000")) * time.Millisecond,
		RiskThreshold:           number("RISK_THRESHOLD", "0.65"),
		MinImprovementThreshold: number("MIN_IMPROVEMENT_THRESHOLD", "0.10"),
	}
}

// Runtime settings from environment variables. Defaults match the Java application.yml.
export function loadSettings(env = process.env) {
  return {
    serverPort: Number(env.SERVER_PORT || 28500),
    kafkaBootstrapServers: env.KAFKA_BOOTSTRAP_SERVERS || 'localhost:9092',
    kafkaGroupId: env.KAFKA_GROUP_ID || 'cargo-router-group',
    kafkaAutoOffsetReset: env.KAFKA_AUTO_OFFSET_RESET || 'latest',
    kafkaInboundTopic: env.KAFKA_INBOUND_TOPIC || 'cargo-updates',
    kafkaOutboundTopic: env.KAFKA_OUTBOUND_TOPIC || 'reroute-commands',
    weatherApiUrl: env.WEATHER_API_URL || 'https://api.open-meteo.com/v1/forecast',
    agentIntervalMs: Number(env.AGENT_INTERVAL_MS || 60000),
    riskThreshold: Number(env.RISK_THRESHOLD || 0.65),
    minImprovementThreshold: Number(env.MIN_IMPROVEMENT_THRESHOLD || 0.1),
  };
}

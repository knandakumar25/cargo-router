using System.Globalization;

namespace CargoRouter.Service;

/// <summary>Runtime settings from environment variables. Defaults match the Java application.yml.</summary>
public sealed record Settings(
    int ServerPort,
    string KafkaBootstrapServers,
    string KafkaGroupId,
    string KafkaAutoOffsetReset,
    string KafkaInboundTopic,
    string KafkaOutboundTopic,
    string WeatherApiUrl,
    int AgentIntervalMs,
    double RiskThreshold,
    double MinImprovementThreshold)
{
    public static Settings FromEnvironment() => new(
        int.Parse(Env("SERVER_PORT", "28500")),
        Env("KAFKA_BOOTSTRAP_SERVERS", "localhost:9092"),
        Env("KAFKA_GROUP_ID", "cargo-router-group"),
        Env("KAFKA_AUTO_OFFSET_RESET", "latest"),
        Env("KAFKA_INBOUND_TOPIC", "cargo-updates"),
        Env("KAFKA_OUTBOUND_TOPIC", "reroute-commands"),
        Env("WEATHER_API_URL", "https://api.open-meteo.com/v1/forecast"),
        int.Parse(Env("AGENT_INTERVAL_MS", "60000")),
        double.Parse(Env("RISK_THRESHOLD", "0.65"), CultureInfo.InvariantCulture),
        double.Parse(Env("MIN_IMPROVEMENT_THRESHOLD", "0.10"), CultureInfo.InvariantCulture));

    private static string Env(string name, string fallback) =>
        Environment.GetEnvironmentVariable(name) is { Length: > 0 } value ? value : fallback;
}

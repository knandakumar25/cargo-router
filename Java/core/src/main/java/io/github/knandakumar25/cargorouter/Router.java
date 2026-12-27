package io.github.knandakumar25.cargorouter;

import java.util.Optional;

/**
 * The library's entry point. Routes are comma-separated city names, such as
 * "Chicago,Indianapolis,Louisville,Nashville".
 */
public class Router {

    private final ShipmentAggregator aggregator = new ShipmentAggregator();
    private final RiskAssessor riskAssessor;
    private final RouteRanker ranker;
    private final double riskThreshold;
    private final double minImprovement;

    /** Uses a 0.65 risk threshold and a 0.10 minimum improvement. */
    public Router(WeatherSource weather) {
        this(weather, 0.65, 0.10);
    }

    public Router(WeatherSource weather, double riskThreshold, double minImprovement) {
        this.riskAssessor = new RiskAssessor(weather);
        this.ranker = new RouteRanker(riskAssessor, aggregator);
        this.riskThreshold = riskThreshold;
        this.minImprovement = minImprovement;
    }

    /** A route between two cities or warehouse IDs. */
    public String buildRoute(String originId, String destinationId) {
        return aggregator.buildInitialRoute(originId, destinationId);
    }

    /** Scores a route. */
    public RiskAssessor.AssessmentResult assess(String route) {
        return riskAssessor.score(route.split(","));
    }

    /** Empty if the route is below the threshold or no alternative is enough of an improvement. */
    public Optional<Recommendation> recommend(String route) {
        RiskAssessor.AssessmentResult current = assess(route);
        if (current.riskScore() < riskThreshold) {
            return Optional.empty();
        }
        return ranker.rank("", route, route.split(",").length)
                .filter(best -> current.riskScore() - best.getWeatherRisk() >= minImprovement)
                .map(best -> new Recommendation(route, best.waypointsAsString().replace(" → ", ","),
                        current.riskScore(), best.getWeatherRisk(), current.trigger()));
    }
}

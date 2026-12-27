package io.github.knandakumar25.cargorouter;

/** A route worth switching to. */
public record Recommendation(String previousRoute, String newRoute,
                             double previousRisk, double newRisk, String trigger) {}

// The library's core: risk assessment, route ranking and the CargoRouter facade.
import * as defaultAggregator from './aggregator.js';
import { createWeatherMonitor } from './weather.js';

const OPEN_METEO_URL = 'https://api.open-meteo.com/v1/forecast';
const HOURS_PER_HOP = 1.5;

function buildTrigger(code, wind, city) {
  let condition = wind > 80 ? 'HIGH_WINDS' : 'CLEAR';
  if (code >= 95) condition = 'THUNDERSTORM';
  else if (code >= 85) condition = 'SNOW_SHOWERS';
  else if (code >= 80) condition = 'RAIN_SHOWERS';
  else if (code >= 71) condition = 'HEAVY_SNOW';
  else if (code >= 51) condition = 'RAIN';
  else if (code >= 45) condition = 'FOG';
  return `WEATHER_${condition}@${city.toUpperCase().replaceAll(' ', '_')}`;
}

// The worst single waypoint dominates the route.
export function createRiskAssessor(weather) {
  return {
    async score(waypoints) {
      let worst = { riskScore: 0, weatherCode: 0, windSpeedKph: 0 };
      let worstCity = waypoints[0] ?? 'UNKNOWN';
      for (const city of waypoints) {
        const report = await weather.assess(city.trim());
        if (report.riskScore > worst.riskScore) [worst, worstCity] = [report, city];
      }
      return { riskScore: worst.riskScore, trigger: buildTrigger(worst.weatherCode, worst.windSpeedKph, worstCity) };
    },
  };
}

// compositeScore = weatherRisk * 0.70 + normalised delay * 0.30; lower is better.
export function routeCandidate(shipmentId, waypoints, weatherRisk, estimatedDelayHrs) {
  const normalised = Math.max(0, Math.min(estimatedDelayHrs, 24)) / 24;
  return { shipmentId, waypoints, weatherRisk, estimatedDelayHrs, compositeScore: weatherRisk * 0.7 + normalised * 0.3 };
}

export function createRouteRanker(assessor, aggregator, logger = {}) {
  return {
    // A single pass for the minimum; ties go to the first candidate, as in the Java heap.
    async rank(shipmentId, currentRoute, baselineHops) {
      let best = null;
      for (const waypoints of aggregator.buildAlternatives(currentRoute)) {
        const { riskScore } = await assessor.score(waypoints);
        const candidate = routeCandidate(shipmentId, waypoints, riskScore, (waypoints.length - baselineHops) * HOURS_PER_HOP);
        if (!best || candidate.compositeScore < best.compositeScore) best = candidate;
      }
      if (best) logger.info?.(`Best alternative for ${shipmentId}: ${best.waypoints.join(' → ')} (score=${best.compositeScore})`);
      return best;
    },
  };
}

// Routes are comma-separated city names. weather is any object with assess(city).
// The logger is silent unless one is passed (console works).
export function createCargoRouter({ weather, riskThreshold = 0.65, minImprovement = 0.1, logger = {} } = {}) {
  const assessor = createRiskAssessor(weather ?? createWeatherMonitor(OPEN_METEO_URL, logger));
  const ranker = createRouteRanker(assessor, defaultAggregator, logger);
  const assess = (route) => assessor.score(route.split(','));

  return {
    buildRoute: defaultAggregator.buildInitialRoute,
    assess,
    // null if the route is below the threshold or no alternative is enough of an improvement.
    async recommend(route, shipmentId = '') {
      const current = await assess(route);
      if (current.riskScore < riskThreshold) return null;
      const best = await ranker.rank(shipmentId, route, route.split(',').length);
      if (!best || current.riskScore - best.weatherRisk < minImprovement) return null;
      return {
        previousRoute: route,
        newRoute: best.waypoints.join(','),
        previousRisk: current.riskScore,
        newRisk: best.weatherRisk,
        trigger: current.trigger,
      };
    },
  };
}

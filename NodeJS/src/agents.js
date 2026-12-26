// Risk assessment, route ranking, rerouting and the scheduled loop.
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

export function createRouteRanker(assessor, aggregator) {
  return {
    // A single pass for the minimum; ties go to the first candidate, as in the Java heap.
    async rank(shipmentId, currentRoute, baselineHops) {
      let best = null;
      for (const waypoints of aggregator.buildAlternatives(currentRoute)) {
        const { riskScore } = await assessor.score(waypoints);
        const candidate = routeCandidate(shipmentId, waypoints, riskScore, (waypoints.length - baselineHops) * HOURS_PER_HOP);
        if (!best || candidate.compositeScore < best.compositeScore) best = candidate;
      }
      if (best) console.log(`Best alternative for ${shipmentId}: ${best.waypoints.join(' → ')} (score=${best.compositeScore})`);
      return best;
    },
  };
}

// Publishes a reroute command, updates the shipment and writes the audit record.
export function createRerouteDecider(repository, producer, settings) {
  return {
    async act(shipment, best, currentRisk, trigger) {
      const improvement = currentRisk - best.weatherRisk;
      if (improvement < settings.minImprovementThreshold) {
        console.log(`Reroute skipped for ${shipment.shipmentId} - improvement ${improvement} below threshold`);
        return;
      }
      const { shipmentId, driverId, currentRoute: previousRoute } = shipment;
      const newRoute = best.waypoints.join(',');
      console.log(`Rerouting ${shipmentId} | ${previousRoute} -> ${newRoute} | riskDelta=${-improvement}`);

      const command = {
        shipmentId, driverId, previousRoute, recommendedRoute: newRoute, riskScore: best.weatherRisk, trigger,
        issuedAt: Date.now() / 1000, // epoch seconds, as the Java serializer writes it
      };
      producer
        .send({ topic: settings.kafkaOutboundTopic, messages: [{ key: shipmentId, value: JSON.stringify(command) }] })
        .catch((error) => console.error(`Publishing reroute for ${shipmentId} failed: ${error.message}`));

      repository.reroute(
        { ...shipment, currentRoute: newRoute, status: 'REROUTED' },
        { shipmentId, driverId, previousRoute, newRoute, previousRisk: currentRisk, newRisk: best.weatherRisk, trigger },
      );
    },
  };
}

export function createAgenticLoop(repository, assessor, ranker, decider, settings) {
  async function evaluate(shipment) {
    const route = shipment.currentRoute;
    if (!route?.trim()) {
      console.warn(`Shipment ${shipment.shipmentId} has no current route - skipping`);
      return;
    }
    const waypoints = route.split(',');
    const { riskScore, trigger } = await assessor.score(waypoints);
    console.log(`Shipment ${shipment.shipmentId} - current route risk: ${riskScore} (${trigger})`);
    if (riskScore < settings.riskThreshold) return;

    const best = await ranker.rank(shipment.shipmentId, route, waypoints.length);
    if (!best) console.warn(`No alternative routes found for shipment ${shipment.shipmentId}`);
    else await decider.act(shipment, best, riskScore, trigger);
  }

  let timer;
  // Fixed delay: the next cycle is scheduled only after this one ends.
  async function run() {
    try {
      for (const shipment of repository.monitoredShipments()) await evaluate(shipment);
    } catch (error) {
      console.error('Agent cycle failed', error);
    }
    timer = setTimeout(run, settings.agentIntervalMs);
  }
  return { start: run, stop: () => clearTimeout(timer) };
}

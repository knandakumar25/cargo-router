// Rerouting and the scheduled loop.
// Publishes a reroute command, updates the shipment and writes the audit record.
export function createRerouteDecider(repository, producer, settings) {
  return {
    async act(shipment, advice) {
      const { shipmentId, driverId, currentRoute: previousRoute } = shipment;
      const { newRoute, previousRisk, newRisk, trigger } = advice;
      console.log(`Rerouting ${shipmentId} | ${previousRoute} -> ${newRoute} | riskDelta=${newRisk - previousRisk}`);

      const command = {
        shipmentId, driverId, previousRoute, recommendedRoute: newRoute, riskScore: newRisk, trigger,
        issuedAt: Date.now() / 1000, // epoch seconds, as the Java serializer writes it
      };
      producer
        .send({ topic: settings.kafkaOutboundTopic, messages: [{ key: shipmentId, value: JSON.stringify(command) }] })
        .catch((error) => console.error(`Publishing reroute for ${shipmentId} failed: ${error.message}`));

      repository.reroute(
        { ...shipment, currentRoute: newRoute, status: 'REROUTED' },
        { shipmentId, driverId, previousRoute, newRoute, previousRisk, newRisk, trigger },
      );
    },
  };
}

export function createAgenticLoop(repository, router, decider, settings) {
  async function evaluate(shipment) {
    const route = shipment.currentRoute;
    if (!route?.trim()) {
      console.warn(`Shipment ${shipment.shipmentId} has no current route - skipping`);
      return;
    }
    const advice = await router.recommend(route, shipment.shipmentId);
    if (advice) await decider.act(shipment, advice);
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

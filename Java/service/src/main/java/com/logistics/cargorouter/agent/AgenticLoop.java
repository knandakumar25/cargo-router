package com.logistics.cargorouter.agent;

import io.github.knandakumar25.cargorouter.Router;
import java.util.List;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.scheduling.annotation.Scheduled;
import org.springframework.stereotype.Component;

import com.logistics.cargorouter.entity.ShipmentRecord;
import com.logistics.cargorouter.repository.ShipmentRepository;

/**
 * Scheduled agentic loop that evaluates every active shipment each cycle:
 *   ① Monitor  — load ACTIVE/REROUTED shipments
 *   ② Assess   — score current route weather risk
 *   ③ Predict  — rank alternatives via min-heap
 *   ④ Act      — publish reroute command + persist audit if improvement > threshold
 */
@Component
public class AgenticLoop {

    private static final Logger log = LoggerFactory.getLogger(AgenticLoop.class);

    private final ShipmentRepository shipmentRepository;
    private final Router             router;
    private final RerouteDecider     rerouteDecider;

    public AgenticLoop(ShipmentRepository shipmentRepository,
                       Router router,
                       RerouteDecider rerouteDecider) {
        this.shipmentRepository = shipmentRepository;
        this.router             = router;
        this.rerouteDecider     = rerouteDecider;
    }

    /** Runs every {@code general.agent-interval-ms} ms (default 60 s). Fixed delay prevents overlapping cycles. */
    @Scheduled(fixedDelayString = "${general.agent-interval-ms:60000}")
    public void cycle() {
        // ① Monitor
        List<ShipmentRecord> activeShipments = shipmentRepository.findByStatus("ACTIVE");
        activeShipments.addAll(shipmentRepository.findByStatus("REROUTED"));

        if (activeShipments.isEmpty()) {
            log.debug("Agent cycle: no active shipments to evaluate.");
            return;
        }

        log.info("Agent cycle started — evaluating {} shipment(s)", activeShipments.size());

        for (ShipmentRecord shipment : activeShipments) {
            evaluateShipment(shipment);
        }

        log.info("Agent cycle complete.");
    }

    private void evaluateShipment(ShipmentRecord shipment) {
        String currentRoute = shipment.getCurrentRoute();
        if (currentRoute == null || currentRoute.isBlank()) {
            log.warn("Shipment {} has no current route — skipping", shipment.getShipmentId());
            return;
        }

        router.recommend(currentRoute)
                .ifPresent(advice -> rerouteDecider.act(shipment, advice));
    }
}

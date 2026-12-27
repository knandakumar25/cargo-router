package com.logistics.cargorouter.agent;

import io.github.knandakumar25.cargorouter.Recommendation;
import java.util.Objects;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.kafka.core.KafkaTemplate;
import org.springframework.stereotype.Component;

import com.logistics.cargorouter.entity.RouteDecision;
import com.logistics.cargorouter.entity.ShipmentRecord;
import com.logistics.cargorouter.foundation.RerouteCommand;
import com.logistics.cargorouter.repository.RouteDecisionRepository;
import com.logistics.cargorouter.repository.ShipmentRepository;

/**
 * Acts on a routing decision: publishes a RerouteCommand to Kafka, updates the
 * ShipmentRecord, and persists a RouteDecision for audit.
 */
@Component
public class RerouteDecider {

    private static final Logger log = LoggerFactory.getLogger(RerouteDecider.class);

    private final KafkaTemplate<String, RerouteCommand> kafkaTemplate;
    private final ShipmentRepository                    shipmentRepository;
    private final RouteDecisionRepository               decisionRepository;

    @Value("${general.kafka-outbound-topic}")
    private String rerouteTopic;

    public RerouteDecider(KafkaTemplate<String, RerouteCommand> kafkaTemplate,
                          ShipmentRepository shipmentRepository,
                          RouteDecisionRepository decisionRepository) {
        this.kafkaTemplate = kafkaTemplate;
        this.shipmentRepository = shipmentRepository;
        this.decisionRepository = decisionRepository;
    }

    /**
     * Commits a reroute: publishes to Kafka, updates the DB record, writes an audit entry.
     *
     * @param shipment the active shipment under review
     * @param advice   the route the library recommends switching to
     */
    public void act(ShipmentRecord shipment, Recommendation advice) {

        String shipmentId    = Objects.requireNonNull(shipment.getShipmentId());
        String previousRoute = shipment.getCurrentRoute();
        String newRoute      = advice.newRoute();
        String trigger       = advice.trigger();

        log.info("Rerouting {} | {} → {} | riskDelta={}", shipmentId, previousRoute, newRoute,
                advice.newRisk() - advice.previousRisk());

        // 1. Publish to Kafka outbound topic
        RerouteCommand command = new RerouteCommand(
                shipment.getShipmentId(),
                shipment.getDriverId(),
                previousRoute,
                newRoute,
                advice.newRisk(),
                trigger
        );
        kafkaTemplate.send(rerouteTopic, shipmentId, command);

        // 2. Update ShipmentRecord (currentRoute + status)
        shipment.setCurrentRoute(newRoute);
        shipment.setStatus("REROUTED");
        shipmentRepository.save(shipment);

        // 3. Persist audit record
        RouteDecision decision = new RouteDecision(
                shipment.getShipmentId(),
                shipment.getDriverId(),
                previousRoute,
                newRoute,
                advice.previousRisk(),
                advice.newRisk(),
                trigger
        );
        decisionRepository.save(decision);
    }
}

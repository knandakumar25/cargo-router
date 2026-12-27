package main

// Rerouting and the scheduled loop.

import (
	"context"
	"encoding/json"
	"log"
	"strings"
	"time"

	cargorouter "github.com/knandakumar25/cargo-router/Go"
	"github.com/twmb/franz-go/pkg/kgo"
)

// rerouteDecider publishes a command, updates the shipment and writes the audit record.
type rerouteDecider struct {
	repository *repository
	producer   *kgo.Client
	settings   Settings
}

type rerouteCommand struct {
	ShipmentID       string  `json:"shipmentId"`
	DriverID         string  `json:"driverId"`
	PreviousRoute    string  `json:"previousRoute"`
	RecommendedRoute string  `json:"recommendedRoute"`
	RiskScore        float64 `json:"riskScore"`
	Trigger          string  `json:"trigger"`
	IssuedAt         float64 `json:"issuedAt"` // epoch seconds, as the Java serializer writes it
}

func (d *rerouteDecider) act(shipment ShipmentRecord, advice cargorouter.Recommendation) error {
	previous, next := shipment.CurrentRoute, advice.NewRoute
	log.Printf("Rerouting %s | %s -> %s", shipment.ShipmentID, previous, next)

	payload, err := json.Marshal(rerouteCommand{
		shipment.ShipmentID, shipment.DriverID, previous, next, advice.NewRisk, advice.Trigger,
		float64(time.Now().UnixMicro()) / 1e6,
	})
	if err != nil {
		return err
	}
	record := &kgo.Record{Topic: d.settings.KafkaOutboundTopic, Key: []byte(shipment.ShipmentID), Value: payload}
	d.producer.Produce(context.Background(), record, func(_ *kgo.Record, err error) {
		if err != nil {
			log.Printf("Publishing reroute for %s failed: %v", shipment.ShipmentID, err)
		}
	})

	shipment.CurrentRoute, shipment.Status = next, "REROUTED"
	return d.repository.reroute(shipment, RouteDecision{
		ShipmentID: shipment.ShipmentID, DriverID: shipment.DriverID,
		PreviousRoute: previous, NewRoute: next,
		PreviousRisk: advice.PreviousRisk, NewRisk: advice.NewRisk, Trigger: advice.Trigger,
	})
}

type agenticLoop struct {
	repository *repository
	router     *cargorouter.Router
	decider    *rerouteDecider
	settings   Settings
}

// run waits a fixed delay after each cycle, so cycles never overlap.
func (l *agenticLoop) run(ctx context.Context) {
	for {
		if err := l.cycle(ctx); err != nil {
			log.Printf("Agent cycle failed: %v", err)
		}
		select {
		case <-ctx.Done():
			return
		case <-time.After(l.settings.AgentInterval):
		}
	}
}

func (l *agenticLoop) cycle(ctx context.Context) error {
	shipments, err := l.repository.monitoredShipments()
	if err != nil {
		return err
	}
	for _, shipment := range shipments {
		if ctx.Err() != nil {
			return nil
		}
		if strings.TrimSpace(shipment.CurrentRoute) == "" {
			log.Printf("Shipment %s has no current route - skipping", shipment.ShipmentID)
			continue
		}
		advice, ok := l.router.Recommend(ctx, shipment.CurrentRoute)
		if !ok {
			continue
		}
		if err := l.decider.act(shipment, advice); err != nil {
			return err
		}
	}
	return nil
}

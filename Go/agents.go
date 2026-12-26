package main

// Risk assessment, route ranking, rerouting and the scheduled loop.

import (
	"context"
	"encoding/json"
	"log"
	"strings"
	"time"

	"github.com/twmb/franz-go/pkg/kgo"
)

const hoursPerHop = 1.5

type assessment struct {
	riskScore float64
	trigger   string
}

type riskAssessor interface {
	score(ctx context.Context, waypoints []string) assessment
}

// weatherRiskAssessor lets the worst single waypoint dominate the route.
type weatherRiskAssessor struct{ weather *weatherMonitor }

func (a *weatherRiskAssessor) score(ctx context.Context, waypoints []string) assessment {
	var worst weatherReport
	worstCity := "UNKNOWN"
	if len(waypoints) > 0 {
		worstCity = waypoints[0]
	}
	for _, city := range waypoints {
		if report := a.weather.assess(ctx, strings.TrimSpace(city)); report.riskScore > worst.riskScore {
			worst, worstCity = report, city
		}
	}
	return assessment{worst.riskScore, buildTrigger(worst.weatherCode, worst.windSpeedKph, worstCity)}
}

func buildTrigger(code int, wind float64, city string) string {
	condition := "CLEAR"
	switch {
	case code >= 95:
		condition = "THUNDERSTORM"
	case code >= 85:
		condition = "SNOW_SHOWERS"
	case code >= 80:
		condition = "RAIN_SHOWERS"
	case code >= 71:
		condition = "HEAVY_SNOW"
	case code >= 51:
		condition = "RAIN"
	case code >= 45:
		condition = "FOG"
	case wind > 80:
		condition = "HIGH_WINDS"
	}
	return "WEATHER_" + condition + "@" + strings.ReplaceAll(strings.ToUpper(city), " ", "_")
}

// routeCandidate is scored as weatherRisk*0.70 + normalised delay*0.30; lower is better.
type routeCandidate struct {
	waypoints      []string
	weatherRisk    float64
	compositeScore float64
}

func newCandidate(waypoints []string, weatherRisk, delayHrs float64) routeCandidate {
	normalised := max(0.0, min(delayHrs, 24.0)) / 24.0
	return routeCandidate{waypoints, weatherRisk, weatherRisk*0.70 + normalised*0.30}
}

type routeRanker struct {
	assessor     riskAssessor
	alternatives func(currentRoute string) [][]string
}

// rank takes a single pass for the minimum; ties go to the first candidate, as in the Java heap.
func (r *routeRanker) rank(ctx context.Context, shipmentID, currentRoute string, baselineHops int) (routeCandidate, bool) {
	var best routeCandidate
	found := false
	for _, waypoints := range r.alternatives(currentRoute) {
		risk := r.assessor.score(ctx, waypoints).riskScore
		candidate := newCandidate(waypoints, risk, float64(len(waypoints)-baselineHops)*hoursPerHop)
		if !found || candidate.compositeScore < best.compositeScore {
			best, found = candidate, true
		}
	}
	if found {
		log.Printf("Best alternative for %s: %s (score=%v)", shipmentID, strings.Join(best.waypoints, " → "), best.compositeScore)
	}
	return best, found
}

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

func (d *rerouteDecider) act(shipment ShipmentRecord, best routeCandidate, currentRisk float64, trigger string) error {
	improvement := currentRisk - best.weatherRisk
	if improvement < d.settings.MinImprovementThreshold {
		log.Printf("Reroute skipped for %s - improvement %v below threshold", shipment.ShipmentID, improvement)
		return nil
	}
	previous, next := shipment.CurrentRoute, strings.Join(best.waypoints, ",")
	log.Printf("Rerouting %s | %s -> %s", shipment.ShipmentID, previous, next)

	payload, err := json.Marshal(rerouteCommand{
		shipment.ShipmentID, shipment.DriverID, previous, next, best.weatherRisk, trigger,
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
		PreviousRisk: currentRisk, NewRisk: best.weatherRisk, Trigger: trigger,
	})
}

type agenticLoop struct {
	repository *repository
	assessor   riskAssessor
	ranker     *routeRanker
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
		waypoints := strings.Split(shipment.CurrentRoute, ",")
		current := l.assessor.score(ctx, waypoints)
		log.Printf("Shipment %s - current route risk: %v (%s)", shipment.ShipmentID, current.riskScore, current.trigger)
		if current.riskScore < l.settings.RiskThreshold {
			continue
		}
		best, found := l.ranker.rank(ctx, shipment.ShipmentID, shipment.CurrentRoute, len(waypoints))
		if !found {
			log.Printf("No alternative routes found for shipment %s", shipment.ShipmentID)
			continue
		}
		if err := l.decider.act(shipment, best, current.riskScore, current.trigger); err != nil {
			return err
		}
	}
	return nil
}

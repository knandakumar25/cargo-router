package cargorouter

// Risk assessment and route ranking.

import (
	"context"
	"strings"
)

const hoursPerHop = 1.5

// Assessment is the weather risk of a route, decided by its worst waypoint.
type Assessment struct {
	RiskScore float64
	Trigger   string
}

type riskAssessor interface {
	score(ctx context.Context, waypoints []string) Assessment
}

// weatherRiskAssessor lets the worst single waypoint dominate the route.
type weatherRiskAssessor struct{ weather WeatherSource }

func (a *weatherRiskAssessor) score(ctx context.Context, waypoints []string) Assessment {
	var worst WeatherReport
	worstCity := "UNKNOWN"
	if len(waypoints) > 0 {
		worstCity = waypoints[0]
	}
	for _, city := range waypoints {
		if report := a.weather.Assess(ctx, strings.TrimSpace(city)); report.RiskScore > worst.RiskScore {
			worst, worstCity = report, city
		}
	}
	return Assessment{worst.RiskScore, buildTrigger(worst.WeatherCode, worst.WindSpeedKph, worstCity)}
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
func (r *routeRanker) rank(ctx context.Context, _, currentRoute string, baselineHops int) (routeCandidate, bool) {
	var best routeCandidate
	found := false
	for _, waypoints := range r.alternatives(currentRoute) {
		risk := r.assessor.score(ctx, waypoints).RiskScore
		candidate := newCandidate(waypoints, risk, float64(len(waypoints)-baselineHops)*hoursPerHop)
		if !found || candidate.compositeScore < best.compositeScore {
			best, found = candidate, true
		}
	}
	return best, found
}

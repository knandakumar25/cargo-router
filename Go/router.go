// Package cargorouter assesses the weather risk of a freight route and recommends a safer one.
//
// Routes are comma-separated city names, such as "Chicago,Indianapolis,Louisville,Nashville".
package cargorouter

import (
	"context"
	"fmt"
	"strings"
)

// Router holds the decision settings. Create one with New, then change any field.
type Router struct {
	Weather        WeatherSource
	RiskThreshold  float64
	MinImprovement float64
}

// Recommendation is a route worth switching to.
type Recommendation struct {
	PreviousRoute string
	NewRoute      string
	PreviousRisk  float64
	NewRisk       float64
	Trigger       string
}

// New returns a Router that uses Open-Meteo, a 0.65 risk threshold and a 0.10 minimum improvement.
func New() *Router {
	return &Router{Weather: NewOpenMeteo(""), RiskThreshold: 0.65, MinImprovement: 0.10}
}

// BuildRoute returns a route between two cities or warehouse IDs.
func (r *Router) BuildRoute(originID, destinationID string) (route string, err error) {
	defer func() {
		if recover() != nil {
			err = fmt.Errorf("cargorouter: cannot derive a city from %q or %q", originID, destinationID)
		}
	}()
	return buildInitialRoute(originID, destinationID), nil
}

// Assess scores a route.
func (r *Router) Assess(ctx context.Context, route string) Assessment {
	return r.assessor().score(ctx, strings.Split(route, ","))
}

// Recommend returns false if the route is below the threshold or no alternative is enough of an improvement.
func (r *Router) Recommend(ctx context.Context, route string) (Recommendation, bool) {
	current := r.Assess(ctx, route)
	if current.RiskScore < r.RiskThreshold {
		return Recommendation{}, false
	}
	ranker := routeRanker{assessor: r.assessor(), alternatives: buildAlternatives}
	best, found := ranker.rank(ctx, "", route, len(strings.Split(route, ",")))
	if !found || current.RiskScore-best.weatherRisk < r.MinImprovement {
		return Recommendation{}, false
	}
	next := strings.Join(best.waypoints, ",")
	return Recommendation{route, next, current.RiskScore, best.weatherRisk, current.Trigger}, true
}

func (r *Router) assessor() riskAssessor { return &weatherRiskAssessor{weather: r.Weather} }

package cargorouter

import (
	"context"
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"
)

type fakeAssessor func(waypoints []string) float64

func (f fakeAssessor) score(_ context.Context, waypoints []string) Assessment {
	return Assessment{f(waypoints), "TEST"}
}

func fakeRanker(alternatives [][]string, risk fakeAssessor) *routeRanker {
	return &routeRanker{assessor: risk, alternatives: func(string) [][]string { return alternatives }}
}

func letters(s string) []string { return strings.Split(s, "") }

func constant(risk float64) fakeAssessor { return func([]string) float64 { return risk } }

func composite(risk float64, count, baseline int) float64 {
	delay := float64(count-baseline) * 1.5
	return risk*0.70 + max(0, min(delay, 24))/24*0.30
}

func TestRankEmptyOrSingleWaypoint(t *testing.T) {
	for _, route := range []string{"", "Chicago", " "} {
		t.Run(fmt.Sprintf("%q", route), func(t *testing.T) {
			if _, found := fakeRanker(nil, constant(0)).rank(t.Context(), "SHP-EMPTY", route, 1); found {
				t.Fatal("expected no candidate")
			}
		})
	}
}

func TestRankPowerOfTwoCandidatesWithIdenticalRisk(t *testing.T) {
	for _, lengths := range [][]int{{2}, {2, 4}, {2, 3, 4, 5}, {2, 3, 4, 5, 6, 7, 8, 9}} {
		t.Run(fmt.Sprint(len(lengths)), func(t *testing.T) {
			var candidates [][]string
			var scores []float64
			for _, n := range lengths {
				candidates = append(candidates, letters("ABCDEFGHI"[:n]))
				scores = append(scores, composite(0.5, n, 3))
			}
			best, found := fakeRanker(candidates, constant(0.5)).rank(t.Context(), "SHP-HEAP", "X,Y,Z", 3)
			if !found || math.Abs(best.compositeScore-slices.Min(scores)) > 1e-9 || best.weatherRisk != 0.5 {
				t.Fatalf("got %+v", best)
			}
		})
	}
}

func TestRankVaryingRiskReturnsLowestCompositeScore(t *testing.T) {
	risks := map[string]float64{"ABC": 0.9, "ADE": 0.1, "AFGH": 0.5}
	candidates := [][]string{letters("ABC"), letters("ADE"), letters("AFGH")}
	risk := fakeAssessor(func(w []string) float64 { return risks[strings.Join(w, "")] })
	best, _ := fakeRanker(candidates, risk).rank(t.Context(), "SHP-RISK", "X,Y,Z", 3)
	if best.weatherRisk != 0.1 {
		t.Fatalf("got %+v", best)
	}
}

func TestRankSingleAlternativeIsAlwaysReturned(t *testing.T) {
	best, found := fakeRanker([][]string{letters("ABC")}, constant(0.75)).rank(t.Context(), "SHP-SOLO", "X,Y,Z", 3)
	if !found || !slices.Equal(best.waypoints, letters("ABC")) {
		t.Fatalf("got %+v", best)
	}
}

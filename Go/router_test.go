package cargorouter_test

import (
	"context"
	"strings"
	"testing"

	cargorouter "github.com/knandakumar25/cargo-router/Go"
)

const stormRoute = "Chicago,Indianapolis,Louisville,Nashville"

type fakeWeather map[string]float64

func (f fakeWeather) Assess(_ context.Context, city string) cargorouter.WeatherReport {
	return cargorouter.WeatherReport{WeatherCode: 95, RiskScore: f[city]}
}

func router(weather fakeWeather) *cargorouter.Router {
	r := cargorouter.New()
	r.Weather = weather
	return r
}

func TestRecommendsSaferRouteAroundStorm(t *testing.T) {
	advice, ok := router(fakeWeather{"Indianapolis": 0.9}).Recommend(t.Context(), stormRoute)
	if !ok || strings.Split(advice.NewRoute, ",")[1] == "Indianapolis" || advice.NewRisk >= advice.PreviousRisk {
		t.Fatalf("got %+v %v", advice, ok)
	}
	if advice.Trigger != "WEATHER_THUNDERSTORM@INDIANAPOLIS" {
		t.Fatalf("got %s", advice.Trigger)
	}
}

func TestKeepsRouteBelowThreshold(t *testing.T) {
	if _, ok := router(fakeWeather{}).Recommend(t.Context(), stormRoute); ok {
		t.Fatal("expected no recommendation")
	}
}

func TestKeepsRouteWhenNoAlternativeIsBetterEnough(t *testing.T) {
	if _, ok := router(fakeWeather{"Chicago": 0.9}).Recommend(t.Context(), stormRoute); ok {
		t.Fatal("expected no recommendation")
	}
}

func TestBuildRoute(t *testing.T) {
	route, err := router(fakeWeather{}).BuildRoute("Chicago", "Nashville")
	if err != nil || !strings.HasSuffix(route, "Nashville") {
		t.Fatalf("got %q %v", route, err)
	}
	if _, err := router(fakeWeather{}).BuildRoute("------", "Nashville"); err == nil {
		t.Fatal("expected an error")
	}
}

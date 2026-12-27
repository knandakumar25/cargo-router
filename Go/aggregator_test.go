package cargorouter

import (
	"fmt"
	"strings"
	"testing"
)

const (
	chicago   = "d5566b15-b071-4acf-8e8e-c98433083b2d"
	nashville = "50d33715-4c77-4dd9-8b9d-ff1ca372a2a2"
	dallas    = "c42f0de8-b4f0-4167-abd1-ae79e5e18eea"
	houston   = "172eb8f3-1033-4fb6-b66b-d0df09df3161"
	fullRoute = "Chicago,Indianapolis,Louisville,Nashville"
)

func TestAlternativesForEmptyOrSingleWaypoint(t *testing.T) {
	for _, route := range []string{"", "Chicago", " "} {
		t.Run(fmt.Sprintf("%q", route), func(t *testing.T) {
			if got := buildAlternatives(route); len(got) != 0 {
				t.Fatalf("got %v", got)
			}
		})
	}
}

func TestAlternativesForValidRoute(t *testing.T) {
	if len(buildAlternatives("Chicago,Nashville")) == 0 {
		t.Fatal("expected alternatives")
	}
}

func TestAlternativesDoNotRepeatCurrentFirstHop(t *testing.T) {
	alternatives := buildAlternatives(fullRoute)
	if len(alternatives) == 0 {
		t.Fatal("expected alternatives")
	}
	for _, alt := range alternatives {
		if alt[1] == "Indianapolis" {
			t.Fatalf("repeated first hop: %v", alt)
		}
	}
}

func TestAlternativesShareOriginAndDestination(t *testing.T) {
	for _, alt := range buildAlternatives(fullRoute) {
		if alt[0] != "Chicago" || alt[len(alt)-1] != "Nashville" {
			t.Fatalf("got %v", alt)
		}
	}
}

func expectCity(t *testing.T, id, want string) {
	t.Run(fmt.Sprintf("%q", id), func(t *testing.T) {
		if got := resolveCity(id); got != want {
			t.Fatalf("got %s, want %s", got, want)
		}
	})
}

// Go strings cannot be null, so "null" and empty are the same input; blank covers the second case.
func TestResolveCityNullOrEmpty(t *testing.T) {
	expectCity(t, "", "Chicago")
	expectCity(t, "   ", "Chicago")
}

func TestResolveCityShortID(t *testing.T) {
	for _, id := range []string{"a", "ab", "abc", "abcd", "abcde"} {
		expectCity(t, id, "Chicago")
	}
}

func TestResolveCityKnownCatalogID(t *testing.T) {
	expectCity(t, chicago, "Chicago")
	expectCity(t, dallas, "Dallas")
	expectCity(t, "b145f396-de9b-42f1-9cc9-f5b52c3a941c", "Atlanta")
	expectCity(t, "f4372224-759f-43b3-bc83-ca6106bba1af", "Los Angeles")
	expectCity(t, nashville, "Nashville")
	expectCity(t, houston, "Houston")
	expectCity(t, "65e4544d-42ae-4751-9580-bdcb90e5fcda", "Denver")
	expectCity(t, "745bee4e-710c-4538-8df1-5c146e1092a6", "Philadelphia")
}

func TestInitialRouteWithEmptyFields(t *testing.T) {
	for _, ids := range [][2]string{{"", nashville}, {chicago, ""}, {"", ""}} {
		t.Run(fmt.Sprintf("%q", ids), func(t *testing.T) {
			if buildInitialRoute(ids[0], ids[1]) == "" {
				t.Fatal("expected a route")
			}
		})
	}
}

func TestInitialRouteStartsAndEndsCorrectly(t *testing.T) {
	for _, c := range [][4]string{{chicago, nashville, "Chicago", "Nashville"}, {dallas, houston, "Dallas", "Houston"}} {
		t.Run(c[2], func(t *testing.T) {
			hops := strings.Split(buildInitialRoute(c[0], c[1]), ",")
			if hops[0] != c[2] || hops[len(hops)-1] != c[3] {
				t.Fatalf("got %v", hops)
			}
		})
	}
}

func TestInitialRouteHasAtLeastTwoHops(t *testing.T) {
	if len(strings.Split(buildInitialRoute(chicago, nashville), ",")) < 2 {
		t.Fatal("too short")
	}
}

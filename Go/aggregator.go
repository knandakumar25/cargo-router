package cargorouter

// Multi-hop routes from a static corridor graph, and warehouse ID to city resolution.

import (
	"slices"
	"strings"
	"unicode"
)

const defaultCity = "Chicago"

var segmentIndex = map[string][]string{
	"Chicago":        {"Indianapolis", "Milwaukee", "St. Louis"},
	"Indianapolis":   {"Louisville", "Columbus", "Cincinnati"},
	"Louisville":     {"Nashville", "Lexington", "Cincinnati"},
	"Nashville":      {"Atlanta", "Memphis", "Knoxville"},
	"Atlanta":        {"Charlotte", "Birmingham", "Savannah"},
	"Memphis":        {"Little Rock", "Jackson", "Nashville"},
	"Dallas":         {"Oklahoma City", "Austin", "Houston"},
	"Houston":        {"San Antonio", "Baton Rouge", "Austin"},
	"Denver":         {"Albuquerque", "Colorado Springs", "Salt Lake City"},
	"Salt Lake City": {"Las Vegas", "Boise", "Denver"},
	"Los Angeles":    {"San Diego", "Las Vegas", "Phoenix"},
	"Seattle":        {"Portland", "Boise", "Spokane"},
	"New York":       {"Philadelphia", "Boston", "Newark"},
	"Philadelphia":   {"Baltimore", "New York", "Pittsburgh"},
	"Pittsburgh":     {"Cleveland", "Columbus", "Philadelphia"},
	"Columbus":       {"Indianapolis", "Cleveland", "Pittsburgh"},
	"Cleveland":      {"Pittsburgh", "Detroit", "Columbus"},
	"Detroit":        {"Cleveland", "Chicago", "Toledo"},
	"Milwaukee":      {"Chicago", "Madison", "Green Bay"},
	"St. Louis":      {"Kansas City", "Memphis", "Chicago"},
	"Kansas City":    {"St. Louis", "Omaha", "Wichita"},
}

// Warehouse/store UUID prefixes to city.
var waypointCatalog = map[string]string{
	"d5566b": "Chicago", "c42f0d": "Dallas", "b145f3": "Atlanta", "f43722": "Los Angeles",
	"50d337": "Nashville", "172eb8": "Houston", "65e454": "Denver", "745bee": "Philadelphia",
}

// resolveCity maps a location ID to a city. It panics on an ID made only of
// separators, which the listener recovers from (Java throws there too).
func resolveCity(locationID string) string {
	if strings.TrimSpace(locationID) == "" {
		return defaultCity
	}
	if _, ok := segmentIndex[locationID]; ok {
		return locationID
	}
	runes := []rune(locationID)
	if len(runes) < 6 {
		return defaultCity
	}
	if city, ok := waypointCatalog[strings.ToLower(string(runes[:6]))]; ok {
		return city
	}
	first, _, _ := strings.Cut(strings.TrimSpace(strings.ReplaceAll(locationID, "-", " ")), " ")
	name := []rune(strings.ToLower(first))
	name[0] = unicode.ToUpper(name[0])
	return string(name)
}

func buildInitialRoute(originID, destinationID string) string {
	origin, destination := resolveCity(originID), resolveCity(destinationID)
	path := findPath(origin, destination, nil, 8)
	if len(path) == 0 {
		path = []string{origin, destination}
	}
	return strings.Join(path, ",")
}

// buildAlternatives returns routes that each use a different first hop from the origin.
func buildAlternatives(currentRoute string) [][]string {
	waypoints := strings.Split(currentRoute, ",")
	if len(waypoints) < 2 {
		return nil
	}
	origin := strings.TrimSpace(waypoints[0])
	destination := strings.TrimSpace(waypoints[len(waypoints)-1])

	var alternatives [][]string
	for _, via := range segmentIndex[origin] {
		if via == strings.TrimSpace(waypoints[1]) {
			continue
		}
		path := []string{origin, via}
		// The remainder repeats earlier cities; kept as is to match the Java output.
		if remainder := findPath(via, destination, []string{origin, via}, 6); len(remainder) > 0 {
			path = append(path, remainder[1:]...)
		} else {
			path = append(path, destination)
		}
		alternatives = append(alternatives, path)
	}
	return alternatives
}

// findPath is a depth-first search; nil means unreachable within depth.
func findPath(current, destination string, visited []string, depth int) []string {
	if current == destination {
		return append(slices.Clone(visited), destination)
	}
	if depth == 0 {
		return nil
	}
	for _, next := range segmentIndex[current] {
		if slices.Contains(visited, next) {
			continue
		}
		if result := findPath(next, destination, append(slices.Clone(visited), current), depth-1); result != nil {
			return result
		}
	}
	return nil
}

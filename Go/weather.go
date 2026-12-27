package cargorouter

import (
	"context"
	"encoding/json"
	"fmt"
	"net/http"
	"time"
)

var cityCoords = map[string][2]float64{
	"Chicago": {41.8781, -87.6298}, "Indianapolis": {39.7684, -86.1581}, "Louisville": {38.2527, -85.7585},
	"Nashville": {36.1627, -86.7816}, "Atlanta": {33.7490, -84.3880}, "Memphis": {35.1495, -90.0490},
	"Dallas": {32.7767, -96.7970}, "Houston": {29.7604, -95.3698}, "Denver": {39.7392, -104.9903},
	"Salt Lake City": {40.7608, -111.8910}, "Los Angeles": {34.0522, -118.2437}, "Seattle": {47.6062, -122.3321},
	"New York": {40.7128, -74.0060}, "Philadelphia": {39.9526, -75.1652}, "Pittsburgh": {40.4406, -79.9959},
	"Columbus": {39.9612, -82.9988}, "Cleveland": {41.4993, -81.6944}, "Detroit": {42.3314, -83.0458},
	"Milwaukee": {43.0389, -87.9065}, "St. Louis": {38.6270, -90.1994}, "Kansas City": {39.0997, -94.5786},
	"Cincinnati": {39.1031, -84.5120}, "Charlotte": {35.2271, -80.8431}, "Birmingham": {33.5186, -86.8104},
	"Little Rock": {34.7465, -92.2896}, "Oklahoma City": {35.4676, -97.5164}, "Austin": {30.2672, -97.7431},
	"San Antonio": {29.4241, -98.4936}, "Albuquerque": {35.0844, -106.6504}, "Las Vegas": {36.1699, -115.1398},
	"Phoenix": {33.4484, -112.0740}, "Portland": {45.5051, -122.6750}, "Boston": {42.3601, -71.0589},
	"Baltimore": {39.2904, -76.6122},
}

// WeatherReport is the current weather at one city.
type WeatherReport struct {
	WindSpeedKph float64
	WeatherCode  int
	RiskScore    float64
}

// WeatherSource supplies the weather for a city. Implement it to replace Open-Meteo.
type WeatherSource interface {
	Assess(ctx context.Context, city string) WeatherReport
}

// codeToRisk maps a WMO weather code and wind speed to a [0,1] risk score.
func codeToRisk(code int, windKph float64) float64 {
	var base float64
	switch {
	case code >= 95:
		base = 0.90 // thunderstorm / hail
	case code >= 85:
		base = 0.75 // snow showers
	case code >= 80:
		base = 0.50 // rain showers
	case code >= 71:
		base = 0.70 // snow
	case code >= 51:
		base = 0.45 // drizzle / rain
	case code >= 45:
		base = 0.30 // fog
	default:
		base = 0.05 // clear / cloudy
	}
	return min(base+min((windKph/80.0)*0.15, 0.15), 1.0)
}

// OpenMeteo is the default WeatherSource.
type OpenMeteo struct {
	// OnError, if set, is told when a city's weather cannot be fetched.
	OnError func(city string, err error)
	apiURL  string
	client  *http.Client
}

// NewOpenMeteo returns a WeatherSource that reads from apiURL; empty means the public API.
func NewOpenMeteo(apiURL string) *OpenMeteo {
	if apiURL == "" {
		apiURL = "https://api.open-meteo.com/v1/forecast"
	}
	return &OpenMeteo{apiURL: apiURL, client: &http.Client{Timeout: 10 * time.Second}}
}

// Assess fails open: any API problem yields a zero-risk report.
func (m *OpenMeteo) Assess(ctx context.Context, city string) WeatherReport {
	coords, ok := cityCoords[city]
	if !ok {
		return WeatherReport{}
	}
	report, err := m.fetch(ctx, coords)
	if err != nil {
		if m.OnError != nil {
			m.OnError(city, err)
		}
		return WeatherReport{}
	}
	return report
}

func (m *OpenMeteo) fetch(ctx context.Context, coords [2]float64) (WeatherReport, error) {
	url := fmt.Sprintf("%s?latitude=%v&longitude=%v&current_weather=true", m.apiURL, coords[0], coords[1])
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return WeatherReport{}, err
	}
	response, err := m.client.Do(request)
	if err != nil {
		return WeatherReport{}, err
	}
	defer response.Body.Close()
	if response.StatusCode != http.StatusOK {
		return WeatherReport{}, fmt.Errorf("HTTP %d", response.StatusCode)
	}
	var body struct {
		Current *struct {
			Code int     `json:"weathercode"`
			Wind float64 `json:"windspeed"`
		} `json:"current_weather"`
	}
	if err := json.NewDecoder(response.Body).Decode(&body); err != nil {
		return WeatherReport{}, err
	}
	if body.Current == nil {
		return WeatherReport{}, fmt.Errorf("no current_weather in response")
	}
	code, wind := body.Current.Code, body.Current.Wind
	return WeatherReport{WindSpeedKph: wind, WeatherCode: code, RiskScore: codeToRisk(code, wind)}, nil
}

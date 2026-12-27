// Live weather per waypoint city from Open-Meteo (no API key required).
const CITY_COORDS = new Map(Object.entries({
  'Chicago': [41.8781, -87.6298], 'Indianapolis': [39.7684, -86.1581], 'Louisville': [38.2527, -85.7585],
  'Nashville': [36.1627, -86.7816], 'Atlanta': [33.749, -84.388], 'Memphis': [35.1495, -90.049],
  'Dallas': [32.7767, -96.797], 'Houston': [29.7604, -95.3698], 'Denver': [39.7392, -104.9903],
  'Salt Lake City': [40.7608, -111.891], 'Los Angeles': [34.0522, -118.2437], 'Seattle': [47.6062, -122.3321],
  'New York': [40.7128, -74.006], 'Philadelphia': [39.9526, -75.1652], 'Pittsburgh': [40.4406, -79.9959],
  'Columbus': [39.9612, -82.9988], 'Cleveland': [41.4993, -81.6944], 'Detroit': [42.3314, -83.0458],
  'Milwaukee': [43.0389, -87.9065], 'St. Louis': [38.627, -90.1994], 'Kansas City': [39.0997, -94.5786],
  'Cincinnati': [39.1031, -84.512], 'Charlotte': [35.2271, -80.8431], 'Birmingham': [33.5186, -86.8104],
  'Little Rock': [34.7465, -92.2896], 'Oklahoma City': [35.4676, -97.5164], 'Austin': [30.2672, -97.7431],
  'San Antonio': [29.4241, -98.4936], 'Albuquerque': [35.0844, -106.6504], 'Las Vegas': [36.1699, -115.1398],
  'Phoenix': [33.4484, -112.074], 'Portland': [45.5051, -122.675], 'Boston': [42.3601, -71.0589],
  'Baltimore': [39.2904, -76.6122],
}));

const report = (location, windSpeedKph = 0, weatherCode = 0, riskScore = 0) =>
  ({ location, windSpeedKph, weatherCode, riskScore });

// WMO weather code plus wind speed, mapped to a [0, 1] risk score.
export function codeToRisk(code, windKph) {
  let base = 0.05; // clear / cloudy
  if (code >= 95) base = 0.9; // thunderstorm / hail
  else if (code >= 85) base = 0.75; // snow showers
  else if (code >= 80) base = 0.5; // rain showers
  else if (code >= 71) base = 0.7; // snow
  else if (code >= 51) base = 0.45; // drizzle / rain
  else if (code >= 45) base = 0.3; // fog
  return Math.min(base + Math.min((windKph / 80) * 0.15, 0.15), 1);
}

export function createWeatherMonitor(apiUrl, logger = {}) {
  // Fails open: any API problem yields a zero-risk report.
  return {
    async assess(city) {
      const coords = CITY_COORDS.get(city);
      if (!coords) return report(city);
      try {
        const url = `${apiUrl}?latitude=${coords[0]}&longitude=${coords[1]}&current_weather=true`;
        const response = await fetch(url, { signal: AbortSignal.timeout(10_000) });
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        const current = (await response.json())?.current_weather;
        if (!current) {
          logger.warn?.(`Null weather response for ${city} - returning zero-risk`);
          return report(city);
        }
        const code = Number(current.weathercode ?? 0);
        const wind = Number(current.windspeed ?? 0);
        return report(city, wind, code, codeToRisk(code, wind));
      } catch (error) {
        logger.warn?.(`Weather API unavailable for ${city} (${error.message}), defaulting to zero risk`);
        return report(city);
      }
    },
  };
}

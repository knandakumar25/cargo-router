// Builds multi-hop routes from a static corridor graph and resolves warehouse IDs to cities.
const SEGMENT_INDEX = new Map(Object.entries({
  'Chicago': ['Indianapolis', 'Milwaukee', 'St. Louis'],
  'Indianapolis': ['Louisville', 'Columbus', 'Cincinnati'],
  'Louisville': ['Nashville', 'Lexington', 'Cincinnati'],
  'Nashville': ['Atlanta', 'Memphis', 'Knoxville'],
  'Atlanta': ['Charlotte', 'Birmingham', 'Savannah'],
  'Memphis': ['Little Rock', 'Jackson', 'Nashville'],
  'Dallas': ['Oklahoma City', 'Austin', 'Houston'],
  'Houston': ['San Antonio', 'Baton Rouge', 'Austin'],
  'Denver': ['Albuquerque', 'Colorado Springs', 'Salt Lake City'],
  'Salt Lake City': ['Las Vegas', 'Boise', 'Denver'],
  'Los Angeles': ['San Diego', 'Las Vegas', 'Phoenix'],
  'Seattle': ['Portland', 'Boise', 'Spokane'],
  'New York': ['Philadelphia', 'Boston', 'Newark'],
  'Philadelphia': ['Baltimore', 'New York', 'Pittsburgh'],
  'Pittsburgh': ['Cleveland', 'Columbus', 'Philadelphia'],
  'Columbus': ['Indianapolis', 'Cleveland', 'Pittsburgh'],
  'Cleveland': ['Pittsburgh', 'Detroit', 'Columbus'],
  'Detroit': ['Cleveland', 'Chicago', 'Toledo'],
  'Milwaukee': ['Chicago', 'Madison', 'Green Bay'],
  'St. Louis': ['Kansas City', 'Memphis', 'Chicago'],
  'Kansas City': ['St. Louis', 'Omaha', 'Wichita'],
}));

// Warehouse/store UUID prefixes -> city
const WAYPOINT_CATALOG = new Map(Object.entries({
  d5566b: 'Chicago', c42f0d: 'Dallas', b145f3: 'Atlanta', f43722: 'Los Angeles',
  '50d337': 'Nashville', '172eb8': 'Houston', '65e454': 'Denver', '745bee': 'Philadelphia',
}));

const DEFAULT_CITY = 'Chicago';

// Depth-first search; returns an empty array if unreachable within depth.
function findPath(current, destination, visited, depth) {
  if (current === destination) return [...visited, destination];
  if (depth === 0) return [];
  for (const next of SEGMENT_INDEX.get(current) ?? []) {
    if (visited.includes(next)) continue;
    const result = findPath(next, destination, [...visited, current], depth - 1);
    if (result.length) return result;
  }
  return [];
}

export function resolveCity(locationId) {
  if (locationId == null || !locationId.trim()) return DEFAULT_CITY;
  if (SEGMENT_INDEX.has(locationId)) return locationId;
  if (locationId.length < 6) return DEFAULT_CITY;
  const city = WAYPOINT_CATALOG.get(locationId.slice(0, 6).toLowerCase());
  if (city) return city;
  const first = locationId.replaceAll('-', ' ').trim().split(' ')[0];
  if (!first) throw new Error(`cannot derive a city from "${locationId}"`);
  return first[0].toUpperCase() + first.slice(1).toLowerCase();
}

export function buildInitialRoute(originId, destinationId) {
  const origin = resolveCity(originId);
  const destination = resolveCity(destinationId);
  const path = findPath(origin, destination, [], 8);
  return (path.length ? path : [origin, destination]).join(',');
}

// Alternative routes, each using a different first hop from the origin.
export function buildAlternatives(currentRoute) {
  const waypoints = currentRoute.split(',');
  if (waypoints.length < 2) return [];
  const origin = waypoints[0].trim();
  const destination = waypoints.at(-1).trim();

  return (SEGMENT_INDEX.get(origin) ?? [])
    .filter((via) => via !== waypoints[1].trim())
    .map((via) => {
      const remainder = findPath(via, destination, [origin, via], 6);
      // remainder repeats earlier cities; kept as is to match the Java output.
      return [origin, via, ...(remainder.length ? remainder.slice(1) : [destination])];
    });
}

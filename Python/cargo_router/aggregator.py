"""Builds multi-hop routes from a static corridor graph and resolves warehouse IDs to cities."""

SEGMENT_INDEX: dict[str, list[str]] = {
    "Chicago": ["Indianapolis", "Milwaukee", "St. Louis"],
    "Indianapolis": ["Louisville", "Columbus", "Cincinnati"],
    "Louisville": ["Nashville", "Lexington", "Cincinnati"],
    "Nashville": ["Atlanta", "Memphis", "Knoxville"],
    "Atlanta": ["Charlotte", "Birmingham", "Savannah"],
    "Memphis": ["Little Rock", "Jackson", "Nashville"],
    "Dallas": ["Oklahoma City", "Austin", "Houston"],
    "Houston": ["San Antonio", "Baton Rouge", "Austin"],
    "Denver": ["Albuquerque", "Colorado Springs", "Salt Lake City"],
    "Salt Lake City": ["Las Vegas", "Boise", "Denver"],
    "Los Angeles": ["San Diego", "Las Vegas", "Phoenix"],
    "Seattle": ["Portland", "Boise", "Spokane"],
    "New York": ["Philadelphia", "Boston", "Newark"],
    "Philadelphia": ["Baltimore", "New York", "Pittsburgh"],
    "Pittsburgh": ["Cleveland", "Columbus", "Philadelphia"],
    "Columbus": ["Indianapolis", "Cleveland", "Pittsburgh"],
    "Cleveland": ["Pittsburgh", "Detroit", "Columbus"],
    "Detroit": ["Cleveland", "Chicago", "Toledo"],
    "Milwaukee": ["Chicago", "Madison", "Green Bay"],
    "St. Louis": ["Kansas City", "Memphis", "Chicago"],
    "Kansas City": ["St. Louis", "Omaha", "Wichita"],
}

# Warehouse/store UUID prefixes -> city
WAYPOINT_CATALOG = {
    "d5566b": "Chicago",
    "c42f0d": "Dallas",
    "b145f3": "Atlanta",
    "f43722": "Los Angeles",
    "50d337": "Nashville",
    "172eb8": "Houston",
    "65e454": "Denver",
    "745bee": "Philadelphia",
}

DEFAULT_CITY = "Chicago"


class ShipmentAggregator:
    def build_initial_route(self, origin_id: str | None, destination_id: str | None) -> str:
        origin = self.resolve_city(origin_id)
        destination = self.resolve_city(destination_id)
        path = self._find_path(origin, destination, [], 8)
        return ",".join(path or [origin, destination])

    def build_alternatives(self, current_route: str) -> list[list[str]]:
        """Alternative routes, each using a different first hop from the origin."""
        waypoints = current_route.split(",")
        if len(waypoints) < 2:
            return []
        origin, destination = waypoints[0].strip(), waypoints[-1].strip()

        alternatives = []
        for via in SEGMENT_INDEX.get(origin, []):
            if via == waypoints[1].strip():
                continue
            path = [origin, via]
            remainder = self._find_path(via, destination, [origin, via], 6)
            # remainder repeats earlier cities; kept as is to match the Java output.
            path += remainder[1:] if remainder else [destination]
            alternatives.append(path)
        return alternatives

    def _find_path(self, current: str, destination: str, visited: list[str], depth: int) -> list[str]:
        """Depth-first search; returns an empty list if unreachable within depth."""
        if current == destination:
            return [*visited, destination]
        if depth == 0:
            return []
        for next_hop in SEGMENT_INDEX.get(current, []):
            if next_hop not in visited:
                result = self._find_path(next_hop, destination, [*visited, current], depth - 1)
                if result:
                    return result
        return []

    def resolve_city(self, location_id: str | None) -> str:
        if location_id is None or not location_id.strip():
            return DEFAULT_CITY
        if location_id in SEGMENT_INDEX:
            return location_id
        if len(location_id) < 6:
            return DEFAULT_CITY
        city = WAYPOINT_CATALOG.get(location_id[:6].lower())
        if city:
            return city
        first = location_id.replace("-", " ").strip().split(" ")[0]
        return first[0].upper() + first[1:].lower()

import pytest

from cargo_router.aggregator import ShipmentAggregator

CHICAGO = "d5566b15-b071-4acf-8e8e-c98433083b2d"
NASHVILLE = "50d33715-4c77-4dd9-8b9d-ff1ca372a2a2"
ROUTE = "Chicago,Indianapolis,Louisville,Nashville"


@pytest.fixture
def aggregator():
    return ShipmentAggregator()


@pytest.mark.parametrize("route", ["", "Chicago", " "])
def test_alternatives_empty_or_single_waypoint(aggregator, route):
    assert aggregator.build_alternatives(route) == []


def test_alternatives_valid_route_is_non_empty(aggregator):
    assert aggregator.build_alternatives("Chicago,Nashville")


def test_alternatives_do_not_repeat_current_first_hop(aggregator):
    alternatives = aggregator.build_alternatives(ROUTE)
    assert alternatives
    assert all(alt[1] != "Indianapolis" for alt in alternatives)


def test_alternatives_share_origin_and_destination(aggregator):
    for alt in aggregator.build_alternatives(ROUTE):
        assert (alt[0], alt[-1]) == ("Chicago", "Nashville")


@pytest.mark.parametrize("location_id", [None, ""])
def test_resolve_city_null_or_empty(aggregator, location_id):
    assert aggregator.resolve_city(location_id) == "Chicago"


@pytest.mark.parametrize("location_id", ["a", "ab", "abc", "abcd", "abcde"])
def test_resolve_city_short_id(aggregator, location_id):
    assert aggregator.resolve_city(location_id) == "Chicago"


@pytest.mark.parametrize("location_id,city", [
    (CHICAGO, "Chicago"),
    ("c42f0de8-b4f0-4167-abd1-ae79e5e18eea", "Dallas"),
    ("b145f396-de9b-42f1-9cc9-f5b52c3a941c", "Atlanta"),
    ("f4372224-759f-43b3-bc83-ca6106bba1af", "Los Angeles"),
    (NASHVILLE, "Nashville"),
    ("172eb8f3-1033-4fb6-b66b-d0df09df3161", "Houston"),
    ("65e4544d-42ae-4751-9580-bdcb90e5fcda", "Denver"),
    ("745bee4e-710c-4538-8df1-5c146e1092a6", "Philadelphia"),
])
def test_resolve_city_known_catalog_id(aggregator, location_id, city):
    assert aggregator.resolve_city(location_id) == city


@pytest.mark.parametrize("origin,destination", [(None, NASHVILLE), (CHICAGO, None), (None, None)])
def test_initial_route_null_fields_do_not_raise(aggregator, origin, destination):
    assert aggregator.build_initial_route(origin, destination)


@pytest.mark.parametrize("origin,destination,first,last", [
    (CHICAGO, NASHVILLE, "Chicago", "Nashville"),
    ("c42f0de8-b4f0-4167-abd1-ae79e5e18eea", "172eb8f3-1033-4fb6-b66b-d0df09df3161", "Dallas", "Houston"),
])
def test_initial_route_starts_and_ends_correctly(aggregator, origin, destination, first, last):
    hops = aggregator.build_initial_route(origin, destination).split(",")
    assert (hops[0], hops[-1]) == (first, last)


def test_initial_route_has_at_least_two_hops(aggregator):
    assert len(aggregator.build_initial_route(CHICAGO, NASHVILLE).split(",")) >= 2

from unittest.mock import MagicMock

import pytest

from cargo_router.ranker import RouteRanker
from cargo_router.risk import AssessmentResult

NINE = list("ABCDEFGHI")


def make(candidates):
    assessor, aggregator = MagicMock(), MagicMock()
    aggregator.build_alternatives.return_value = candidates
    return assessor, RouteRanker(assessor, aggregator)


def composite(risk, count, baseline):
    delay = (count - baseline) * 1.5
    return risk * 0.70 + max(0.0, min(delay, 24.0)) / 24.0 * 0.30


@pytest.mark.parametrize("route", ["", "Chicago", " "])
def test_rank_empty_or_single_waypoint_returns_none(route):
    _, ranker = make([])
    assert ranker.rank("SHP-EMPTY", route, 1) is None


@pytest.mark.parametrize("lengths", [[2], [2, 4], [2, 3, 4, 5], [2, 3, 4, 5, 6, 7, 8, 9]])
def test_rank_power_of_two_candidates_identical_risk_pops_min_score(lengths):
    assessor, ranker = make([NINE[:n] for n in lengths])
    assessor.score.return_value = AssessmentResult(0.5, "WEATHER_CLEAR@TEST")

    best = ranker.rank("SHP-HEAP", "X,Y,Z", 3)

    assert best.composite_score == pytest.approx(min(composite(0.5, n, 3) for n in lengths), abs=1e-9)
    assert best.weather_risk == pytest.approx(0.5)


def test_rank_varying_risk_returns_lowest_composite_score():
    candidates = [list("ABC"), list("ADE"), list("AFGH")]
    assessor, ranker = make(candidates)
    risks = {"ABC": 0.9, "ADE": 0.1, "AFGH": 0.5}
    assessor.score.side_effect = lambda w: AssessmentResult(risks["".join(w)], "T")

    assert ranker.rank("SHP-RISK", "X,Y,Z", 3).weather_risk == pytest.approx(0.1)


def test_rank_single_alternative_always_returns_it():
    assessor, ranker = make([list("ABC")])
    assessor.score.return_value = AssessmentResult(0.75, "WEATHER_SNOW@B")

    assert ranker.rank("SHP-SOLO", "X,Y,Z", 3).waypoints == list("ABC")

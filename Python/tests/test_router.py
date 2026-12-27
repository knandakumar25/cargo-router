from cargo_router import CargoRouter, WeatherReport

ROUTE = "Chicago,Indianapolis,Louisville,Nashville"


class FakeWeather:
    def __init__(self, **risks):
        self._risks = risks

    def assess(self, city):
        return WeatherReport(city, weather_code=95, risk_score=self._risks.get(city, 0.0))


def test_recommends_a_safer_route_around_a_storm():
    router = CargoRouter(FakeWeather(Indianapolis=0.9))
    advice = router.recommend(ROUTE)
    assert advice.previous_route == ROUTE
    assert "Indianapolis" not in advice.new_route.split(",")[:2]
    assert (advice.previous_risk, advice.trigger) == (0.9, "WEATHER_THUNDERSTORM@INDIANAPOLIS")
    assert advice.new_risk < 0.9


def test_keeps_a_route_below_the_threshold():
    assert CargoRouter(FakeWeather()).recommend(ROUTE) is None


def test_keeps_a_route_when_no_alternative_is_better_enough():
    assert CargoRouter(FakeWeather(Chicago=0.9)).recommend(ROUTE) is None


def test_build_route():
    assert CargoRouter(FakeWeather()).build_route("Chicago", "Nashville").split(",")[-1] == "Nashville"

package io.github.knandakumar25.cargorouter;

import static org.assertj.core.api.Assertions.assertThat;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

class RouterTest {

    private static final String ROUTE = "Chicago,Indianapolis,Louisville,Nashville";

    private static Router stormOver(String city) {
        return new Router(name -> new WeatherReport(name, 0, 95, 0, name.equals(city) ? 0.9 : 0));
    }

    @Test
    void recommendsSaferRouteAroundStorm() {
        Recommendation advice = stormOver("Indianapolis").recommend(ROUTE).orElseThrow();
        assertThat(advice.newRoute().split(",")[1]).isNotEqualTo("Indianapolis");
        assertThat(advice.trigger()).isEqualTo("WEATHER_THUNDERSTORM@INDIANAPOLIS");
        assertThat(advice.newRisk()).isLessThan(advice.previousRisk());
    }

    @ParameterizedTest
    @ValueSource(strings = {"", "Chicago"})
    void keepsRouteWhenNothingIsBetter(String stormCity) {
        assertThat(stormOver(stormCity).recommend(ROUTE)).isEmpty();
    }

    @Test
    void buildsRoute() {
        assertThat(stormOver("").buildRoute("Chicago", "Nashville")).endsWith("Nashville");
    }
}

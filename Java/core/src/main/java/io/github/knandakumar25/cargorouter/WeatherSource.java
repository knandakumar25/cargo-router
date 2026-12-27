package io.github.knandakumar25.cargorouter;

/** Supplies the weather for a city. Implement it to replace Open-Meteo. */
@FunctionalInterface
public interface WeatherSource {

    WeatherReport assess(String city);
}

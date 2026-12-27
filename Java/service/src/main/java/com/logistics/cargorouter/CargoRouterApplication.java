package com.logistics.cargorouter;

import io.github.knandakumar25.cargorouter.OpenMeteoWeather;
import io.github.knandakumar25.cargorouter.Router;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.context.annotation.Bean;
import org.springframework.scheduling.annotation.EnableScheduling;

/**
 * Entry point for the Cargo Router microservice.
 *
 * @EnableScheduling activates AgenticLoop's @Scheduled cycle.
 * The routing itself comes from the cargo-router library.
 */
@SpringBootApplication
@EnableScheduling
public class CargoRouterApplication {

    @Bean
    public Router router(@Value("${general.weather-api-url}") String weatherApiUrl,
                         @Value("${general.risk-threshold:0.65}") double riskThreshold,
                         @Value("${general.min-improvement-threshold:0.10}") double minImprovement) {
        return new Router(new OpenMeteoWeather(weatherApiUrl), riskThreshold, minImprovement);
    }

    public static void main(String[] args) {
        SpringApplication.run(CargoRouterApplication.class, args);
    }
}

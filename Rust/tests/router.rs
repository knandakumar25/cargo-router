use cargo_router::{Router, WeatherReport, WeatherSource};

const ROUTE: &str = "Chicago,Indianapolis,Louisville,Nashville";

struct Storm(&'static str);

impl WeatherSource for Storm {
    async fn assess(&self, city: &str) -> WeatherReport {
        WeatherReport {
            weather_code: 95,
            risk_score: if city == self.0 { 0.9 } else { 0.0 },
            ..WeatherReport::default()
        }
    }
}

#[tokio::test]
async fn recommends_a_safer_route_around_a_storm() {
    let advice = Router::new(Storm("Indianapolis"))
        .recommend(ROUTE)
        .await
        .expect("a recommendation");
    assert_ne!(advice.new_route.split(',').nth(1), Some("Indianapolis"));
    assert_eq!(advice.trigger, "WEATHER_THUNDERSTORM@INDIANAPOLIS");
    assert!(advice.new_risk < advice.previous_risk);
}

#[tokio::test]
async fn keeps_a_route_below_the_threshold() {
    assert!(Router::new(Storm("")).recommend(ROUTE).await.is_none());
}

#[tokio::test]
async fn keeps_a_route_when_no_alternative_is_better_enough() {
    assert!(
        Router::new(Storm("Chicago"))
            .recommend(ROUTE)
            .await
            .is_none()
    );
}

#[test]
fn builds_a_route() {
    let route = Router::new(Storm("")).build_route("Chicago", "Nashville");
    assert!(route.is_some_and(|r| r.ends_with("Nashville")));
}

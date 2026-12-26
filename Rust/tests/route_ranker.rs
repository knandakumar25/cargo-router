use cargo_router::agents::{Assessment, RiskAssessor, rank};
use cargo_router::aggregator::build_alternatives;
use rstest::rstest;

struct Fake<F>(F);

impl<F: Fn(&[String]) -> f64 + Sync> RiskAssessor for Fake<F> {
    async fn score(&self, waypoints: &[String]) -> Assessment {
        Assessment {
            risk_score: (self.0)(waypoints),
            trigger: "TEST".into(),
        }
    }
}

fn route(letters: &str) -> Vec<String> {
    letters.chars().map(String::from).collect()
}

fn composite(risk: f64, count: usize, baseline: usize) -> f64 {
    let delay = (count as f64 - baseline as f64) * 1.5;
    risk * 0.70 + delay.clamp(0.0, 24.0) / 24.0 * 0.30
}

#[rstest]
#[case::empty("")]
#[case::single("Chicago")]
#[case::blank(" ")]
#[tokio::test]
async fn empty_or_single_waypoint_has_no_candidate(#[case] current: &str) {
    assert!(
        rank(&Fake(|_: &[String]| 0.0), build_alternatives(current), 1)
            .await
            .is_none()
    );
}

#[rstest]
#[case::one(&[2])]
#[case::two(&[2, 4])]
#[case::four(&[2, 3, 4, 5])]
#[case::eight(&[2, 3, 4, 5, 6, 7, 8, 9])]
#[tokio::test]
async fn identical_risk_picks_minimum_score(#[case] lengths: &[usize]) {
    let candidates = lengths.iter().map(|&n| route(&"ABCDEFGHI"[..n])).collect();
    let best = rank(&Fake(|_: &[String]| 0.5), candidates, 3)
        .await
        .unwrap();

    let expected = lengths
        .iter()
        .map(|&n| composite(0.5, n, 3))
        .fold(f64::INFINITY, f64::min);
    assert!((best.composite_score - expected).abs() < 1e-9);
    assert!((best.weather_risk - 0.5).abs() < 1e-9);
}

#[tokio::test]
async fn varying_risk_returns_lowest_composite_score() {
    let candidates = vec![route("ABC"), route("ADE"), route("AFGH")];
    let risk = Fake(|w: &[String]| match w.concat().as_str() {
        "ABC" => 0.9,
        "ADE" => 0.1,
        _ => 0.5,
    });
    let best = rank(&risk, candidates, 3).await.unwrap();
    assert!((best.weather_risk - 0.1).abs() < 1e-9);
}

#[tokio::test]
async fn single_alternative_is_always_returned() {
    let best = rank(&Fake(|_: &[String]| 0.75), vec![route("ABC")], 3)
        .await
        .unwrap();
    assert_eq!(best.waypoints, route("ABC"));
}

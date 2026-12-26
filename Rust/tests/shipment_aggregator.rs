use cargo_router::aggregator::{build_alternatives, build_initial_route, resolve_city};
use rstest::rstest;

const CHICAGO: &str = "d5566b15-b071-4acf-8e8e-c98433083b2d";
const NASHVILLE: &str = "50d33715-4c77-4dd9-8b9d-ff1ca372a2a2";
const DALLAS: &str = "c42f0de8-b4f0-4167-abd1-ae79e5e18eea";
const HOUSTON: &str = "172eb8f3-1033-4fb6-b66b-d0df09df3161";
const ROUTE: &str = "Chicago,Indianapolis,Louisville,Nashville";

#[rstest]
#[case::empty("")]
#[case::single("Chicago")]
#[case::blank(" ")]
fn no_alternatives(#[case] route: &str) {
    assert!(build_alternatives(route).is_empty());
}

#[test]
fn valid_route_has_alternatives() {
    assert!(!build_alternatives("Chicago,Nashville").is_empty());
}

#[test]
fn alternatives_do_not_repeat_current_first_hop() {
    let alternatives = build_alternatives(ROUTE);
    assert!(!alternatives.is_empty());
    assert!(alternatives.iter().all(|alt| alt[1] != "Indianapolis"));
}

#[test]
fn alternatives_share_origin_and_destination() {
    for alt in build_alternatives(ROUTE) {
        assert_eq!(
            (alt[0].as_str(), alt.last().unwrap().as_str()),
            ("Chicago", "Nashville")
        );
    }
}

#[rstest]
#[case::null(None)]
#[case::empty(Some(""))]
fn null_or_empty_id_defaults(#[case] id: Option<&str>) {
    assert_eq!(resolve_city(id).unwrap(), "Chicago");
}

#[rstest]
fn short_id_defaults(#[values("a", "ab", "abc", "abcd", "abcde")] id: &str) {
    assert_eq!(resolve_city(Some(id)).unwrap(), "Chicago");
}

#[rstest]
#[case(CHICAGO, "Chicago")]
#[case(DALLAS, "Dallas")]
#[case("b145f396-de9b-42f1-9cc9-f5b52c3a941c", "Atlanta")]
#[case("f4372224-759f-43b3-bc83-ca6106bba1af", "Los Angeles")]
#[case(NASHVILLE, "Nashville")]
#[case(HOUSTON, "Houston")]
#[case("65e4544d-42ae-4751-9580-bdcb90e5fcda", "Denver")]
#[case("745bee4e-710c-4538-8df1-5c146e1092a6", "Philadelphia")]
fn known_catalog_id(#[case] id: &str, #[case] city: &str) {
    assert_eq!(resolve_city(Some(id)).unwrap(), city);
}

#[rstest]
#[case::no_origin(None, Some(NASHVILLE))]
#[case::no_destination(Some(CHICAGO), None)]
#[case::neither(None, None)]
fn initial_route_tolerates_null_fields(
    #[case] origin: Option<&str>,
    #[case] destination: Option<&str>,
) {
    assert!(build_initial_route(origin, destination).is_some());
}

#[rstest]
#[case(CHICAGO, NASHVILLE, "Chicago", "Nashville")]
#[case(DALLAS, HOUSTON, "Dallas", "Houston")]
fn initial_route_starts_and_ends_correctly(
    #[case] origin: &str,
    #[case] destination: &str,
    #[case] first: &str,
    #[case] last: &str,
) {
    let route = build_initial_route(Some(origin), Some(destination)).unwrap();
    assert_eq!(
        (route.split(',').next(), route.split(',').next_back()),
        (Some(first), Some(last))
    );
}

#[test]
fn initial_route_has_at_least_two_hops() {
    let route = build_initial_route(Some(CHICAGO), Some(NASHVILLE)).unwrap();
    assert!(route.split(',').count() >= 2);
}

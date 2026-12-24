//! Compares every exported lost-event fixture constant with the captured JSON.

use super::*;
use serde_json::{
    Map,
    Value,
};

/// The committed constants capture,
/// baked into the test binary.
const FIXTURE_CONSTANTS_JSON: &str = include_str!("../fixtures/guest-lost-events/constants.json");

/// A JSON string value.
fn text(value: &str) -> Value {
    // The owned JSON string outlives the borrowed input.
    return Value::String(value.to_owned());
}

/// A JSON array of strings.
fn texts(values: &[&str]) -> Value {
    // One owned JSON string per captured marker.
    return Value::Array(
        values
            .iter()
            .map(|value| return Value::String((*value).to_owned()))
            .collect(),
    );
}

#[test]
fn fixture_constants_match_captured_values() {
    // The map is built in key order and compared as one JSON object.
    let mut map: Map<String, Value> = Map::new();
    map.insert(String::from("armLog"), text(ARM_LOG));
    map.insert(
        String::from("expectedArmMarkers"),
        texts(EXPECTED_ARM_MARKERS),
    );
    map.insert(String::from("guestVariable"), text(GUEST_VARIABLE));
    map.insert(String::from("judgeLog"), text(JUDGE_LOG));
    map.insert(String::from("judgeTest"), text(JUDGE_TEST));
    map.insert(String::from("openZfsPath"), text(OPEN_ZFS_PATH));
    map.insert(String::from("pool"), text(POOL));
    map.insert(String::from("zedletTest"), text(ZEDLET_TEST));
    let captured: Value =
        serde_json::from_str(FIXTURE_CONSTANTS_JSON).expect("captured constants parse");
    assert_eq!(Value::Object(map), captured);
}

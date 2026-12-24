//! Compares every exported adoption fixture constant with the captured JSON.

use super::*;
use serde_json::{
    Map,
    Number,
    Value,
};

/// The committed constants capture,
/// baked into the test binary.
const FIXTURE_CONSTANTS_JSON: &str =
    include_str!("../fixtures/guest-adoption/fixture-constants.json");

/// A JSON string value.
fn text(value: &str) -> Value {
    return Value::String(value.to_owned());
}

/// A JSON number value.
fn number(value: i64) -> Value {
    return Value::Number(Number::from(value));
}

/// A JSON array of strings.
fn texts(values: &[&str]) -> Value {
    return Value::Array(
        values
            .iter()
            .map(|value| return Value::String((*value).to_owned()))
            .collect(),
    );
}

#[test]
fn fixture_constants_match_captured_values() {
    let mut map: Map<String, Value> = Map::new();
    map.insert(
        String::from("adoptionGuestVariable"),
        text(ADOPTION_GUEST_VARIABLE),
    );
    map.insert(
        String::from("armTimeoutMilliseconds"),
        number(ARM_TIMEOUT_MILLISECONDS),
    );
    map.insert(
        String::from("buildFinishMarginMilliseconds"),
        number(BUILD_FINISH_MARGIN_MILLISECONDS),
    );
    map.insert(
        String::from("crateBuildTimeoutMilliseconds"),
        number(CRATE_BUILD_TIMEOUT_MILLISECONDS),
    );
    map.insert(String::from("crateDirectory"), text(CRATE_DIRECTORY));
    map.insert(String::from("delegationAccount"), text(DELEGATION_ACCOUNT));
    map.insert(
        String::from("delegationCheckout"),
        text(DELEGATION_CHECKOUT),
    );
    map.insert(String::from("delegationImage"), text(DELEGATION_IMAGE));
    map.insert(String::from("delegationPool"), text(DELEGATION_POOL));
    map.insert(
        String::from("expectedDelegationMarkers"),
        texts(EXPECTED_DELEGATION_MARKERS),
    );
    map.insert(
        String::from("expectedFsyncMarkers"),
        texts(EXPECTED_FSYNC_MARKERS),
    );
    map.insert(String::from("expectedMarkers"), texts(EXPECTED_MARKERS));
    map.insert(
        String::from("expectedScanMarkers"),
        texts(EXPECTED_SCAN_MARKERS),
    );
    map.insert(
        String::from("expectedScanMeasurements"),
        texts(EXPECTED_SCAN_MEASUREMENTS),
    );
    map.insert(
        String::from("expectedSnapdirMarkers"),
        texts(EXPECTED_SNAPDIR_MARKERS),
    );
    map.insert(
        String::from("expectedSweepMarkers"),
        texts(EXPECTED_SWEEP_MARKERS),
    );
    map.insert(
        String::from("expectedSweepMeasurements"),
        texts(EXPECTED_SWEEP_MEASUREMENTS),
    );
    map.insert(
        String::from("expectedUnmountMarkers"),
        texts(EXPECTED_UNMOUNT_MARKERS),
    );
    map.insert(
        String::from("finishMarginMilliseconds"),
        number(FINISH_MARGIN_MILLISECONDS),
    );
    map.insert(String::from("fsyncFolder"), text(FSYNC_FOLDER));
    map.insert(String::from("fsyncRoundFolder"), text(FSYNC_ROUND_FOLDER));
    map.insert(String::from("fsyncRounds"), text(FSYNC_ROUNDS));
    map.insert(String::from("openZfsPath"), text(OPEN_ZFS_PATH));
    map.insert(String::from("openZfsSbin"), text(OPEN_ZFS_SBIN));
    map.insert(String::from("probeDataset"), text(PROBE_DATASET));
    map.insert(String::from("scanCheckout"), text(SCAN_CHECKOUT));
    map.insert(String::from("scanGuestVariable"), text(SCAN_GUEST_VARIABLE));
    map.insert(String::from("storeDataset"), text(STORE_DATASET));
    map.insert(String::from("storePath"), text(STORE_PATH));
    map.insert(String::from("storePool"), text(STORE_POOL));
    map.insert(String::from("storePoolImage"), text(STORE_POOL_IMAGE));
    map.insert(String::from("sweepCheckout"), text(SWEEP_CHECKOUT));
    map.insert(
        String::from("sweepGuestVariable"),
        text(SWEEP_GUEST_VARIABLE),
    );
    map.insert(
        String::from("sweepStaleCheckout"),
        text(SWEEP_STALE_CHECKOUT),
    );
    map.insert(
        String::from("unmountGuestVariable"),
        text(UNMOUNT_GUEST_VARIABLE),
    );
    let captured: Value =
        serde_json::from_str(FIXTURE_CONSTANTS_JSON).expect("captured constants parse");
    assert_eq!(Value::Object(map), captured);
}

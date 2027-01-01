//! What:
//!  Compare the captured step 22 constants with the Rust module.
//! Why:
//!  The paths,
//!  markers and bounds are the fixture oracle for every arm.

use super::fixture_support::fixture;
use git_policy_cli_e2e::measure_guest_zfs_step_22_constants::{
    ARM_LOG,
    ARM_TIMEOUT_MILLISECONDS,
    CHECKOUT,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    EXPECTED_MARKERS,
    FINISH_MARGIN_MILLISECONDS,
    FIXTURE_ROOT,
    GUEST_VARIABLE,
    HOLDER_SCAN_LOG,
    HOLDER_SCAN_MEASUREMENT,
    LONG_FINISH_MARGIN_MILLISECONDS,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PATH_WITH_CARGO,
    OPEN_ZFS_SBIN,
    POOL,
    POOL_TIMEOUT_MILLISECONDS,
    SCAN_CHECKOUT,
    SCAN_POOL,
};
use serde_json::Value;

#[test]
pub fn captured_constants_match_the_rust_module() {
    let document: Value = fixture("constants.json");
    assert_eq!(
        document["crateDirectory"],
        Value::String(CRATE_DIRECTORY.to_owned())
    );
    assert_eq!(document["pool"], Value::String(POOL.to_owned()));
    assert_eq!(
        document["fixtureRoot"],
        Value::String(FIXTURE_ROOT.to_owned())
    );
    assert_eq!(document["scanPool"], Value::String(SCAN_POOL.to_owned()));
    assert_eq!(
        document["scanCheckout"],
        Value::String(SCAN_CHECKOUT.to_owned())
    );
    assert_eq!(document["checkout"], Value::String(CHECKOUT.to_owned()));
    assert_eq!(
        document["openZfsSbin"],
        Value::String(OPEN_ZFS_SBIN.to_owned())
    );
    assert_eq!(
        document["openZfsPath"],
        Value::String(OPEN_ZFS_PATH.to_owned())
    );
    assert_eq!(
        document["openZfsPathWithCargo"],
        Value::String(OPEN_ZFS_PATH_WITH_CARGO.to_owned())
    );
    assert_eq!(
        document["guestVariable"],
        Value::String(GUEST_VARIABLE.to_owned())
    );
    assert_eq!(document["armLog"], Value::String(ARM_LOG.to_owned()));
    assert_eq!(
        document["holderScanLog"],
        Value::String(HOLDER_SCAN_LOG.to_owned())
    );
    assert_eq!(
        document["holderScanMeasurement"],
        Value::String(HOLDER_SCAN_MEASUREMENT.to_owned())
    );
    assert_eq!(
        document["expectedMarkers"],
        Value::Array(
            EXPECTED_MARKERS
                .iter()
                .map(|marker| return Value::String((*marker).to_owned()))
                .collect()
        )
    );
    assert_eq!(
        document["crateBuildTimeoutMilliseconds"].as_i64(),
        Some(CRATE_BUILD_TIMEOUT_MILLISECONDS)
    );
    assert_eq!(
        document["armTimeoutMilliseconds"].as_i64(),
        Some(ARM_TIMEOUT_MILLISECONDS)
    );
    assert_eq!(
        document["poolTimeoutMilliseconds"].as_i64(),
        Some(POOL_TIMEOUT_MILLISECONDS)
    );
    assert_eq!(
        document["finishMarginMilliseconds"].as_i64(),
        Some(FINISH_MARGIN_MILLISECONDS)
    );
    assert_eq!(
        document["longFinishMarginMilliseconds"].as_i64(),
        Some(LONG_FINISH_MARGIN_MILLISECONDS)
    );
}

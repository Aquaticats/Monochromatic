//! What:
//!  Controls for the propagation fixture constants and default log path.
//! Why:
//!  The scripts and driver read these values,
//!  and the default path must resolve like the TypeScript `resolve` call.

use super::*;
use std::path::Path;

#[test]
fn default_log_dir_resolves_under_the_wrapper_target_folder() {
    let folder: String = default_log_dir().expect("default log dir resolves");
    assert!(Path::new(folder.as_str()).is_absolute());
    assert!(
        folder.ends_with("package/git-policy/cli/target/propagation-guest-logs"),
        "default log folder is {folder}"
    );
}

#[test]
fn expected_markers_keep_the_captured_order_and_count() {
    let markers: Vec<String> = expected_markers();
    assert_eq!(markers.len(), EXPECTED_MARKERS.len());
    for (index, marker) in EXPECTED_MARKERS.iter().enumerate() {
        assert_eq!(markers[index].as_str(), *marker);
    }
}

#[test]
fn build_and_arm_bounds_are_computed_from_the_shared_adoption_bounds() {
    assert_eq!(
        BUILD_TIMEOUT_MILLISECONDS,
        CRATE_BUILD_TIMEOUT_MILLISECONDS * BUILD_BOUNDS
    );
    assert_eq!(
        BUILD_FINISH_TIMEOUT_MILLISECONDS,
        BUILD_TIMEOUT_MILLISECONDS + BUILD_FINISH_MARGIN_MILLISECONDS
    );
    assert_eq!(
        ARM_FINISH_TIMEOUT_MILLISECONDS,
        ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS
    );
}

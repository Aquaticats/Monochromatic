//! What:
//!  Controls comparing the Rust shutdown-unmount script module with the captured TypeScript exports.
//! Why:
//!  The guest scripts are byte-exact strings,
//!  and the driver's marker checks and environment exports must stay the captured text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(buildScript()).toBe(captured.buildScript);
//! ```

use monochromatic_empty_home as _;

/// Import the script functions and constants under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, armScript, EXPECTED_MARKERS } from './shutdown-unmount-guest-scripts.ts';
/// ```
use git_policy_cli_e2e::check_guest_shutdown_unmount_scripts::{
    ARM_LOG,
    BUILD_LOG,
    CARGO_TARGET_DIR,
    CHECKOUT,
    CRATE_DIR,
    EXPECTED_MARKERS,
    GUEST_VARIABLE,
    OPENZFS_PREFIX,
    POOL,
    POOL_IMAGE_FOLDER,
    SKIP_WORD,
    arm_environment_lines,
    arm_script,
    build_script,
};

/// Import the JSON value type for fixture fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  Read one required string constant from the script fixture.
/// Why:
///  A missing or non-string field must fail the control rather than compare equal to an empty default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = constants[key] as string;
/// ```
fn expected_text<'value>(
    object: &'value Value,
    key: &str,
) -> &'value str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("the script fixture field is text");
}

/// What:
///  Compare every exported script constant and builder with the captured TypeScript corpus.
/// Why:
///  The captured module exports are the oracle for the guest and arm scripts
///  and their shared names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(armScript({ name: 'zh-r1' })).toBe(captured.armScripts['zh-r1']);
/// ```
#[test]
fn script_constants_and_builders_match_the_captured_corpus() {
    let document: Value = serde_json::from_str(include_str!(
        "../fixtures/guest-shutdown-unmount/scripts_cases.json"
    ))
    .expect("the script reference corpus is JSON");
    let cases = document.get("cases").expect("the script fixture has cases");
    let constants = cases
        .get("constants")
        .expect("the script fixture has constants");
    assert_eq!(
        CRATE_DIR,
        expected_text(constants, "CRATE_DIR"),
        "CRATE_DIR"
    );
    assert_eq!(
        CARGO_TARGET_DIR,
        expected_text(constants, "CARGO_TARGET_DIR"),
        "CARGO_TARGET_DIR"
    );
    assert_eq!(
        BUILD_LOG,
        expected_text(constants, "BUILD_LOG"),
        "BUILD_LOG"
    );
    assert_eq!(ARM_LOG, expected_text(constants, "ARM_LOG"), "ARM_LOG");
    assert_eq!(
        SKIP_WORD,
        expected_text(constants, "SKIP_WORD"),
        "SKIP_WORD"
    );
    assert_eq!(
        GUEST_VARIABLE,
        expected_text(constants, "GUEST_VARIABLE"),
        "GUEST_VARIABLE"
    );
    assert_eq!(POOL, expected_text(constants, "POOL"), "POOL");
    assert_eq!(
        OPENZFS_PREFIX,
        expected_text(constants, "OPENZFS_PREFIX"),
        "OPENZFS_PREFIX"
    );
    assert_eq!(CHECKOUT, expected_text(constants, "CHECKOUT"), "CHECKOUT");
    assert_eq!(
        POOL_IMAGE_FOLDER,
        expected_text(constants, "POOL_IMAGE_FOLDER"),
        "POOL_IMAGE_FOLDER"
    );
    let captured_markers = constants
        .get("EXPECTED_MARKERS")
        .and_then(Value::as_array)
        .expect("the markers are an array");
    assert_eq!(
        EXPECTED_MARKERS.len(),
        captured_markers.len(),
        "marker count"
    );
    for (index, captured_marker) in captured_markers.iter().enumerate() {
        assert_eq!(
            EXPECTED_MARKERS[index],
            captured_marker.as_str().expect("a marker is text"),
            "marker {index}"
        );
    }
    let environment_lines = cases
        .get("environmentLines")
        .and_then(Value::as_object)
        .expect("the fixture has environment lines");
    for (name, captured_lines) in environment_lines {
        let mut expected_lines: Vec<String> = Vec::new();
        for line in captured_lines
            .as_array()
            .expect("the environment lines are an array")
        {
            expected_lines.push(
                line.as_str()
                    .expect("an environment line is text")
                    .to_owned(),
            );
        }
        assert_eq!(
            arm_environment_lines(name.as_str()),
            expected_lines,
            "environment lines for {name}"
        );
    }
    let captured_build: &str = cases
        .get("buildScript")
        .and_then(Value::as_str)
        .expect("the build script is text");
    assert_eq!(build_script(), captured_build, "build script");
    let arm_scripts = cases
        .get("armScripts")
        .and_then(Value::as_object)
        .expect("the fixture has arm scripts");
    for (name, captured_arm) in arm_scripts {
        assert_eq!(
            arm_script(name.as_str()),
            captured_arm.as_str().expect("an arm script is text"),
            "arm script for {name}"
        );
    }
}

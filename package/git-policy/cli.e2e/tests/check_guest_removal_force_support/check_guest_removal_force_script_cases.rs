//! What:
//!  Replays the captured removal-force script constants,
//!  build scripts and arm scripts byte for byte.
//! Why:
//!  The guest runs these shell texts,
//!  and the TypeScript output is the durable oracle for every line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(armScript({ name, filterset, markers })).toBe(expected);
//! ```

/// Import the script constants and builders under test.
/// What:
///     `ARM_LOG`,
/// `CRATE_DIR`,
/// `SKIP_WORD`,
/// `THE_POOLS`,
/// `arm_script` and `build_script` are the ported shell-text module.
/// Why:
///     The captured cases compare every constant and generated script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG, CRATE_DIR, SKIP_WORD, THE_POOLS, armScript, buildScript } from './removal-force-guest-arm-scripts.ts';
/// ```
use git_policy_cli_e2e::check_guest_removal_force_arm_scripts::{
    ARM_LOG,
    ArmPool,
    CRATE_DIR,
    SKIP_WORD,
    THE_POOLS,
    arm_script,
    build_script,
};

/// Import fixture readers and JSON helpers.
/// What:
///     `field`,
/// `fixture` and `string_list` read the captured script document.
/// Why:
///     The test compares each constant and script text directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/guest-removal-force/scripts_cases.json', 'utf8'));
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_fixture_support::{
    field,
    fixture,
    string_list,
};

/// Import the JSON value type.
/// What:
///     `Value` holds one captured script record.
/// Why:
///     Each script case is a JSON object with input and expected text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// The captured scripts fixture embedded at compile time.
const SCRIPTS_FIXTURE: &str = include_str!("../../fixtures/guest-removal-force/scripts_cases.json");

/// Replay every captured script constant and script body.
pub fn run_script_cases() {
    let document: Value = fixture(SCRIPTS_FIXTURE);
    let constants: &Value = &document["constants"];
    assert_eq!(field(constants, "CRATE_DIR"), CRATE_DIR, "CRATE_DIR");
    assert_eq!(field(constants, "ARM_LOG"), ARM_LOG, "ARM_LOG");
    assert_eq!(field(constants, "SKIP_WORD"), SKIP_WORD, "SKIP_WORD");
    let pools: &Vec<Value> = constants["THE_POOLS"].as_array().expect("pools are a list");
    assert_eq!(pools.len(), THE_POOLS.len(), "pool count");
    for (index, expected_pool) in pools.iter().enumerate() {
        let actual_pool: &ArmPool = &THE_POOLS[index];
        assert_eq!(
            field(expected_pool, "pool"),
            actual_pool.pool,
            "pool {index} name"
        );
        assert_eq!(
            field(expected_pool, "root"),
            actual_pool.root,
            "pool {index} root"
        );
    }
    assert_eq!(
        Value::String(build_script(false)),
        document["buildScripts"]["fresh-false"],
        "build script fresh false"
    );
    assert_eq!(
        Value::String(build_script(true)),
        document["buildScripts"]["fresh-true"],
        "build script fresh true"
    );
    for test_case in document["armScriptCases"]
        .as_array()
        .expect("arm script cases are a list")
    {
        let case_name: &str = field(test_case, "name");
        let input: &Value = &test_case["input"];
        let name: &str = field(input, "name");
        let filterset: &str = field(input, "filterset");
        let markers: Vec<String> = string_list(&input["markers"]);
        let actual: Value = Value::String(arm_script(name, filterset, markers.as_slice()));
        assert_eq!(actual, test_case["expected"], "{case_name} arm script");
    }
}

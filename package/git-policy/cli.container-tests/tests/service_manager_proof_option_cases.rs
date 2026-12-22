//! What:
//!  Replays the captured install option cases and checks the reload proof's
//!  documented defaults,
//!  repeated options and clap raw collection.
//! Why:
//!  The option readers refuse invalid command lines with exact sentences and
//!  keep the last value of a repeated option;
//!  both proofs depend on them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(() => options({ argv })).toThrow('Usage: ...');
//! ```

#[path = "service_manager_proof_records_support/mod.rs"]
mod support;

use git_policy_cli_container_tests::service_manager_proof_cli::raw_command_arguments;
use git_policy_cli_container_tests::service_manager_proof_options::{
    INSTALL_PROOF_USAGE,
    install_proof_options,
};
use git_policy_cli_container_tests::service_manager_proof_options::{
    RELOAD_PROOF_USAGE,
    reload_proof_options,
};
use serde_json::Value;
use support::{
    load_fixture,
    string_list,
};

/// Read one required string field from a JSON object.
fn text<'value>(value: &'value Value, key: &str) -> &'value str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read one required boolean field from a JSON object.
fn flag(value: &Value, key: &str) -> bool {
    return value[key]
        .as_bool()
        .unwrap_or_else(|| panic!("field {key} is a boolean"));
}

/// Assert one option outcome equals the captured success or refusal record.
fn assert_option_outcome(
    result: Result<Value, (String, String)>,
    expected: &Value,
    label: &str,
) {
    let expected_ok: bool = flag(expected, "ok");
    match result {
        Ok(value) => {
            assert!(expected_ok, "{label} expected success");
            assert_eq!(value, expected["value"], "{label}");
        }
        Err((name, message)) => {
            assert!(!expected_ok, "{label} expected refusal");
            assert_eq!(name, text(&expected["error"], "name"), "{label} name");
            assert_eq!(
                message,
                text(&expected["error"], "message").replacen(
                    "Usage: node bin/service-manager-install-proof.ts",
                    "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager.install --",
                    1,
                ),
                "{label} message"
            );
        }
    }
}

#[test]
fn replays_install_options_including_rejections() {
    let fixture: Value = load_fixture("pure-cases.json");
    for entry in fixture["installOptionsCases"]
        .as_array()
        .expect("install option cases")
    {
        let argv: Vec<String> = string_list(&entry["input"]["argv"]);
        let result: Result<Value, (String, String)> =
            match install_proof_options(argv.as_slice()) {
                Ok(options) => {
                    let mut value = serde_json::Map::new();
                    value.insert(String::from("image"), Value::String(options.image));
                    value.insert(
                        String::from("olderWrapper"),
                        Value::String(options.older_wrapper),
                    );
                    if let Some(candidate) = options.candidate_wrapper {
                        value.insert(
                            String::from("candidateWrapper"),
                            Value::String(candidate),
                        );
                    }
                    Ok(Value::Object(value))
                }
                Err(error) => Err((error.name().to_owned(), error.message().to_owned())),
            };
        assert_option_outcome(result, &entry["expected"], text(entry, "name"));
    }
    assert_eq!(INSTALL_PROOF_USAGE, "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager.install -- --image <tag> --older-wrapper <path> [--candidate-wrapper <path>]");
}

#[test]
fn reload_proof_options_keep_defaults_last_values_and_usage() {
    assert_eq!(
        reload_proof_options(&[])
            .expect_err("missing options")
            .message(),
        RELOAD_PROOF_USAGE
    );
    let with_defaults: Vec<String> = vec![
        String::from("--image"),
        String::from("img"),
        String::from("--main-wrapper"),
        String::from("/opt/main"),
    ];
    let options = reload_proof_options(with_defaults.as_slice()).expect("defaults");
    assert_eq!(options.image, "img");
    assert_eq!(options.installed_wrapper, "/opt/main");
    assert_eq!(options.units, 4000.0);
    assert_eq!(options.probe_deadline, "250ms");
    let repeated: Vec<String> = vec![
        String::from("--image"),
        String::from("first"),
        String::from("--image"),
        String::from("second"),
        String::from("--main-wrapper"),
        String::from("/opt/main"),
        String::from("--units"),
        String::from("0x10"),
        String::from("--probe-deadline"),
        String::from("125ms"),
    ];
    let parsed = reload_proof_options(repeated.as_slice()).expect("repeated");
    assert_eq!(parsed.image, "second");
    assert_eq!(parsed.units, 16.0);
    assert_eq!(parsed.probe_deadline, "125ms");
    let raw: Vec<String> = vec![
        String::from("--unknown"),
        String::from("value"),
        String::from("--image"),
        String::from("img"),
    ];
    assert_eq!(
        raw_command_arguments("proof", raw.as_slice()).expect("clap raw"),
        raw
    );
}

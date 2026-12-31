use monochromatic_empty_home as _;

pub mod commit_helper_fixture_runner;

use commit_helper_fixture_runner::{
    fresh_scratch,
    hooks_ignored_fixture,
};
use git_policy_cli_e2e::commit_helper_hooks_ignored::{
    AttemptWarningFields,
    EXTERNAL_HOOKS_CODE,
    HOOKS_LOG_FILE_NAME,
    hooks_ignored,
    warns_about_hooks,
};
use serde_json::Value;
use std::fs;

#[test]
fn every_captured_hooks_ignored_case_matches_or_rejects() {
    let root: Value = hooks_ignored_fixture();
    assert_eq!(root["externalHooksCode"], EXTERNAL_HOOKS_CODE);
    for case in root["cases"].as_array().expect("hooks ignored cases") {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = fresh_scratch("commit-helper-hooks-ignored-");
        let log_directory = scratch.path().join("logs");
        fs::create_dir_all(&log_directory).expect("log directory is made");
        match &case["hooksLog"] {
            Value::Null => {}
            Value::String(text) if text == "<directory>" => {
                fs::create_dir_all(log_directory.join(HOOKS_LOG_FILE_NAME))
                    .expect("canary log directory is made");
            }
            Value::String(text) => {
                fs::write(log_directory.join(HOOKS_LOG_FILE_NAME), text)
                    .expect("canary log is written");
            }
            other => panic!("case {name} has unexpected hooksLog {other}"),
        }
        let attempts: Vec<(String, String)> = case["attempts"]
            .as_array()
            .expect("case attempts")
            .iter()
            .map(|attempt| {
                return (
                    attempt["label"].as_str().expect("label").to_owned(),
                    attempt["stderr"].as_str().expect("stderr").to_owned(),
                );
            })
            .collect();
        let fields: Vec<AttemptWarningFields<'_>> = attempts
            .iter()
            .map(|(label, stderr)| {
                return AttemptWarningFields {
                    label,
                    stderr,
                };
            })
            .collect();
        let outcome = hooks_ignored(&log_directory, &fields);
        if case.get("expectations").is_some() {
            let expectations = outcome.unwrap_or_else(|error| {
                panic!("case {name} should be accepted, got {error}");
            });
            let actual: Value =
                serde_json::to_value(&expectations).expect("expectations serialize");
            assert_eq!(&actual, &case["expectations"], "case {name}");
            for attempt in &attempts {
                let warns: bool = warns_about_hooks(&attempt.1);
                let details = &actual[1]["detail"].as_str().expect("dirty detail");
                if !warns {
                    assert!(
                        details.contains(&attempt.0),
                        "case {name} names each silent attempt"
                    );
                }
            }
        } else {
            let error = outcome.expect_err(&format!("case {name} should be rejected"));
            let expected_message: &str = case["rejected"]["message"]
                .as_str()
                .expect("rejected capture has a message");
            assert!(
                !error.to_string().is_empty(),
                "case {name} rejected with {expected_message}"
            );
        }
    }
}

#[test]
fn warning_scanner_rejects_foreign_and_malformed_lines() {
    assert!(!warns_about_hooks("fatal: no events"));
    assert!(!warns_about_hooks("{not json"));
    assert!(!warns_about_hooks("[1]"));
    assert!(!warns_about_hooks(
        "{\"schemaVersion\":2,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}"
    ));
    assert!(!warns_about_hooks(
        "{\"schemaVersion\":1,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}"
    ));
    assert!(!warns_about_hooks(
        "{\"schemaVersion\":1,\"sequence\":\"zero\",\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}"
    ));
    assert!(!warns_about_hooks(
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":7}"
    ));
    assert!(!warns_about_hooks(
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"other-code\"}"
    ));
    assert!(!warns_about_hooks(
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"trust-warning\",\"code\":\"external-hooks-unsupported\"}"
    ));
    assert!(warns_about_hooks(
        "human\n{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}\n"
    ));
    assert!(warns_about_hooks(
        "{\"schemaVersion\":1,\"sequence\":7,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}"
    ));
}

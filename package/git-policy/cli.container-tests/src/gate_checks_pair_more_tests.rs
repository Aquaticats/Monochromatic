//! Additional sidecar controls for captured gate checks pair branches.

use serde_json::Value;

use super::test_support::{
    ClippyAction,
    TestAction,
    expected_message,
    fixture_case,
    green_clippy,
    make_layers,
    run_with,
};
use crate::gate_checks_pair::{
    CommandOutcome,
    GateChecksOptions,
};

#[tokio::test]
async fn gives_each_check_the_deadline_it_waits_under() {
    let given_case: Value = fixture_case("accepted-given-deadline-reaches-both-checks");
    let layers = make_layers(TestAction::Pass, ClippyAction::Outcome(green_clippy()));
    let options = GateChecksOptions {
        deadline_milliseconds: 123_456,
        ..GateChecksOptions::default()
    };
    let _ = run_with(&layers, options).await;
    let expected_given: Vec<u64> = given_case["bounds"]
        .as_array()
        .expect("bounds are a list")
        .iter()
        .map(|value| return value.as_u64().expect("bound is a number"))
        .collect();
    assert_eq!(*layers.bounds.lock().expect("bounds lock"), expected_given);
    let default_case: Value = fixture_case("accepted-default-deadline-reaches-both-checks");
    let default_layers = make_layers(TestAction::Pass, ClippyAction::Outcome(green_clippy()));
    let _ = run_with(&default_layers, GateChecksOptions::default()).await;
    let expected_default: Vec<u64> = default_case["bounds"]
        .as_array()
        .expect("bounds are a list")
        .iter()
        .map(|value| return value.as_u64().expect("bound is a number"))
        .collect();
    assert_eq!(
        *default_layers.bounds.lock().expect("bounds lock"),
        expected_default
    );
}

#[tokio::test]
async fn additional_captured_pair_branches_match() {
    let plain_case: Value = fixture_case("rejected-plain-text-failure");
    let plain_layers = make_layers(
        TestAction::Fail {
            message: String::from("plain suite failure"),
            plain_text: true,
            notify: None,
        },
        ClippyAction::Outcome(green_clippy()),
    );
    let options = GateChecksOptions {
        deadline_milliseconds: 10_000,
        ..GateChecksOptions::default()
    };
    let (plain_result, _) = run_with(&plain_layers, options).await;
    assert_eq!(plain_result, Err(expected_message(&plain_case)));
    let null_case: Value = fixture_case("rejected-clippy-null-status-quotes-stdout");
    let null_layers = make_layers(
        TestAction::Pass,
        ClippyAction::Outcome(CommandOutcome {
            status: None,
            stdout: String::from(" stdout line \n"),
            stderr: String::new(),
        }),
    );
    let (null_result, _) = run_with(&null_layers, options).await;
    assert_eq!(null_result, Err(expected_message(&null_case)));
    let trim_case: Value = fixture_case("rejected-clippy-status-quotes-trimmed-stderr");
    let trim_layers = make_layers(
        TestAction::Pass,
        ClippyAction::Outcome(CommandOutcome {
            status: Some(2),
            stdout: String::from(" out "),
            stderr: String::from("  err line \n"),
        }),
    );
    let (trim_result, _) = run_with(&trim_layers, options).await;
    assert_eq!(trim_result, Err(expected_message(&trim_case)));
    let grace_case: Value = fixture_case("rejected-clippy-never-settles-hits-grace");
    let grace_layers = make_layers(TestAction::Pass, ClippyAction::WaitForever);
    let grace_options = GateChecksOptions {
        deadline_milliseconds: 40,
        stop_grace_milliseconds: 25,
    };
    let (grace_result, _) = run_with(&grace_layers, grace_options).await;
    assert_eq!(grace_result, Err(expected_message(&grace_case)));
}

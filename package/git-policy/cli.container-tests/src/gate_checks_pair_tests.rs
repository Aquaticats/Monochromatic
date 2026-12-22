//! Sidecar controls for the captured gate checks pair cases.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use serde_json::Value;
use tokio::sync::Notify;

use super::test_support::{
    ClippyAction,
    TestAction,
    expected_message,
    expected_printed,
    fixture_case,
    green_clippy,
    make_layers,
    run_with,
    warned_clippy,
};
use crate::gate_checks_fixture_support::read_fixture_json;
use crate::gate_checks_pair::{
    GATE_CHECK_DEADLINE_MILLISECONDS,
    GATE_STOP_GRACE_MILLISECONDS,
    GateChecksOptions,
};

#[test]
fn pair_constants_match_the_fixture() {
    let fixture: Value = read_fixture_json("pair.json");
    assert_eq!(
        fixture["constants"]["gateCheckDeadlineMilliseconds"].as_u64(),
        Some(GATE_CHECK_DEADLINE_MILLISECONDS)
    );
    assert_eq!(
        fixture["constants"]["gateStopGraceMilliseconds"].as_u64(),
        Some(GATE_STOP_GRACE_MILLISECONDS)
    );
    assert_eq!(
        fixture["constants"]["clippyPassedLine"].as_str(),
        Some("Clippy passed beside the test run.")
    );
}

#[tokio::test]
async fn asks_clippy_to_start_before_the_test_run_can_finish() {
    let case: Value = fixture_case("accepted-clippy-starts-before-the-suite-finishes");
    let layers = make_layers(TestAction::YieldPass, ClippyAction::Outcome(green_clippy()));
    let options = GateChecksOptions {
        deadline_milliseconds: 10_000,
        ..GateChecksOptions::default()
    };
    let (result, printed) = run_with(&layers, options).await;
    assert_eq!(result, Ok(()));
    assert_eq!(printed, expected_printed(&case), "printed lines");
    assert_eq!(
        *layers.reached.lock().expect("reached lock"),
        crate::gate_checks_fixture_support::string_list(&case["reached"]),
        "start order"
    );
}

#[tokio::test]
async fn waits_for_clippy_to_finish_after_the_suite_has_failed() {
    let case: Value = fixture_case("rejected-waits-for-clippy-after-suite-failure");
    let notify = Arc::new(Notify::new());
    let finished = Arc::new(AtomicBool::new(false));
    let layers = make_layers(
        TestAction::Fail {
            message: String::from("the suite named one failing test"),
            plain_text: false,
            notify: Some(notify.clone()),
        },
        ClippyAction::WaitThenPass {
            notify,
            finished: finished.clone(),
        },
    );
    let options = GateChecksOptions {
        deadline_milliseconds: 10_000,
        ..GateChecksOptions::default()
    };
    let (result, _printed) = run_with(&layers, options).await;
    assert_eq!(result, Err(expected_message(&case)));
    assert_eq!(
        finished.load(Ordering::SeqCst),
        case["clippyFinished"].as_bool().expect("clippyFinished")
    );
}

#[tokio::test]
async fn fails_the_gate_on_clippy_alone_and_quotes_its_output() {
    let case: Value = fixture_case("rejected-clippy-warning");
    let layers = make_layers(TestAction::Pass, ClippyAction::Outcome(warned_clippy()));
    let options = GateChecksOptions {
        deadline_milliseconds: 10_000,
        ..GateChecksOptions::default()
    };
    let (result, _printed) = run_with(&layers, options).await;
    assert_eq!(result, Err(expected_message(&case)));
}

#[tokio::test]
async fn names_both_failures_when_suite_and_clippy_fail() {
    let case: Value = fixture_case("rejected-both-checks");
    let layers = make_layers(
        TestAction::Fail {
            message: String::from("the suite failed"),
            plain_text: false,
            notify: None,
        },
        ClippyAction::Outcome(warned_clippy()),
    );
    let options = GateChecksOptions {
        deadline_milliseconds: 10_000,
        ..GateChecksOptions::default()
    };
    let (result, _printed) = run_with(&layers, options).await;
    assert_eq!(result, Err(expected_message(&case)));
}

#[tokio::test]
async fn answers_when_both_checks_passed() {
    let case: Value = fixture_case("accepted-both-pass-default-bound");
    let layers = make_layers(TestAction::Pass, ClippyAction::Outcome(green_clippy()));
    let (result, printed) = run_with(&layers, GateChecksOptions::default()).await;
    assert_eq!(result, Ok(()));
    assert_eq!(printed, expected_printed(&case));
}

#[tokio::test]
async fn reports_suite_failure_when_clippy_never_settles() {
    let case: Value = fixture_case("rejected-suite-failure-and-clippy-never-settles");
    let layers = make_layers(
        TestAction::Fail {
            message: String::from("the suite named one failing test"),
            plain_text: false,
            notify: None,
        },
        ClippyAction::WaitForever,
    );
    let options = GateChecksOptions {
        deadline_milliseconds: 40,
        stop_grace_milliseconds: 25,
    };
    let (result, _printed) = run_with(&layers, options).await;
    assert_eq!(result, Err(expected_message(&case)));
}

#[tokio::test]
async fn quotes_a_check_that_stopped_itself_as_its_own_error() {
    let case: Value = fixture_case("rejected-clippy-threw");
    let layers = make_layers(
        TestAction::Pass,
        ClippyAction::Fail {
            message: String::from("Clippy could not start"),
        },
    );
    let options = GateChecksOptions {
        deadline_milliseconds: 10_000,
        ..GateChecksOptions::default()
    };
    let (result, _printed) = run_with(&layers, options).await;
    assert_eq!(result, Err(expected_message(&case)));
}

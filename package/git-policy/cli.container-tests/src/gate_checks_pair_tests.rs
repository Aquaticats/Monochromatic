//! Sidecar controls for the captured gate checks pair cases.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
/// Import `Duration` for the bounded wait around the pair.
use std::time::Duration;
/// Import `Instant` to measure how long the pair waited past its bound.
use std::time::Instant;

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
    let started = Instant::now();
    let (result, _printed) =
        tokio::time::timeout(Duration::from_secs(5), run_with(&layers, options))
            .await
            .expect("the gate answers within five seconds of its bound and grace");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the gate answers promptly after its bound and grace"
    );
    assert_eq!(
        *layers.bounds.lock().expect("bounds lock"),
        vec![40, 40],
        "both checks were started under the gate's bound"
    );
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

/// A check that answers itself after its deadline and inside the stop grace.
///
/// What:
///  runs the pair with Clippy sleeping past the deadline before throwing.
/// Why:
///  the gate must report Clippy's own failure rather than the bound's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(caught).toBeInstanceOf(NativeVerificationError);
/// expect(caught.message).toContain('Clippy stopped itself past its bound');
/// expect(caught.message).not.toContain('had still not answered');
/// ```
#[tokio::test]
async fn quotes_a_check_that_stopped_itself_past_its_bound_as_its_own_error() {
    let case: Value = fixture_case("rejected-clippy-stopped-itself-past-its-bound");
    let layers = make_layers(
        TestAction::Pass,
        ClippyAction::DelayedFail {
            message: String::from("Clippy stopped itself past its bound"),
            delay_milliseconds: 40 + 25 / 2,
        },
    );
    let options = GateChecksOptions {
        deadline_milliseconds: 40,
        stop_grace_milliseconds: 25,
    };
    let (result, _printed) = run_with(&layers, options).await;
    let message: String = result.expect_err("Clippy stopped itself, so the gate refuses");
    assert_eq!(
        message,
        expected_message(&case),
        "the check's own failure is quoted"
    );
    assert!(
        !message.contains("had still not answered"),
        "the gate does not report the bound's refusal for a check that answered"
    );
}

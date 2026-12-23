//! Controls for `wfwc doctor` around an older wfwc:
//! one cause first with its action and every dependent check not checked.

/// What:
///     `crate::environment::ReadAnswer` is the scripted service reply kind.
/// Why:
///     The older-wfwc doctor controls keep a healthy service answer beside the cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer } from './environment.ts';
/// ```
use crate::environment::ReadAnswer;
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run `wfwc doctor` and read its printed report on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};
/// What:
///     `crate::takeover_plan::TakeoverPlan` is the report the fake returns for an older wfwc.
/// Why:
///     The plan fields say whether the older version is untouched,
///     half done or being put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::TakeoverPlan;

/// Builds a healthy fake whose inspected state shows an older version.
fn older_env() -> FakeEnvironment {
    let mut env = FakeEnvironment::new();
    env.width = 120;
    env.service_state_answer = ReadAnswer::Value(FakeEnvironment::state(true, 1_000_000));
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: true,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: false,

        marker_taking_over: false,
    });
    return env;
}

/// Builds the trip plan flags for one older-version cause.
fn older_plan(
    unfinished: bool,
    rolling_back: bool,
) -> TakeoverPlan {
    return TakeoverPlan {
        trusted: true,
        older: true,
        unfinished,
        rolling_back,
        ..TakeoverPlan::default()
    };
}

/// Checks that the output has exactly one trouble first and every dependent check not checked.
fn assert_one_cause(
    output: &str,
    reason: &str,
    detail: &str,
) {
    let troubles: Vec<&str> = output
        .lines()
        .filter(|line| return line.starts_with("  trouble"))
        .collect();
    assert_eq!(troubles.len(), 1, "output: {output}");
    assert!(
        troubles[0].starts_with("  trouble       Older wfwc:"),
        "the cause is first: {output}"
    );
    assert!(output.lines().next().unwrap_or("").contains("Older wfwc:"));
    assert!(output.contains(reason), "output: {output}");
    let folded: String = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(folded.contains(detail), "output: {output}");
    assert!(
        output.contains("Type: C:\\wfwc-new\\wfwc.exe"),
        "output: {output}"
    );
    assert!(
        output.contains("1 thing needs your attention."),
        "output: {output}"
    );
    assert!(
        !output.contains("the programs of this build are not in"),
        "output: {output}"
    );
    for name in [
        "Background service",
        "Programs folder",
        "What Windows stops",
        "The word wfwc",
        "Windows rules",
        "Folders you decided on",
        "Allowed programs still blocked",
        "Installed apps",
    ] {
        let padding: String = " ".repeat(12usize.saturating_sub("not checked".len()));
        let waits: String = wfwc_rule_core::screen::takeover_waiting_doctor_reason();
        let start: String = format!("  not checked{padding}  {name}: {waits}");
        assert!(
            output.lines().any(|line| return line == start),
            "expected not checked {name} with cause in: {output}"
        );
    }
}

/// A half-done take-over is one cause named first with its action.
#[test]
fn doctor_half_done_is_one_cause_with_dependents_not_checked() {
    let mut env = older_env();
    env.takeover_plan = Ok(older_plan(true, false));
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert_one_cause(
        &output,
        wfwc_rule_core::screen::takeover_half_done_doctor_reason().as_str(),
        wfwc_rule_core::screen::takeover_half_done_doctor_detail(r"C:\wfwc-new\wfwc.exe").as_str(),
    );
}

/// An untouched older version is one cause named first with its action.
#[test]
fn doctor_untouched_older_is_one_cause_with_dependents_not_checked() {
    let mut env = older_env();
    env.takeover_plan = Ok(older_plan(false, false));
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert_one_cause(
        &output,
        wfwc_rule_core::screen::takeover_untouched_doctor_reason().as_str(),
        wfwc_rule_core::screen::takeover_untouched_doctor_detail(r"C:\wfwc-new\wfwc.exe").as_str(),
    );
}

/// A cut-off put-back is one cause named first with its action.
#[test]
fn doctor_put_back_is_one_cause_with_dependents_not_checked() {
    let mut env = older_env();
    env.takeover_plan = Ok(older_plan(false, true));
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert_one_cause(
        &output,
        wfwc_rule_core::screen::takeover_put_back_doctor_reason().as_str(),
        wfwc_rule_core::screen::takeover_put_back_doctor_detail(r"C:\wfwc-new\wfwc.exe").as_str(),
    );
}

/// An unreadable plan with the take-over marker says half done and waits for it.
#[test]
fn doctor_unreadable_plan_with_take_over_marker_says_half_done() {
    let mut env = older_env();
    if let Ok(state) = &mut env.setup_state {
        state.marker_taking_over = true;
    }
    env.takeover_plan = Err("cannot read the owner and ACL of C:\\ProgramData\\wfwc".to_string());
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert_one_cause(
        &output,
        wfwc_rule_core::screen::takeover_half_done_doctor_reason().as_str(),
        wfwc_rule_core::screen::takeover_half_done_doctor_detail(r"C:\wfwc-new\wfwc.exe").as_str(),
    );
}

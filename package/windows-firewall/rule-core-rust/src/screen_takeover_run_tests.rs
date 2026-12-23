//! Controls for the screens and progress lines of running the take-over.

/// What:
///     `super::fixture_support` holds the shared builders and fixture parsers:
///     `assert_screen_matches_section` and `rendered_block` compare a screen with testdata.
/// Why:
///     Each control here builds take-over screens and compares their whole text
///     with a further-screens fixture section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertScreenMatchesSection, renderedBlock } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module itself:
///     its `Screen` value and every `takeover_*`,
///     `setup_step_progress_screen` and run-value name this file imports.
/// Why:
///     The controls call the take-over screen builders and compare the `Screen` they return
///     through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;
/// What:
///     `crate::takeover_progress::TakeoverProgressLine` is one parsed progress line
///     and `TakeoverProgressState` the state that reads those lines in order.
/// Why:
///     The controls build progress lines and drive the state to check
///     which progress and still-working screen each line produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine, TakeoverProgressState } from '../takeover_progress.ts';
/// ```
const PROGRAM: &str = r"C:\wfwc-new\wfwc.exe";

use crate::takeover_progress::{
    TakeoverProgressLine,
    TakeoverProgressState,
};

/// An older installed `wfwc` plan with known counts for the end and failure screens.
fn plan_before() -> OlderTakeover {
    return OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
}

/// One progress line the service would have written,
/// built directly for the screen controls.
fn line(
    what: &str,
    count: usize,
    of: usize,
) -> TakeoverProgressLine {
    return TakeoverProgressLine {
        // `.to_string()` copies the borrowed word into the owned `String` the line stores.
        what: what.to_string(),
        count,
        of,
    };
}

/// The start screen and every phase's numbered progress screen match the fixture file.
#[test]
fn starting_line_and_each_phase_count_match_the_file() {
    // `&takeover_starting_screen()` borrows the returned screen read-only for the comparison.
    assert_screen_matches_section(
        &takeover_starting_screen(),
        "Taking the older version's place, starting",
    );
    // What: `Vec::from([...])` makes an owned list from a fixed array;
    //       `(&str, usize, &str)` is a tuple of the phase word, step number and section name.
    // Why: Every phase is checked against its own fixture section in one loop.
    let phases: Vec<(&str, usize, &str)> = Vec::from([
        ("prepared", 1, "Taking the older version's place, prepared"),
        ("staged", 2, "Taking the older version's place, staged"),
        ("stopped", 3, "Taking the older version's place, stopped"),
        (
            "rules_applied",
            4,
            "Taking the older version's place, rules applied",
        ),
        (
            "binaries_swapped",
            5,
            "Taking the older version's place, binaries swapped",
        ),
        (
            "service_configured",
            6,
            "Taking the older version's place, service configured",
        ),
        (
            "files_kept",
            7,
            "Taking the older version's place, files kept",
        ),
        ("done", 8, "Taking the older version's place, done phase"),
    ]);
    // Destructuring the tuple gives the three fields of each phase entry.
    for (what, step, section) in phases {
        let event: TakeoverProgressLine = line(what, step, 8);
        // What: `.expect("a phase screen")` unwraps an `Option<Screen>`;
        //       on `Some` it returns the screen, on `None` the test stops with this message.
        // Why: The builder returns no screen for a non-progress word, so the test asserts one exists.
        let screen: Screen = takeover_progress_screen(&event, false).expect("a phase screen");
        assert_screen_matches_section(&screen, section);
    }
}

/// Moving,
/// adding and taking away rules each produce their own progress screen.
#[test]
fn rule_progress_lines_match_the_file() {
    let start: Screen =
        takeover_progress_screen(&line("adding", 0, 1906), false).expect("a rule screen");
    assert_screen_matches_section(&start, "Taking the older version's place, moving rules");
    let moving: Screen =
        takeover_progress_screen(&line("added", 1200, 1906), false).expect("a rule screen");
    assert_screen_matches_section(&moving, "Taking the older version's place, moved rules");
    let away: Screen =
        takeover_progress_screen(&line("removed", 1856, 1856), false).expect("a rule screen");
    assert_screen_matches_section(
        &away,
        "Taking the older version's place, taking away old rules",
    );
}

/// Waiting for a service that Windows reports as starting shows a counting line,
/// forward and back.
#[test]
fn service_start_waiting_lines_match_the_file() {
    let forward: Screen = takeover_progress_screen(&line("service_start_pending", 25, 120), false)
        .expect("a forward wait screen");
    assert_screen_matches_section(
        &forward,
        "Taking the older version's place, waiting for the new service",
    );
    let back: Screen = takeover_progress_screen(&line("service_start_pending", 25, 120), true)
        .expect("a put-back wait screen");
    assert_screen_matches_section(
        &back,
        "Taking the older version's place, waiting for the older service",
    );
}

/// While rolling back,
/// every progress line uses the "putting back" wording.
#[test]
fn rollback_progress_lines_use_the_way_back_words() {
    let back: Screen =
        takeover_progress_screen(&line("rolling_back", 1, 1), true).expect("a rollback screen");
    assert_screen_matches_section(
        &back,
        "Taking the older version's place, putting the older version back",
    );
    let old_rules: Screen =
        takeover_progress_screen(&line("added", 120, 153), true).expect("a rollback rule screen");
    assert_screen_matches_section(
        &old_rules,
        "Taking the older version's place, putting old rules back",
    );
    let new_rules: Screen = takeover_progress_screen(&line("removed", 100, 1906), true)
        .expect("a rollback rule screen");
    assert_screen_matches_section(
        &new_rules,
        "Taking the older version's place, taking back new rules",
    );
    let done: Screen =
        takeover_progress_screen(&line("rolled_back", 1, 1), true).expect("a rollback screen");
    assert_screen_matches_section(
        &done,
        "Taking the older version's place, older version is back",
    );
}

/// A still-working screen names the last progress line,
/// or says starting when there is none.
#[test]
fn still_working_lines_name_the_last_thing_or_starting() {
    let moving: TakeoverProgressLine = line("added", 1200, 1906);
    let still: Screen = takeover_still_working_screen(Some(&moving), false);
    assert_screen_matches_section(
        &still,
        "Taking the older version's place, still moving rules",
    );
    let starting: Screen = takeover_still_working_screen(None, false);
    assert_screen_matches_section(
        &starting,
        "Taking the older version's place, still starting",
    );
    let put_back_starting: Screen = takeover_put_back_starting_screen();
    assert_screen_matches_section(
        &put_back_starting,
        "Putting the older version back, starting",
    );
    let put_back_still: Screen = takeover_still_working_screen(None, true);
    assert_screen_matches_section(
        &put_back_still,
        "Putting the older version back, still working",
    );
}

/// Putting the older version back finished is a success naming the looked-up state.
#[test]
fn put_back_done_screen_names_the_looked_up_state() {
    let screen: Screen = takeover_put_back_done_screen(OlderVersionState::RunningAgain);
    assert_screen_matches_section(
        &screen,
        "Taking the older version's place, after putting the older version back",
    );
    let stopped: Screen = takeover_put_back_done_screen(OlderVersionState::NotRunning);
    assert_screen_matches_section(
        &stopped,
        "Taking the older version's place, after putting the older version back when it was stopped",
    );
    let failed_running: Screen =
        takeover_put_back_failed_screen(OlderVersionState::NotRunning, true, PROGRAM);
    assert_screen_matches_section(
        &failed_running,
        "Taking the older version's place, put back failed and older not running",
    );
    let failed_stopped: Screen =
        takeover_put_back_failed_screen(OlderVersionState::RunningAgain, false, PROGRAM);
    assert_screen_matches_section(
        &failed_stopped,
        "Taking the older version's place, put back failed and older was stopped",
    );
    let failed_other: Screen =
        takeover_put_back_failed_screen(OlderVersionState::AnotherProgram, true, PROGRAM);
    assert_screen_matches_section(
        &failed_other,
        "Taking the older version's place, put back failed and another program runs",
    );
    let failed_unknown: Screen =
        takeover_put_back_failed_screen(OlderVersionState::CouldNotCheck, false, PROGRAM);
    assert_screen_matches_section(
        &failed_unknown,
        "Taking the older version's place, put back failed and service could not be checked",
    );
}

/// A first setup heartbeat says it is setting up,
/// not taking an older version's place.
#[test]
fn setup_still_working_names_setup() {
    assert_screen_matches_section(&setup_still_working_screen(), "Setup, still working");
}

/// A setup step run during take-over reuses the setup step label.
#[test]
fn another_setup_step_names_what_setup_does() {
    let step: SetupStep = SetupStep::SwitchOnRecording;
    let screen: Screen = setup_step_progress_screen(&step, 2, 4);
    assert_screen_matches_section(
        &screen,
        "Taking the older version's place, another setup step",
    );
}

/// The end screen names what was kept,
/// what was left alone and what the person types next.
#[test]
fn the_end_screen_names_what_is_kept_left_alone_and_what_to_type() {
    let screen: Screen = takeover_done_screen(&plan_before());
    assert_screen_matches_section(&screen, "Taking the older version's place, at the end");
}

/// A failed take-over says what failed and what state the older version is in.
#[test]
fn failed_screens_say_what_failed_and_how_the_older_version_stands() {
    let running: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&running, PROGRAM),
        "Taking the older version's place, failed and older running again",
    );
    let stopped: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("files_kept", 7, 8))),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::NotRunning,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&stopped, PROGRAM),
        "Taking the older version's place, failed and older not running",
    );
    let failed_back: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        reason: None,
        going_back_failed: true,
        older: OlderVersionState::NotRunning,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&failed_back, PROGRAM),
        "Taking the older version's place, failed and going back failed too",
    );
    let other_program: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::AnotherProgram,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&other_program, PROGRAM),
        "Taking the older version's place, failed and another program runs",
    );
    let unchecked: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::CouldNotCheck,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&unchecked, PROGRAM),
        "Taking the older version's place, failed and the service could not be checked",
    );
    let unsafe_child: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_safely_phrase(),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&unsafe_child, PROGRAM),
        "Taking the older version's place, failed before starting safely",
    );
}

/// A program path with spaces is quoted so the line can be typed as it stands.
#[test]
fn failure_and_doctor_lines_quote_a_program_path_with_spaces() {
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,

        going_back_reason: None,
    };
    let spaced: &str = r"C:\wfwc new\wfwc.exe";
    let failed: String = rendered(&takeover_run_failed_screen(&report, spaced));
    assert!(
        failed.contains(r#"Type "C:\wfwc new\wfwc.exe" to try again."#),
        "{failed}"
    );
    let doctor: String = takeover_untouched_doctor_detail(spaced);
    assert_eq!(doctor, r#"Run "C:\wfwc new\wfwc.exe" to take its place."#);
}

/// A failed step names its reason below what failed.
#[test]
fn a_failure_screen_prints_the_structured_reason_below_what_failed() {
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail: "putting the new programs in place".to_string(),
        reason: Some(
            crate::takeover_failure_reason::TakeoverFailureReason::FileInUse {
                path: r"C:\Program Files\wfwc\wfwc.exe".to_string(),
                programs: vec!["Notepad".to_string()],
            },
        ),
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,

        going_back_reason: None,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&report, PROGRAM),
        "Taking the older version's place, failed and an open file is named",
    );
}

/// A changed plan,
/// a changed service program and an interruption each produce their own screen.
#[test]
fn refusal_and_interruption_screens_match_the_file() {
    assert_screen_matches_section(
        &takeover_plan_changed_screen(PROGRAM),
        "Taking the older version's place, plan changed",
    );
    assert_screen_matches_section(
        &takeover_service_changed_screen(PROGRAM),
        "Taking the older version's place, service program changed",
    );
    assert_screen_matches_section(
        &takeover_interrupted_screen(PROGRAM),
        "Taking the older version's place, interrupted",
    );
    assert_screen_matches_section(
        &takeover_unknown_ending_screen(OlderVersionState::CouldNotCheck, PROGRAM),
        "Taking the older version's place, unknown ending",
    );
}

/// The failure sentence names the last progress word when there is one.
#[test]
fn failure_phrase_names_the_last_progress_word() {
    assert_eq!(
        takeover_failure_phrase(None),
        "taking the older version's place"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("added", 1, 2))),
        "moving your rules"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("removed", 1, 2))),
        "taking away the old rules"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("files_kept", 7, 8))),
        "setting the older wfwc's files aside"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("done", 8, 8))),
        "finishing the take-over"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("service_start_pending", 1, 120))),
        "starting the new background service"
    );
    assert_eq!(
        takeover_failure_phrase_with_direction(Some(&line("added", 1, 2)), true),
        "putting your old rules back"
    );
    assert_eq!(
        takeover_failure_phrase_with_direction(Some(&line("service_start_pending", 1, 120)), true),
        "starting the older background service"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("later", 1, 1))),
        "taking the older version's place"
    );
}

/// The progress state notices rollback words and remembers the last line for heartbeats.
#[test]
fn progress_state_tracks_rollback_and_keeps_the_last_line() {
    // `mut` allows changing the variable after it is created.
    let mut state: TakeoverProgressState = TakeoverProgressState::new();
    assert_eq!(
        rendered_block(&state.heartbeat()),
        rendered_block(&takeover_still_working_screen(None, false))
    );
    let first: Option<Screen> = state.observe(line("adding", 0, 1906));
    assert!(first.is_some());
    assert!(!state.rolling_back());
    let back: Option<Screen> = state.observe(line("rolling_back", 1, 1));
    assert!(back.is_some());
    assert!(state.rolling_back());
    let old_rule: Option<Screen> = state.observe(line("added", 120, 153));
    assert_eq!(
        rendered_block(&old_rule.expect("a rollback line")),
        rendered_block(
            &takeover_progress_screen(&line("added", 120, 153), true).expect("a screen")
        )
    );
    let unknown: Option<Screen> = state.observe(line("unknown_thing", 1, 1));
    assert!(unknown.is_none());
    assert_eq!(
        rendered_block(&state.heartbeat()),
        rendered_block(&takeover_still_working_screen(
            Some(&line("added", 120, 153)),
            true
        ))
    );
}

/// A put-back failure shows its own reason below the first one when they differ.
#[test]
fn failed_screen_shows_a_differing_put_back_reason() {
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("files_kept", 7, 8))),
        reason: Some(crate::TakeoverFailureReason::Other {
            message: r"both C:\ProgramData\wfwc\watches.json and kept C:\ProgramData\wfwc\watches.json.older-wfwc exist; refusing to guess which to keep".to_string(),
        }),
        going_back_failed: true,
        going_back_reason: Some(Box::new(crate::TakeoverFailureReason::Other {
            message: r"both C:\ProgramData\wfwc\watches.json and kept C:\ProgramData\wfwc\watches.json.older-wfwc exist; refusing to overwrite".to_string(),
        })),
        older: OlderVersionState::NotRunning,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&report, PROGRAM),
        "Taking the older version's place, failed and going back failed with its own reason",
    );
    let same: TakeoverFailureReport = TakeoverFailureReport {
        going_back_reason: report.reason.clone().map(Box::new),
        ..report
    };
    let screen = takeover_run_failed_screen(&same, PROGRAM);
    let text: String = rendered(&screen);
    assert!(!text.contains("Why putting it back failed"), "{text}");
}

/// A finished take-over without readable numbers leaves the counts out rather than show zeros.
#[test]
fn done_screen_without_numbers_leaves_counts_out() {
    let mut plan: OlderTakeover = plan_before();
    plan.plan_unknown = true;
    plan.folder_answers = 0;
    plan.single_programs = 0;
    plan.folders_kept = 0;
    plan.rules_kept = 0;
    assert_screen_matches_section(
        &takeover_done_screen(&plan),
        "An older wfwc taken over without numbers",
    );
}

/// A different build of wfwc that began the take-over says so plainly.
#[test]
fn failed_screen_says_another_build_began_this() {
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("done", 8, 8))),
        reason: Some(crate::TakeoverFailureReason::Other {
            message: takeover_other_build_phrase(),
        }),
        going_back_failed: false,
        going_back_reason: None,
        older: OlderVersionState::RunningAgain,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&report, PROGRAM),
        "Taking the older version's place, failed because another build began it",
    );
}

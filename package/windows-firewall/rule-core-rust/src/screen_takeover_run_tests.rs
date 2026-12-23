//! Controls for the screens and progress lines of running the take-over.

/// Builders and fixture parsers shared by the screen test files.
use super::fixture_support::*;
/// Everything visible through the screen module.
use super::*;
/// The progress line and state types the screens read.
use crate::takeover_progress::{
    TakeoverProgressLine,
    TakeoverProgressState,
};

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
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,
    };
}

fn line(
    what: &str,
    count: usize,
    of: usize,
) -> TakeoverProgressLine {
    return TakeoverProgressLine {
        what: what.to_string(),
        count,
        of,
    };
}

#[test]
fn starting_line_and_each_phase_count_match_the_file() {
    assert_screen_matches_section(
        &takeover_starting_screen(),
        "Taking the older version's place, starting",
    );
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
    for (what, step, section) in phases {
        let event: TakeoverProgressLine = line(what, step, 8);
        let screen: Screen = takeover_progress_screen(&event, false).expect("a phase screen");
        assert_screen_matches_section(&screen, section);
    }
}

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
    let not_running: String = rendered_block(&takeover_put_back_done_screen(
        OlderVersionState::NotRunning,
    ));
    assert!(
        not_running.contains("The older version is not running again."),
        "{not_running}"
    );
    assert!(
        !not_running.to_lowercase().contains("failed"),
        "{not_running}"
    );
}

#[test]
fn another_setup_step_names_what_setup_does() {
    let step: SetupStep = SetupStep::SwitchOnRecording;
    let screen: Screen = setup_step_progress_screen(&step, 2, 4);
    assert_screen_matches_section(
        &screen,
        "Taking the older version's place, another setup step",
    );
}

#[test]
fn the_end_screen_names_what_is_kept_left_alone_and_what_to_type() {
    let screen: Screen = takeover_done_screen(&plan_before());
    assert_screen_matches_section(&screen, "Taking the older version's place, at the end");
}

#[test]
fn failed_screens_say_what_failed_and_how_the_older_version_stands() {
    let running: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&running),
        "Taking the older version's place, failed and older running again",
    );
    let stopped: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("files_kept", 7, 8))),
        going_back_failed: false,
        older: OlderVersionState::NotRunning,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&stopped),
        "Taking the older version's place, failed and older not running",
    );
    let failed_back: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        going_back_failed: true,
        older: OlderVersionState::NotRunning,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&failed_back),
        "Taking the older version's place, failed and going back failed too",
    );
    let other_program: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        going_back_failed: false,
        older: OlderVersionState::AnotherProgram,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&other_program),
        "Taking the older version's place, failed and another program runs",
    );
    let unchecked: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_failure_phrase(Some(&line("added", 1200, 1906))),
        going_back_failed: false,
        older: OlderVersionState::CouldNotCheck,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&unchecked),
        "Taking the older version's place, failed and the service could not be checked",
    );
    let unsafe_child: TakeoverFailureReport = TakeoverFailureReport {
        detail: takeover_safely_phrase(),
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,
    };
    assert_screen_matches_section(
        &takeover_run_failed_screen(&unsafe_child),
        "Taking the older version's place, failed before starting safely",
    );
}

#[test]
fn refusal_and_interruption_screens_match_the_file() {
    assert_screen_matches_section(
        &takeover_plan_changed_screen(),
        "Taking the older version's place, plan changed",
    );
    assert_screen_matches_section(
        &takeover_service_changed_screen(),
        "Taking the older version's place, service program changed",
    );
    assert_screen_matches_section(
        &takeover_interrupted_screen(),
        "Taking the older version's place, interrupted",
    );
    assert_screen_matches_section(
        &takeover_unknown_ending_screen(OlderVersionState::CouldNotCheck),
        "Taking the older version's place, unknown ending",
    );
}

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
        "starting the new background service"
    );
    assert_eq!(
        takeover_failure_phrase(Some(&line("later", 1, 1))),
        "taking the older version's place"
    );
}

#[test]
fn progress_state_tracks_rollback_and_keeps_the_last_line() {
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

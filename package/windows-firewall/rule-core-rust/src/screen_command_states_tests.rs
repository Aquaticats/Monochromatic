//! What:
//!     Controls for the command-state and setup screens.
//! Why:
//!     Each state and setup screen is compared as whole text with its further-screens fixture section.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Screens are compared through the shared test helper.
//! ```

/// What:
///     `super::fixture_support` holds the shared test builders and fixture parsers:
///     `assert_screen_matches_section`,
///     `path`,
///     `program_match`,
///     `stopped_entry` and `folder_rule`.
/// Why:
///     These controls build command-state and setup screen inputs
///     and compare the rendered text with the further-screens fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertScreenMatchesSection, folderRule, path, programMatch, stoppedEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `Screen` value and every command-state and setup builder under control here.
/// Why:
///     The controls call `still_searching_screen`,
///     `not_as_seen_screen`,
///     `setup_plan_screen` and the rest through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// The still-searching and changed-fact screens match the file.
#[test]
fn command_state_screens_match_the_file() {
    // `&still_searching_screen(...)` borrows the returned `Screen` read-only for the comparison.
    assert_screen_matches_section(
        &still_searching_screen(&path(r"C:\Program Files\Adobe")),
        "Still searching a folder",
    );
    assert_screen_matches_section(
        &not_as_seen_screen(),
        "Something changed since the person saw it",
    );
    assert_screen_matches_section(
        &service_not_answering_screen(),
        "The service did not answer",
    );
}

/// The progress,
/// ports and left-out screens match the file.
#[test]
fn command_progress_and_stopped_notes_match_the_file() {
    assert_screen_matches_section(
        &still_searching_found_screen(12),
        "Still searching a folder, from the service",
    );
    let svchost: ProgramMatch =
        program_match(r"C:\Windows\System32\svchost.exe", None, None, 91, true);
    // `None` is the absent variant of `Option`: this stopped entry has no last refusal time.
    let mut ports_entry: StoppedEntry = stopped_entry(svchost, None);
    // `Vec::from([...])` builds the owned list of port numbers from a fixed array.
    ports_entry.ports = Vec::from([445, 5353, 5355]);
    // `vec![ports_entry]` is the macro that builds a one-element `Vec`.
    let ports_list: StoppedList = StoppedList {
        entries: vec![ports_entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    assert_screen_matches_section(
        &stopped_list_screen(&ports_list, NOW),
        "The stopped list with one entry covering several ports",
    );
    let sharex: ProgramMatch = program_match(
        r"C:\Program Files\ShareX\ShareX.exe",
        Some("ShareX"),
        None,
        12,
        false,
    );
    let left_out_list: StoppedList = StoppedList {
        entries: vec![stopped_entry(sharex, None)],
        notices: StatusNotices::all_good(),
        left_out_count: 5,
        outbound_allows_by_default: false,
    };
    assert_screen_matches_section(
        &stopped_list_screen(&left_out_list, NOW),
        "The stopped list with more left out",
    );
}

/// The allowed-but-refused screen matches the file.
#[test]
fn allowed_but_refused_screen_matches_the_file() {
    let chrome: ProgramMatch = program_match(
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        None,
        None,
        0,
        false,
    );
    assert_screen_matches_section(
        &allowed_but_refused_screen(&chrome, "File sharing"),
        "An allowed program is still refused",
    );
}

/// The yes-required,
/// empty-search and empty-word screens match the file.
#[test]
fn command_input_screens_match_the_file() {
    assert_screen_matches_section(
        &yes_required_screen(),
        "A change without a terminal and without --yes",
    );
    assert_screen_matches_section(
        &other_rules_empty_screen("vpn tunnel"),
        "No rule on this PC has the words in its name or the program it is about",
    );
    assert_screen_matches_section(&empty_word_screen(), "An empty word was typed");
}

/// The setup ready,
/// plan and outcome screens match the file.
#[test]
fn setup_screens_match_the_file() {
    // `Vec::new()` starts the empty list of setup steps.
    let empty_plan: SetupPlan = SetupPlan {
        steps: Vec::new(),
    };
    assert_screen_matches_section(
        &setup_plan_screen(&empty_plan),
        "wfwc setup, with nothing wrong",
    );
    let plan: SetupPlan = SetupPlan {
        steps: Vec::from([
            SetupStep::PutPrograms {
                folder: path(r"C:\Program Files\wfwc"),
            },
            SetupStep::InstallService,
            SetupStep::StartService,
            SetupStep::SwitchOnRecording,
            SetupStep::PutOnPath {
                folder: path(r"C:\Program Files\wfwc"),
            },
        ]),
    };
    assert_screen_matches_section(&setup_plan_screen(&plan), "wfwc setup, what it will do");
    let holds: SetupHolds = SetupHolds {
        folder: path(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    };
    assert_screen_matches_section(
        &setup_holds_screen(&holds),
        "wfwc setup, what holds at the end",
    );
    // `.clone()` makes a full owned copy of `SetupHolds` so the original stays unchanged.
    // `mut` allows changing this copy's adopted decision count.
    let mut with_kept: SetupHolds = holds.clone();
    with_kept.adopted_decisions = 2;
    assert_screen_matches_section(
        &setup_holds_screen(&with_kept),
        "wfwc setup, kept decisions came back",
    );
    let mut missing_recording: SetupHolds = holds.clone();
    missing_recording.recording = false;
    assert_screen_matches_section(
        &setup_holds_screen(&missing_recording),
        "wfwc setup, something did not hold",
    );
    // A taking over that another build began ends with the programs of that build in the folder.
    let mut another_build: SetupHolds = holds.clone();
    another_build.programs_present = false;
    assert_screen_matches_section(
        &setup_holds_screen(&another_build),
        "wfwc setup, the programs there are of another build",
    );
}

/// The mend end screens report only the performed steps and nothing else that already held.
#[test]
fn setup_mend_screens_match_the_file() {
    let holds: SetupHolds = SetupHolds {
        folder: path(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    };
    assert_screen_matches_section(
        &setup_mend_screen(&holds, &[SetupStep::StartService]),
        "wfwc mend done, background service started",
    );
    assert_screen_matches_section(
        &setup_mend_screen(
            &holds,
            &[SetupStep::StartService, SetupStep::SwitchOnRecording],
        ),
        "wfwc mend done, service started and recording switched on",
    );
    assert_screen_matches_section(
        &setup_mend_screen(&holds, &[SetupStep::SwitchOnFirewall]),
        "wfwc mend done, Windows Firewall switched on",
    );
    assert_screen_matches_section(
        &setup_mend_screen(
            &holds,
            &[SetupStep::ReplacePrograms {
                folder: path(r"C:\Program Files\wfwc"),
            }],
        ),
        "wfwc mend done, programs replaced",
    );
    assert_screen_matches_section(
        &setup_mend_screen(&holds, &[SetupStep::SwitchOnRecording]),
        "wfwc mend done, recording switched on",
    );
    assert_screen_matches_section(
        &setup_mend_screen(
            &holds,
            &[SetupStep::PutOnPath {
                folder: path(r"C:\Program Files\wfwc"),
            }],
        ),
        "wfwc mend done, word wfwc put on PATH",
    );
    assert_screen_matches_section(
        &setup_mend_screen(&holds, &[SetupStep::RegisterInstalledApp]),
        "wfwc mend done, Installed apps entry written",
    );
    let mut kept: SetupHolds = holds.clone();
    kept.adopted_decisions = 1;
    assert_screen_matches_section(
        &setup_mend_screen(&kept, &[SetupStep::StartService]),
        "wfwc mend done, service started and one kept decision back",
    );
    let mut stopped: SetupHolds = holds.clone();
    stopped.service_running = false;
    assert_screen_matches_section(
        &setup_mend_screen(&stopped, &[SetupStep::StartService]),
        "wfwc mend done, service did not hold",
    );
    let mut policy_kept: SetupHolds = holds.clone();
    policy_kept.firewall_on = false;
    policy_kept.firewall_kept_off_by_policy = true;
    policy_kept.firewall_on_networks = "your home and public networks".to_string();
    policy_kept.firewall_kept_off_networks = "your work network".to_string();
    assert_screen_matches_section(
        &setup_mend_screen(&policy_kept, &[SetupStep::SwitchOnFirewall]),
        "wfwc mend done, Windows Firewall on for some networks while policy keeps one off",
    );
    assert_screen_matches_section(
        &setup_holds_screen(&policy_kept),
        "wfwc setup, policy keeps one firewall profile off",
    );
}

/// The duration confirmation matches the file and Enter leaves.
#[test]
fn own_duration_confirmation_matches_the_file() {
    let now: i64 = 1_000_000;
    let change: OwnDurationChange = OwnDurationChange {
        rule: folder_rule(r"C:\Program Files\Adobe", Action::Block, Expiry::Forever),
        new_expiry: Expiry::At {
            unix_seconds: now + 3600,
        },
    };
    let screen: Screen = own_duration_confirmation_screen(&change, now);
    assert_screen_matches_section(&screen, "Changing how long one of your own answers lasts");
    // What: `.as_ref()` lends the optional question as `Option<&Question>` without moving it,
    //       and `.expect("duration change asks")` unwraps the present value or stops the test.
    // Why: The test reads the question's answer meanings while the screen still owns it.
    let question: &Question = screen.question.as_ref().expect("duration change asks");
    // `Some(AnswerMeaning::Leave)` is the present variant of `Option`, wrapping the meaning.
    assert_eq!(question.interpret(""), Some(AnswerMeaning::Leave));
    assert_eq!(question.interpret("y"), Some(AnswerMeaning::Confirm));
}

/// A stopped program that a rule blocks is listed under the rule heading with the rule and what to type.
#[test]
fn stopped_list_with_a_blocking_rule_names_it_and_says_what_to_type() {
    let denied: ProgramMatch = program_match(r"C:\trial-allow\win2.exe", None, None, 4, false);
    let mut entry: StoppedEntry = stopped_entry(denied, None);
    entry.blocked_by_rule = Some("trial-win-block".to_string());
    let list: StoppedList = StoppedList {
        entries: vec![entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let text: String = rendered(&stopped_list_screen(&list, NOW));
    assert!(
        text.contains("Stopped today, because a rule blocks them:"),
        "text: {text}"
    );
    assert!(
        text.contains("blocked by \"trial-win-block\""),
        "text: {text}"
    );
    assert!(
        text.contains("To change that rule:  wfwc rules trial-win-block"),
        "text: {text}"
    );
    assert!(
        !text.contains("because nothing allows them yet:"),
        "the heading is true: {text}"
    );
    assert_screen_matches_section(
        &stopped_list_screen(&list, NOW),
        "The stopped list with a program a Windows rule blocks",
    );
}

/// A stopped program blocked by a policy rule names it and says it cannot be changed here.
#[test]
fn stopped_list_with_a_managed_blocking_rule_names_it_and_explains() {
    let denied: ProgramMatch = program_match(r"C:\trial-allow\win2.exe", None, None, 4, false);
    let mut entry: StoppedEntry = stopped_entry(denied, None);
    entry.blocked_by_rule = Some("policy-block-gpo".to_string());
    entry.blocked_by_managed_rule = true;
    let list: StoppedList = StoppedList {
        entries: vec![entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    assert_screen_matches_section(
        &stopped_list_screen(&list, NOW),
        "The stopped list with a program a policy of whoever manages this PC blocks",
    );
}

/// Both stopped groups keep one continuous numbering under their true headings.
/// The list comes sorted,
/// and the screen changes nothing about its order.
#[test]
fn stopped_list_with_both_causes_match_the_file() {
    let sharex: ProgramMatch = program_match(
        r"C:\Program Files\ShareX\ShareX.exe",
        Some("ShareX"),
        None,
        12,
        false,
    );
    let denied: ProgramMatch = program_match(r"C:\trial-allow\win2.exe", None, None, 4, false);
    let mut rule_entry: StoppedEntry = stopped_entry(denied, None);
    rule_entry.blocked_by_rule = Some("trial-win-block".to_string());
    let list: StoppedList = StoppedList {
        entries: vec![stopped_entry(sharex, None), rule_entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    assert_screen_matches_section(
        &stopped_list_screen(&list, NOW),
        "The stopped list with both a rule-blocked and a not-yet-allowed program",
    );
}

/// A program a rule of Windows blocks gets the allow hint because allowing can delete that rule now.
#[test]
fn stopped_list_offers_allow_when_a_rule_blocks_the_first_program() {
    let denied: ProgramMatch = program_match(r"C:\trial-allow\win2.exe", None, None, 4, false);
    let mut entry: StoppedEntry = stopped_entry(denied, None);
    entry.blocked_by_rule = Some("trial-win-block".to_string());
    let list: StoppedList = StoppedList {
        entries: vec![entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let text: String = rendered(&stopped_list_screen(&list, NOW));
    assert!(
        text.contains("Let one use the internet:   wfwc allow 1"),
        "text: {text}"
    );
    assert!(
        text.contains("To change that rule:  wfwc rules trial-win-block"),
        "text: {text}"
    );
}

/// A program a policy rule blocks gets no allow hint because allowing changes nothing.
#[test]
fn stopped_list_does_not_offer_allow_for_a_policy_blocked_first_program() {
    let denied: ProgramMatch = program_match(r"C:\trial-allow\win2.exe", None, None, 4, false);
    let mut entry: StoppedEntry = stopped_entry(denied, None);
    entry.blocked_by_rule = Some("policy-block-gpo".to_string());
    entry.blocked_by_managed_rule = true;
    let list: StoppedList = StoppedList {
        entries: vec![entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let text: String = rendered(&stopped_list_screen(&list, NOW));
    assert!(!text.contains("Let one use the internet"), "text: {text}");
}

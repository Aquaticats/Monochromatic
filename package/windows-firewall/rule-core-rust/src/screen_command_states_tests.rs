//! Controls for the command and setup screens added for piece 5.

/// Builders and fixture parsers shared by the screen test files.
use super::fixture_support::*;
/// Everything visible through the screen module.
use super::*;

/// The still-searching and changed-fact screens match the file.
#[test]
fn command_state_screens_match_the_file() {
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
    let mut ports_entry: StoppedEntry = stopped_entry(svchost, None);
    ports_entry.ports = Vec::from([445, 5353, 5355]);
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
        "No rule on this PC has the words in its name",
    );
    assert_screen_matches_section(&empty_word_screen(), "An empty word was typed");
}

/// The setup older-version,
/// ready,
/// plan and outcome screens match the file.
#[test]
fn setup_screens_match_the_file() {
    assert_screen_matches_section(
        &setup_older_version_screen(),
        "An older version of wfwc is installed",
    );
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
    };
    assert_screen_matches_section(
        &setup_holds_screen(&holds),
        "wfwc setup, what holds at the end",
    );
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
    let question: &Question = screen.question.as_ref().expect("duration change asks");
    assert_eq!(question.interpret(""), Some(AnswerMeaning::Leave));
    assert_eq!(question.interpret("y"), Some(AnswerMeaning::Confirm));
}

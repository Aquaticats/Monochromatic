//! Controls for the further and added accepted screens.

/// Builders and fixture parsers shared by the screen test files.
use super::fixture_support::*;
/// Everything visible through the screen module.
use super::*;

/// The two status notices match their further fixture sections.
#[test]
fn further_status_notices_match_the_file() {
    assert_screen_matches_section(
        &service_not_running_screen(),
        "The service is not installed or not running (first lines of wfwc, before anything else)",
    );
    assert_screen_matches_section(
        &refusals_not_recorded_screen(true),
        "Refusals are not recorded",
    );
}

/// The empty stopped and empty rules screens match their further fixture sections.
#[test]
fn further_empty_lists_match_the_file() {
    assert_screen_matches_section(&stopped_empty_screen(), "wfwc, nothing was stopped");
    let empty_stopped: StoppedList = StoppedList::default();
    assert_screen_matches_section(
        &stopped_list_screen(&empty_stopped, NOW),
        "wfwc, nothing was stopped",
    );
    assert_screen_matches_section(&rules_empty_screen(), "wfwc rules, nothing decided yet");
    let empty_rules: RulesList = RulesList::default();
    assert_screen_matches_section(
        &rules_list_screen(&empty_rules, NOW),
        "wfwc rules, nothing decided yet",
    );
}

/// Program choices and suggestions match their further fixture sections.
#[test]
fn further_program_choices_and_suggestions_match_the_file() {
    let nightly: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let stable: &str =
        r"C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe";
    let choices: Vec<ProgramMatch> = vec![
        program_match(nightly, None, None, 655, false),
        program_match(stable, None, None, 0, false),
    ];
    assert_screen_matches_section(
        &program_choices_screen("cargo", &choices),
        "Several programs have the name (wfwc allow cargo)",
    );
    let vantage_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let suggestions: Vec<ProgramMatch> = vec![program_match(vantage_path, None, None, 0, false)];
    assert_screen_matches_section(
        &program_suggestions_screen("vantage", &suggestions),
        "No program has the name, some contain it (wfwc block vantage)",
    );
}

/// Lookup errors and the svchost warning match their further fixture sections.
#[test]
fn further_lookup_problems_and_svchost_match_the_file() {
    assert_screen_matches_section(
        &number_not_in_list_screen("9", 4),
        "A number that is not in the list",
    );
    assert_screen_matches_section(
        &missing_path_screen(&path(r"C:\Games\old.exe")),
        "A path that is not there",
    );
    assert_screen_matches_section(
        &not_program_screen(&path(r"C:\Games\readme.txt")),
        "A file that is not a program",
    );
    let svchost: ProgramMatch =
        program_match(r"C:\Windows\System32\svchost.exe", None, None, 91, true);
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: svchost,
        blocked_folder: None,
    };
    assert_screen_matches_section(
        &program_change_confirmation_screen(&change),
        "svchost.exe (wfwc allow 4)",
    );
}

/// The signed-program note is present as its exact further fixture line.
#[test]
fn further_signed_program_note_matches_the_file() {
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program_match(lenovo_path, None, Some("Lenovo"), 48, false),
        blocked_folder: None,
    };
    let screen: Screen = program_change_confirmation_screen(&change);
    let expected: String = further_section("A signed program, extra line in the question");
    let rendered_screen: String = rendered(&screen);
    let mut found: bool = false;
    for line in rendered_screen.split('\n') {
        if line == expected {
            found = true;
        }
    }
    assert!(found, "the signed note line matches the fixture exactly");
}

/// Already holds,
/// narrow-allow conflict and open-port screens match their further sections.
#[test]
fn further_already_holds_conflict_and_open_port_match_the_file() {
    let cargo: ProgramMatch = program_match(
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
        None,
        None,
        655,
        false,
    );
    let already: AnswerAlreadyHolds = AnswerAlreadyHolds {
        action: Action::Allow,
        program: cargo,
    };
    assert_screen_matches_section(&already_holds_screen(&already), "The answer already holds");
    let chrome: ProgramMatch = program_match(
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        None,
        None,
        0,
        false,
    );
    let conflict: BlockConflict = BlockConflict {
        program: chrome.clone(),
        block: folder_rule(r"C:\Program Files\Google", Action::Block, Expiry::Forever),
        allow: program_rule(
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            Action::Allow,
            None,
            Some(Limit::Port {
                port: PortLimit {
                    port: 443,
                    protocol: PortProtocol::Tcp,
                },
            }),
            Expiry::Forever,
        ),
    };
    assert_screen_matches_section(
        &block_conflict_screen(&conflict),
        "A narrow allow under a block (from the pop-up or a rule)",
    );
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Nothing,
        blocking_rule: None,
        blocked_program_rule: None,
    };
    assert_screen_matches_section(
        &open_port_confirmation_screen(&request),
        "Opening a port nothing waits on (wfwc open 25565)",
    );
    assert_screen_matches_section(&not_a_port_screen("70000"), "Not a port (wfwc open 70000)");
}

/// An unnamed waiting program and svchost.exe with Windows service names match their further sections.
#[test]
fn further_open_port_unnamed_and_svchost_screens_match_the_file() {
    let unnamed: OpenPortRequest = OpenPortRequest {
        port: 135,
        waiting_program: WaitingProgram::Unnamed,
        blocking_rule: None,
        blocked_program_rule: None,
    };
    assert_screen_matches_section(
        &open_port_confirmation_screen(&unnamed),
        "Opening a port whose waiting program Windows does not name",
    );
    let svchost_path: &str = r"C:\Windows\System32\svchost.exe";
    let one_service: OpenPortRequest = OpenPortRequest {
        port: 135,
        waiting_program: WaitingProgram::Named {
            program: program_match(svchost_path, None, None, 0, true),
            services: vec!["RPC Endpoint Mapper".to_string()],
        },
        blocking_rule: None,
        blocked_program_rule: None,
    };
    assert_screen_matches_section(
        &open_port_confirmation_screen(&one_service),
        "Opening a port held by svchost.exe, which Windows says runs a service",
    );
    let several_services: OpenPortRequest = OpenPortRequest {
        port: 135,
        waiting_program: WaitingProgram::Named {
            program: program_match(svchost_path, None, None, 0, true),
            services: vec![
                "RPC Endpoint Mapper".to_string(),
                "Remote Procedure Call (RPC)".to_string(),
            ],
        },
        blocking_rule: None,
        blocked_program_rule: None,
    };
    assert_screen_matches_section(
        &open_port_confirmation_screen(&several_services),
        "Opening a port held by svchost.exe with several Windows services",
    );
    let unnamed_service: OpenPortRequest = OpenPortRequest {
        port: 135,
        waiting_program: WaitingProgram::Named {
            program: program_match(svchost_path, None, None, 0, true),
            services: Vec::new(),
        },
        blocking_rule: None,
        blocked_program_rule: None,
    };
    assert_screen_matches_section(
        &open_port_confirmation_screen(&unnamed_service),
        "Opening a port held by svchost.exe when Windows does not say its service",
    );
}

/// Outcome screens match their further fixture sections.
#[test]
fn further_outcomes_match_the_file() {
    assert_screen_matches_section(&nothing_changed_screen(), "The person left the question");
    assert_screen_matches_section(
        &permission_denied_screen(),
        "Windows' permission window was answered with No",
    );
    assert_screen_matches_section(&change_failed_screen("<the message>"), "The change failed");
    assert_screen_matches_section(&nothing_to_undo_screen(), "wfwc undo, nothing to undo");
}

/// The rule-duration rows and port undo lines match their further fixture sections.
#[test]
fn further_rule_durations_and_port_undo_match_the_file() {
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let sharex_path: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let chrome_path: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let entries: Vec<RuleEntry> = vec![
        rule_entry(
            program_rule(
                lenovo_path,
                Action::Block,
                None,
                None,
                Expiry::UntilRestart {
                    boot_id: 4,
                },
            ),
            None,
            None,
            None,
            None,
            true,
        ),
        rule_entry(
            program_rule(
                sharex_path,
                Action::Allow,
                None,
                None,
                Expiry::At {
                    unix_seconds: NOW + 720,
                },
            ),
            Some("ShareX"),
            None,
            None,
            None,
            false,
        ),
        rule_entry(
            program_rule(
                chrome_path,
                Action::Allow,
                None,
                Some(Limit::Port {
                    port: PortLimit {
                        port: 443,
                        protocol: PortProtocol::Tcp,
                    },
                }),
                Expiry::Forever,
            ),
            None,
            None,
            None,
            None,
            false,
        ),
    ];
    let rows: Vec<Line> = super::rule_rows::rule_rows(&entries, NOW, false);
    let row_screen: Screen = Screen::new(rows, None);
    assert_screen_matches_section(&row_screen, "How long an answer still lasts, in wfwc rules");
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 30,
        change: UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Java".to_string()),
        },
    };
    let undo_screen: Screen = undo_confirmation_screen(&undo, NOW);
    let undo_text: String = rendered_block(&undo_screen);
    let mut first_two: Vec<&str> = Vec::new();
    for (index, line) in undo_text.split('\n').enumerate() {
        if index < 2 {
            first_two.push(line);
        }
    }
    let summary: String = first_two.join("\n");
    assert_eq!(summary, further_section("A port was opened, then undone"));
}

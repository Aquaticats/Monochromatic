//! Controls for the further and added accepted screens.

/// What:
///     `super::fixture_support` holds the shared test builders and fixture parsers:
///     `assert_screen_matches_section`,
///     `assert_wrapped_screen_matches_section`,
///     `further_section`,
///     `program_rule`,
///     `folder_rule`,
///     `rule_entry`,
///     `program_match`,
///     `path`,
///     `rendered`,
///     `rendered_block` and `NOW`.
/// Why:
///     These controls build each further accepted screen
///     and compare its whole rendered text with its further-screens fixture section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOW, assertScreenMatchesSection, assertWrappedScreenMatchesSection,
///   folderRule, furtherSection, path, programMatch, programRule, rendered, renderedBlock,
///   ruleEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its screen builders and plain values
///     (`StatusNotices`,
///     `RulesList`,
///     `BlockConflict`,
///     `UndoConfirmation` and the rest).
/// Why:
///     The controls build every further accepted screen through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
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
        blocking_rules: Vec::new(),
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
        blocking_rules: Vec::new(),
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
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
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
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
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
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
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
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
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
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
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
        after: UndoAfter::NotRecorded,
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

/// Deleting another rule says Windows decides afterwards instead of guessing by its action.
#[test]
fn further_other_rule_deletions_say_windows_decides() {
    let public: Networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let incoming_block: RuleDeletion = RuleDeletion {
        rule: RuleChoice {
            action: Action::Block,
            direction: Direction::Incoming,
            networks: public,
            address: None,
            local_port: Some(445),
            remote_port: None,
            program_path: None,
            came_with_windows: false,
        },
        home_still_reaches: false,
        other_visitors_rule: None,
        other_allows_program: None,
        other_blocks_program: None,
        windows_allows_programs_out: Some(false),
    };
    assert_wrapped_screen_matches_section(
        &delete_rule_confirmation_screen(&incoming_block),
        "Delete a blocking visitors rule",
    );
    let outgoing_allow: RuleDeletion = RuleDeletion {
        rule: RuleChoice {
            action: Action::Allow,
            direction: Direction::Outgoing,
            networks: public,
            address: None,
            local_port: None,
            remote_port: Some(443),
            program_path: Some(path(r"C:\Apps\ace.exe")),
            came_with_windows: false,
        },
        home_still_reaches: false,
        other_visitors_rule: None,
        other_allows_program: None,
        other_blocks_program: None,
        windows_allows_programs_out: Some(false),
    };
    assert_wrapped_screen_matches_section(
        &delete_rule_confirmation_screen(&outgoing_allow),
        "Delete an outgoing allow rule",
    );
    let outgoing_block: RuleDeletion = RuleDeletion {
        rule: RuleChoice {
            action: Action::Block,
            ..outgoing_allow.rule
        },
        home_still_reaches: false,
        other_visitors_rule: None,
        other_allows_program: None,
        other_blocks_program: None,
        windows_allows_programs_out: Some(false),
    };
    assert_wrapped_screen_matches_section(
        &delete_rule_confirmation_screen(&outgoing_block),
        "Delete an outgoing block rule",
    );
}

/// Facts about other rules and folder programs match their further fixture sections.
#[test]
fn further_other_rule_and_folder_facts_match_the_file() {
    let block_folder: FolderBlockRequest = FolderBlockRequest {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 2,
        programs_with_own_decision: 1,
    };
    assert_wrapped_screen_matches_section(
        &folder_block_confirmation_screen(&block_folder),
        "Block a folder where one program keeps its own decision",
    );
    let own_port: OwnAnswerDeletion = OwnAnswerDeletion::Port {
        port: 25565,
        other_rule_name: Some("Java".to_string()),
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&own_port),
        "Delete your own answer for a port when another rule still lets visitors in",
    );
    let deletion: RuleDeletion = RuleDeletion {
        rule: RuleChoice {
            action: Action::Allow,
            direction: Direction::Incoming,
            networks: Networks {
                domain: false,
                private: false,
                public: true,
            },
            address: None,
            local_port: Some(445),
            remote_port: None,
            program_path: None,
            came_with_windows: true,
        },
        home_still_reaches: true,
        other_visitors_rule: Some("File sharing home".to_string()),
        other_allows_program: None,
        other_blocks_program: None,
        windows_allows_programs_out: Some(false),
    };
    assert_wrapped_screen_matches_section(
        &delete_rule_confirmation_screen(&deletion),
        "Delete a rule that lets visitors in when another rule still does",
    );
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 30,
        change: UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: None,
        },
        after: UndoAfter::PortVisitors {
            other_rule_name: Some("Java".to_string()),
            rules_read_failed: false,
        },
    };
    assert_wrapped_screen_matches_section(
        &undo_confirmation_screen(&undo, NOW),
        "Undo a port when another rule still lets visitors in",
    );
}

/// Deleting a rule of Windows names another rule that still blocks the program.
#[test]
fn further_delete_rule_names_blocking_rule() {
    let deletion: RuleDeletion = RuleDeletion {
        rule: RuleChoice {
            action: Action::Allow,
            direction: Direction::Outgoing,
            networks: Networks {
                domain: false,
                private: false,
                public: true,
            },
            address: None,
            local_port: None,
            remote_port: None,
            program_path: Some(path(r"C:\Apps\ace.exe")),
            came_with_windows: false,
        },
        home_still_reaches: false,
        other_visitors_rule: None,
        other_allows_program: None,
        other_blocks_program: Some("Other block".to_string()),
        windows_allows_programs_out: Some(false),
    };
    assert_wrapped_screen_matches_section(
        &delete_rule_confirmation_screen(&deletion),
        "Delete a rule of Windows that lets a program out while another rule still blocks it",
    );
}

/// Deleting other rules covers every other allowing and blocking outcome.
#[test]
fn deletion_consequence_covers_other_rules_and_windows_defaults() {
    let public: Networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let outgoing: RuleChoice = RuleChoice {
        action: Action::Allow,
        direction: Direction::Outgoing,
        networks: public,
        address: None,
        local_port: None,
        remote_port: Some(443),
        program_path: Some(path(r"C:\Apps\ace.exe")),
        came_with_windows: false,
    };
    let incoming: RuleChoice = RuleChoice {
        action: Action::Allow,
        direction: Direction::Incoming,
        networks: public,
        address: None,
        local_port: Some(445),
        remote_port: None,
        program_path: None,
        came_with_windows: false,
    };
    let cases: Vec<(RuleDeletion, &str)> = vec![
        (
            RuleDeletion {
                rule: incoming,
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: None,
                windows_allows_programs_out: None,
            },
            "People on public networks will no longer reach port 445. Then Windows decides.",
        ),
        (
            RuleDeletion {
                rule: outgoing.clone(),
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: Some("Other block".to_string()),
                windows_allows_programs_out: Some(false),
            },
            "The rule \"Other block\" still keeps ace.exe off the internet.",
        ),
        (
            RuleDeletion {
                rule: outgoing.clone(),
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: Some("Other allow".to_string()),
                other_blocks_program: None,
                windows_allows_programs_out: Some(false),
            },
            "ace.exe can still use the internet: the rule \"Other allow\" still lets it out.",
        ),
        (
            RuleDeletion {
                rule: outgoing.clone(),
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: None,
                windows_allows_programs_out: Some(true),
            },
            "This removes the rule that let ace.exe use the internet. Nobody has decided about it then, and it can still use the internet.",
        ),
        (
            RuleDeletion {
                rule: outgoing.clone(),
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: None,
                windows_allows_programs_out: None,
            },
            "This removes the rule that let ace.exe use the internet. What Windows does with it then could not be read.",
        ),
        (
            RuleDeletion {
                rule: RuleChoice {
                    action: Action::Block,
                    ..outgoing.clone()
                },
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: Some("Other block".to_string()),
                windows_allows_programs_out: Some(false),
            },
            "The rule \"Other block\" still keeps ace.exe off the internet.",
        ),
        (
            RuleDeletion {
                rule: RuleChoice {
                    action: Action::Block,
                    ..outgoing.clone()
                },
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: Some("Other allow".to_string()),
                other_blocks_program: None,
                windows_allows_programs_out: Some(false),
            },
            "This removes the rule that kept ace.exe off the internet. The rule \"Other allow\" still lets it out.",
        ),
        (
            RuleDeletion {
                rule: RuleChoice {
                    action: Action::Block,
                    ..outgoing.clone()
                },
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: None,
                windows_allows_programs_out: Some(true),
            },
            "This removes the rule that kept ace.exe off the internet. It can use the internet again, like any program you did not decide on.",
        ),
        (
            RuleDeletion {
                rule: RuleChoice {
                    action: Action::Block,
                    ..outgoing
                },
                home_still_reaches: false,
                other_visitors_rule: None,
                other_allows_program: None,
                other_blocks_program: None,
                windows_allows_programs_out: None,
            },
            "This removes the rule that kept ace.exe off the internet. What Windows does with it then could not be read.",
        ),
    ];
    for (deletion, expected) in cases {
        let rendered_text: String = rendered_block(&delete_rule_confirmation_screen(&deletion))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
        assert!(
            rendered_text.contains(expected),
            "expected {expected} in {rendered_text}"
        );
    }
}

/// A program whose question nobody answered stays in the list with its number,
/// and a note says why it is blocked.
#[test]
fn further_stopped_list_with_an_unanswered_program_matches_the_file() {
    let mut entry: StoppedEntry = stopped_entry(
        program_match(r"C:\Tools\photo-backup.exe", None, None, 1, false),
        Some(NOW - 300),
    );
    entry.nobody_answered = true;
    let list: StoppedList = StoppedList {
        entries: vec![entry],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    assert_screen_matches_section(
        &stopped_list_screen(&list, NOW),
        "The stopped list with a program whose question nobody answered",
    );
}

/// The stopped list shows System with the note that it is Windows itself.
#[test]
fn further_stopped_list_with_system_matches_the_file() {
    let entries: Vec<StoppedEntry> = vec![stopped_entry(
        program_match("System", None, None, 17, false),
        None,
    )];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    assert_screen_matches_section(
        &stopped_list_screen(&list, NOW),
        "The stopped list with System, the core of Windows",
    );
}

/// Allowing or blocking System asks with its own words and the anyway question.
#[test]
fn further_system_confirmations_match_the_file() {
    let allow_change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program_match("System", None, None, 17, false),
        blocked_folder: None,
        blocking_rules: Vec::new(),
    };
    assert_screen_matches_section(
        &program_change_confirmation_screen(&allow_change),
        "System (wfwc allow 1)",
    );
    let block_change: ProgramChange = ProgramChange {
        action: Action::Block,
        program: program_match("System", None, None, 17, false),
        blocked_folder: None,
        blocking_rules: Vec::new(),
    };
    assert_screen_matches_section(
        &program_change_confirmation_screen(&block_change),
        "Block System",
    );
}

/// A System answer in wfwc rules shows the note that it is Windows itself.
#[test]
fn further_system_rule_row_matches_the_file() {
    let entries: Vec<RuleEntry> = vec![rule_entry(
        program_rule("System", Action::Allow, None, None, Expiry::Forever),
        None,
        None,
        None,
        None,
        false,
    )];
    let rows: Vec<Line> = super::rule_rows::rule_rows(&entries, NOW, false);
    let screen: Screen = Screen::new(rows, None);
    assert_screen_matches_section(&screen, "A System rule in wfwc rules");
}

/// The allow questions that name blocking rules and the undo wording match their further sections.
#[test]
fn further_allow_over_rules_screens_match_the_file() {
    let chrome: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let program: ProgramMatch = program_match(chrome, None, None, 0, false);
    let one_rule: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program.clone(),
        blocked_folder: None,
        blocking_rules: vec![BlockingRule {
            name: "Block Chrome".to_string(),
            came_with_windows: false,
        }],
    };
    assert_screen_matches_section(
        &program_change_confirmation_screen(&one_rule),
        "Allow a program a rule keeps off the internet",
    );
    let windows_rule: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program.clone(),
        blocked_folder: None,
        blocking_rules: vec![BlockingRule {
            name: "File sharing".to_string(),
            came_with_windows: true,
        }],
    };
    assert_screen_matches_section(
        &program_change_confirmation_screen(&windows_rule),
        "Allow a program a rule of Windows keeps off the internet",
    );
    let policy_names: Vec<String> = vec!["policy-block-gpo".to_string()];
    assert_screen_matches_section(
        &program_blocked_by_policy_screen(&program, policy_names.as_slice()),
        "Allow a program a policy rule keeps off the internet",
    );
    let several_policy: Vec<String> = vec!["policy-one".to_string(), "policy-two".to_string()];
    let several_text: String = rendered_block(&program_blocked_by_policy_screen(
        &program,
        several_policy.as_slice(),
    ));
    assert!(
        several_text
            .contains("Whoever manages this PC set those rules, so allowing changes nothing."),
        "text: {several_text}"
    );
    let one_folder: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Games"),
        program_count: 1,
        programs_with_own_decision: 0,
        programs_blocked_by_other_rules: 1,
        blocking_rules: vec![BlockingRule {
            name: "Block One".to_string(),
            came_with_windows: false,
        }],
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 0,
        blocked_program_path: Some(path(r"C:\Games\one.exe")),
    };
    assert_screen_matches_section(
        &folder_allow_confirmation_screen(&one_folder),
        "Allow a folder with its only program kept blocked by a rule",
    );
    let windows_folder: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Games"),
        program_count: 3,
        programs_with_own_decision: 0,
        programs_blocked_by_other_rules: 1,
        blocking_rules: vec![BlockingRule {
            name: "File sharing".to_string(),
            came_with_windows: true,
        }],
        all_blocking_rules_came_with_windows: true,
        more_blocking_rules: 0,
        blocked_program_path: Some(path(r"C:\Games\one.exe")),
    };
    assert_screen_matches_section(
        &folder_allow_confirmation_screen(&windows_folder),
        "Allow a folder with one program kept blocked by a rule of Windows",
    );
    let several_folder: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Games"),
        program_count: 3,
        programs_with_own_decision: 0,
        programs_blocked_by_other_rules: 2,
        blocking_rules: vec![
            BlockingRule {
                name: "Block One".to_string(),
                came_with_windows: false,
            },
            BlockingRule {
                name: "Block Two".to_string(),
                came_with_windows: false,
            },
        ],
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 0,
        blocked_program_path: Some(path(r"C:\Games\one.exe")),
    };
    assert_screen_matches_section(
        &folder_allow_confirmation_screen(&several_folder),
        "Allow a folder with several programs kept blocked by rules",
    );
    let all_blocked: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Games"),
        program_count: 2,
        programs_with_own_decision: 0,
        programs_blocked_by_other_rules: 2,
        blocking_rules: vec![BlockingRule {
            name: "Block One".to_string(),
            came_with_windows: false,
        }],
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 0,
        blocked_program_path: Some(path(r"C:\Games\one.exe")),
    };
    assert_screen_matches_section(
        &folder_allow_confirmation_screen(&all_blocked),
        "Allow a folder with every program kept blocked by a rule",
    );
    let more_rules: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Games"),
        program_count: 5,
        programs_with_own_decision: 0,
        programs_blocked_by_other_rules: 4,
        blocking_rules: vec![
            BlockingRule {
                name: "Block One".to_string(),
                came_with_windows: false,
            },
            BlockingRule {
                name: "Block Two".to_string(),
                came_with_windows: false,
            },
            BlockingRule {
                name: "Block Three".to_string(),
                came_with_windows: false,
            },
        ],
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 1,
        blocked_program_path: Some(path(r"C:\Games\one.exe")),
    };
    assert_screen_matches_section(
        &folder_allow_confirmation_screen(&more_rules),
        "Allow a folder with more blocking rules than it names",
    );
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 20,
        change: UndoneChange::ProgramAllowed {
            path: path(chrome),
            restored_rule_names: vec!["Block Chrome".to_string(), "Windows block".to_string()],
        },
        after: UndoAfter::EarlierDecision {
            action: Action::Block,
            expiry: Some(Expiry::Forever),
        },
    };
    assert_screen_matches_section(
        &undo_confirmation_screen(&undo, NOW),
        "Undo a program that was allowed over blocking rules",
    );
}

/// A rule for some connections that stays after an allow is named under "Done."
#[test]
fn further_note_about_a_limited_rule_matches_the_file() {
    let chrome: ProgramMatch = program_match(
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        None,
        None,
        4,
        false,
    );
    let done: Screen = done_after_program_change_screen(Action::Allow, &chrome);
    assert_screen_matches_section(
        &with_a_rule_that_blocks_some(done, &chrome, "No mail from here"),
        "A program was allowed and a rule still blocks some of its connections",
    );
}

//! Controls for the approved recording screens.
//! The recording is compared as whole text with exactly two differences:
//! the folder line now carries the full folder path,
//! and undoing a program's answer adds its full path as a line of its own.

/// What:
///     `super::fixture_support` holds the shared test builders and the fixture parsers:
///     `approved_steps`,
///     `FixtureStep`,
///     `assert_steps_match`,
///     `program_rule`,
///     `folder_rule`,
///     `port_rule`,
///     `rule_entry`,
///     `stopped_entry`,
///     `program_match`,
///     `path` and `NOW`.
/// Why:
///     These controls replay the approved recording's commands into screens
///     and compare each screen's whole text and question answer with the fixture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FixtureStep, NOW, approvedSteps, assertStepsMatch, folderRule, path, portRule,
///   programMatch, programRule, ruleEntry, stoppedEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its screen builders,
///     `Screen` and the plain input values (`StoppedList`,
///     `RulesList`,
///     `UndoConfirmation`) the approved recording drives.
/// Why:
///     The controls build every approved screen through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Section 1 compares the stopped list as whole text.
#[test]
fn approved_stopped_list_matches_the_file() {
    let cargo_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let sharex_path: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let svchost_path: &str = r"C:\Windows\System32\svchost.exe";
    let entries: Vec<StoppedEntry> = vec![
        stopped_entry(
            program_match(cargo_path, None, None, 655, false),
            Some(NOW - 120),
        ),
        stopped_entry(
            program_match(lenovo_path, None, Some("Lenovo"), 48, false),
            None,
        ),
        stopped_entry(
            program_match(sharex_path, Some("ShareX"), None, 12, false),
            None,
        ),
        stopped_entry(program_match(svchost_path, None, None, 91, true), None),
    ];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let screen: Screen = stopped_list_screen(&list, NOW);
    assert_steps_match(&[screen], &approved_steps("1"));
}

/// Section 2 compares the allow-program confirmation,
/// permission and done screens.
#[test]
fn approved_allow_program_matches_the_file() {
    let cargo_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let program: ProgramMatch = program_match(cargo_path, None, None, 655, false);
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program.clone(),
        blocked_folder: None,
        blocking_rules: Vec::new(),
    };
    let screens: Vec<Screen> = vec![
        program_change_confirmation_screen(&change),
        permission_window_screen(),
        done_after_program_change_screen(Action::Allow, &program),
    ];
    assert_steps_match(&screens, &approved_steps("2"));
}

/// Section 3 compares the open-port confirmation,
/// permission and done screens.
#[test]
fn approved_open_port_matches_the_file() {
    let java_path: &str = r"C:\Program Files\Java\bin\java.exe";
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Named {
            program: program_match(java_path, None, None, 0, false),
            services: Vec::new(),
        },
        blocking_rule: Some(BlockingRule {
            name: "Java".to_string(),
            came_with_windows: true,
        }),
        blocked_program_rule: None,
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
    };
    let screens: Vec<Screen> = vec![
        open_port_confirmation_screen(&request),
        permission_window_screen(),
        done_after_open_port_screen(crate::screen::ThisNetwork::Home),
    ];
    assert_steps_match(&screens, &approved_steps("3"));
}

/// Section 4 compares the folder-block confirmation and outcome screens.
#[test]
fn approved_block_folder_matches_the_file() {
    let request: FolderBlockRequest = FolderBlockRequest {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 266,
        programs_with_own_decision: 0,
    };
    let screens: Vec<Screen> = vec![
        folder_block_confirmation_screen(&request),
        permission_window_screen(),
        done_after_folder_change_screen(),
    ];
    let mut expected: Vec<FixtureStep> = approved_steps("4");
    let recorded_line: &str = "  Looking for programs in this folder ... 266 found.";
    let new_line: &str = r"  Looking for programs in C:\Program Files\Adobe ... 266 found.";
    let mut replaced: bool = false;
    for step in &mut expected {
        if step.text.contains(recorded_line) {
            step.text = step.text.replace(recorded_line, new_line);
            replaced = true;
        }
    }
    assert!(
        replaced,
        "the folder path difference was applied to the recording"
    );
    assert_steps_match(&screens, &expected);
}

/// Section 5 compares allowing a program inside a blocked folder and the undo screens.
#[test]
fn approved_allow_in_folder_and_undo_match_the_file() {
    let acrobat_path: &str = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let program: ProgramMatch = program_match(acrobat_path, None, None, 0, false);
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program.clone(),
        blocked_folder: Some(BlockedFolder {
            path: path(r"C:\Program Files\Adobe"),
            other_programs_blocked: 265,
        }),
        blocking_rules: Vec::new(),
    };
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 20,
        change: UndoneChange::ProgramAllowed {
            path: path(acrobat_path),
            restored_rule_names: Vec::new(),
        },
        after: UndoAfter::EarlierDecision {
            action: Action::Block,
            expiry: Some(Expiry::Forever),
        },
    };
    let screens: Vec<Screen> = vec![
        program_change_confirmation_screen(&change),
        permission_window_screen(),
        done_after_program_change_screen(Action::Allow, &program),
        undo_confirmation_screen(&undo, NOW),
        permission_window_screen(),
        done_after_undo_screen(),
    ];
    let mut expected: Vec<FixtureStep> = approved_steps("5");
    let recorded_undo: &str =
        "  20 seconds ago you allowed Acrobat.exe. It will be blocked again.\n\n";
    let new_undo: &str = "  20 seconds ago you allowed Acrobat.exe. It will be blocked again.\n  C:\\Program Files\\Adobe\\Acrobat DC\\Acrobat\\Acrobat.exe\n\n";
    let mut replaced: bool = false;
    for step in &mut expected {
        if step.text.contains(recorded_undo) {
            step.text = step.text.replace(recorded_undo, new_undo);
            replaced = true;
        }
    }
    assert!(
        replaced,
        "the undo path difference was applied to the recording"
    );
    assert_steps_match(&screens, &expected);
}

/// Section 6 compares the rules list and the hint after leaving it.
#[test]
fn approved_rules_list_and_hint_match_the_file() {
    let entries: Vec<RuleEntry> = vec![
        rule_entry(
            folder_rule(r"C:\Program Files\Adobe", Action::Block, Expiry::Forever),
            None,
            Some(FolderSummary {
                program_count: 267,
                with_own_decision: 0,
                new_today: 1,
            }),
            None,
            None,
            false,
        ),
        rule_entry(
            program_rule(
                r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
                Action::Allow,
                None,
                None,
                Expiry::Forever,
            ),
            None,
            None,
            None,
            None,
            false,
        ),
        rule_entry(
            program_rule(
                r"C:\Users\user\.local\share\junie\versions\4327.10\junie\junie.exe",
                Action::Allow,
                Some("JetBrains s.r.o."),
                None,
                Expiry::Forever,
            ),
            None,
            None,
            None,
            Some(UpdateFollowed {
                from_version: "4231.2".to_string(),
                to_version: "4327.10".to_string(),
            }),
            false,
        ),
        rule_entry(
            port_rule(25565, Action::Allow, Expiry::Forever),
            None,
            None,
            Some("java.exe"),
            None,
            false,
        ),
    ];
    let list: RulesList = RulesList {
        entries,
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    let screens: Vec<Screen> = vec![rules_list_screen(&list, NOW), rules_search_hint_screen()];
    assert_steps_match(&screens, &approved_steps("6"));
}

/// Section 7 compares choosing and deleting one of two same-named rules.
#[test]
fn approved_two_same_named_rules_and_delete_match_the_file() {
    let home_rule: RuleChoice = RuleChoice {
        action: Action::Allow,
        direction: Direction::Incoming,
        networks: Networks {
            domain: false,
            private: true,
            public: false,
        },
        address: Some("LocalSubnet".to_string()),
        local_port: Some(445),
        remote_port: None,
        program_path: None,
        came_with_windows: true,
    };
    let public_rule: RuleChoice = RuleChoice {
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
    };
    let list: RuleChoiceList = RuleChoiceList {
        name: "File sharing".to_string(),
        choices: vec![home_rule, public_rule.clone()],
        left_alone_reasons: Vec::new(),
        folders_left_alone: Vec::new(),
    };
    let deletion: RuleDeletion = RuleDeletion {
        rule: public_rule,
        home_still_reaches: true,
        other_visitors_rule: None,
        other_allows_program: None,
        other_blocks_program: None,
        windows_allows_programs_out: Some(false),
    };
    let screens: Vec<Screen> = vec![
        rule_choices_screen(&list),
        rule_action_screen(),
        delete_rule_confirmation_screen(&deletion),
        permission_window_screen(),
        done_after_rule_delete_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("7"));
}

/// Section 8 compares no match,
/// a mistyped command and undo after one minute.
#[test]
fn approved_lookup_problems_and_late_undo_match_the_file() {
    let screens: Vec<Screen> = vec![
        no_match_screen("blender"),
        unknown_command_screen("alow", "wfwc allow 2"),
        undo_too_late_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("8"));
}

//! Controls for the added accepted screens and the rule-change choices.

/// What:
///     `super::fixture_support` holds the shared test builders and fixture parsers:
///     `rule_entry`,
///     `program_rule`,
///     `folder_rule`,
///     `path`,
///     `program_match`,
///     `further_section`,
///     `rendered`,
///     `rendered_block` and `assert_screen_matches_section`.
/// Why:
///     These controls build the added rule-change and confirmation screens
///     and compare their whole rendered text with the further-screens fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertScreenMatchesSection, folderRule, furtherSection, path, programMatch,
///   programRule, rendered, renderedBlock, ruleEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `Screen` value and every `RuleChoice`,
///     `RuleChangeConfirmation` and change-confirmation builder under control here.
/// Why:
///     The controls call `own_rule_change_screen`,
///     `rule_change_confirmation_screen`,
///     `undo_confirmation_screen` and the rest through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Builds the public `File sharing` rule used by the change screens.
fn file_sharing_public() -> RuleChoice {
    return RuleChoice {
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
}

/// Builds the home-network `File sharing` rule a change confirmation shows.
fn file_sharing_home() -> RuleChoice {
    return RuleChoice {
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
}

/// Compares the first lines of a screen with a further fixture section.
fn assert_fragment_lines(
    screen: &Screen,
    section_name: &str,
    line_count: usize,
) {
    let expected: String = further_section(section_name);
    let rendered_text: String = rendered_block(screen);
    let mut lines: Vec<&str> = Vec::new();
    for (index, line) in rendered_text.split('\n').enumerate() {
        if index < line_count {
            lines.push(line);
        }
    }
    assert_eq!(
        lines.join("\n"),
        expected,
        "fragment matches further section {section_name}"
    );
}

/// The folder path line and the folder allow and empty-folder screens match the file.
#[test]
fn added_folder_screens_match_the_file() {
    let adobe_block: FolderBlockRequest = FolderBlockRequest {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 266,
        programs_with_own_decision: 0,
    };
    assert_fragment_lines(
        &folder_block_confirmation_screen(&adobe_block),
        "Block a folder (replaces the first line of the approved screen, so the path is always there)",
        1,
    );
    let rustup_allow: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Users\user\.rustup"),
        program_count: 31,
        programs_with_own_decision: 0,
        programs_blocked_by_other_rules: 0,
        blocking_rules: Vec::new(),
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 0,
        blocked_program_path: None,
    };
    assert_screen_matches_section(
        &folder_allow_confirmation_screen(&rustup_allow),
        "Allow a folder",
    );
    let empty_block: FolderBlockRequest = FolderBlockRequest {
        path: path(r"C:\Games\Empty"),
        program_count: 0,
        programs_with_own_decision: 0,
    };
    assert_screen_matches_section(
        &folder_block_confirmation_screen(&empty_block),
        "A folder without programs",
    );
}

/// The undo path line,
/// block-program lines and empty-list number screen match the file.
#[test]
fn added_lookup_and_program_screens_match_the_file() {
    let acrobat_path: &str = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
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
    assert_fragment_lines(
        &undo_confirmation_screen(&undo, NOW),
        "Undo a program's answer (the path is a line of its own, after the approved line)",
        2,
    );
    let sharex_path: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let block_change: ProgramChange = ProgramChange {
        action: Action::Block,
        program: program_match(sharex_path, Some("ShareX"), None, 0, false),
        blocked_folder: None,
        blocking_rules: Vec::new(),
    };
    let block_screen: Screen = program_change_confirmation_screen(&block_change);
    assert_fragment_lines(&block_screen, "Block a program", 2);
    assert!(
        block_screen.question.is_some(),
        "the block-program question follows the shared confirmation tail"
    );
    assert_screen_matches_section(
        &number_not_in_list_screen("3", 0),
        "A number, but no list was shown yet",
    );
}

/// The change-rule menu and fixed duration and audience screens match the file.
#[test]
fn added_rule_change_choices_match_the_file() {
    let own_change: OwnRuleChange = OwnRuleChange {
        rule: folder_rule(r"C:\Program Files\Adobe", Action::Block, Expiry::Forever),
    };
    assert_screen_matches_section(
        &own_rule_change_screen(&own_change, NOW),
        "Change one of your own rules, after c",
    );
    assert_screen_matches_section(&change_expiry_screen(), "Change how long an answer lasts");
    let other_change: OtherRuleChange = OtherRuleChange {
        name: "File sharing".to_string(),
        rule: file_sharing_public(),
    };
    assert_screen_matches_section(
        &other_rule_change_screen(&other_change),
        "Change a rule that came with Windows or another program, after c",
    );
    assert_screen_matches_section(&change_port_screen(), "Change the port");
    assert_screen_matches_section(&change_audience_screen(), "Change who it is for");
}

/// The confirmation before a rule change and the managed-rule refusal match the file.
#[test]
fn added_rule_change_confirmation_and_managed_refusal_match_the_file() {
    let confirmation: RuleChangeConfirmation = RuleChangeConfirmation {
        name: "File sharing".to_string(),
        old: file_sharing_public(),
        new: file_sharing_home(),
    };
    assert_screen_matches_section(
        &rule_change_confirmation_screen(&confirmation),
        "The question before any of these changes is made",
    );
    assert_screen_matches_section(
        &managed_rule_screen("Company VPN"),
        "A rule that cannot be changed here",
    );
}

/// Undoing a changed rule names what the rule did and says it goes back.
#[test]
fn undo_confirmation_of_a_changed_rule_names_it() {
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 10,
        change: UndoneChange::RuleChanged {
            name: Some("File sharing".to_string()),
            rule: file_sharing_public(),
        },
        after: UndoAfter::NotRecorded,
    };
    let screen: Screen = undo_confirmation_screen(&undo, NOW);
    let rendered: String = rendered_block(&screen);
    assert!(rendered.contains("you changed the rule \"File sharing\""));
    assert!(rendered.contains("public network"));
    assert!(rendered.contains("port 445"), "output: {rendered}");
    assert!(rendered.contains("\"File sharing\""), "output: {rendered}");
    assert!(rendered.contains("Type y"));
}

/// A rule with a protocol but no ports offers no change-port choice and no port clause.
#[test]
fn protocol_without_ports_has_no_change_port_option() {
    let mut no_port_rule: RuleChoice = file_sharing_public();
    no_port_rule.local_port = None;
    no_port_rule.remote_port = None;
    let change: OtherRuleChange = OtherRuleChange {
        name: "File sharing".to_string(),
        rule: no_port_rule.clone(),
    };
    let screen: Screen = other_rule_change_screen(&change);
    let expected: String = [
        "  \"File sharing\" lets in any public network.",
        "",
        "    1  block it instead",
        "    2  change who it is for",
        "",
        "  Type a number, or press Enter to leave: ",
    ]
    .join("\n");
    assert_eq!(rendered_block(&screen), expected);
    let rendered_text: String = rendered(&screen);
    assert!(
        !rendered_text.contains("change the port"),
        "a protocol without ports has no change-the-port option"
    );

    let confirmation: RuleChangeConfirmation = RuleChangeConfirmation {
        name: "File sharing".to_string(),
        old: no_port_rule.clone(),
        new: no_port_rule,
    };
    let confirmation_text: String = rendered(&rule_change_confirmation_screen(&confirmation));
    assert!(
        !confirmation_text.contains(" on port "),
        "a rule with no port has no port clause in its confirmation"
    );
}

/// A lasting answer in the rules list shows no duration at all.
#[test]
fn lasting_answer_in_rules_list_shows_no_duration() {
    let entries: Vec<RuleEntry> = vec![rule_entry(
        program_rule(
            r"C:\Games\cargo.exe",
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
    )];
    let list: RulesList = RulesList {
        entries,
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    let text: String = rendered_block(&rules_list_screen(&list, NOW));
    let expected: String = [
        "  What you decided:",
        "",
        "    1  allowed   cargo.exe",
        "                 C:\\Games\\cargo.exe",
        "",
        "  To find one in the list:  wfwc rules <words from its path>",
        "",
        "  Type a number to change or delete one, or press Enter to leave: ",
    ]
    .join("\n");
    assert_eq!(text, expected);
    assert!(!text.contains("until you change it"));
}

/// Folder confirmations state counts of programs keeping their own decisions.
#[test]
fn folder_confirmations_count_programs_with_own_decisions() {
    let block: FolderBlockRequest = FolderBlockRequest {
        path: path(r"C:\Apps"),
        program_count: 3,
        programs_with_own_decision: 2,
    };
    let block_words: String = rendered_block(&folder_block_confirmation_screen(&block))
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    assert!(block_words.contains(
        "2 of them keep what you decided about them. The rest will be stopped from using the internet."
    ));
    let all: FolderBlockRequest = FolderBlockRequest {
        path: path(r"C:\Apps"),
        program_count: 1,
        programs_with_own_decision: 1,
    };
    assert!(rendered_block(&folder_block_confirmation_screen(&all))
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
        .contains("1 of them keeps what you decided about it. None of them follows this folder decision."));
    let allow: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Apps"),
        program_count: 3,
        programs_with_own_decision: 1,
        programs_blocked_by_other_rules: 0,
        blocking_rules: Vec::new(),
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 0,
        blocked_program_path: None,
    };
    let allow_words: String = rendered_block(&folder_allow_confirmation_screen(&allow))
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    assert!(
        allow_words
            .contains("1 of them keeps what you decided about it. The rest can use the internet.")
    );
    let all_allow: FolderAllowRequest = FolderAllowRequest {
        path: path(r"C:\Apps"),
        program_count: 1,
        programs_with_own_decision: 1,
        programs_blocked_by_other_rules: 0,
        blocking_rules: Vec::new(),
        all_blocking_rules_came_with_windows: false,
        more_blocking_rules: 0,
        blocked_program_path: None,
    };
    assert!(rendered_block(&folder_allow_confirmation_screen(&all_allow))
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
        .contains("1 of them keeps what you decided about it. None of them follows this folder decision."));
}

/// Opening a port names another rule that also lets visitors in.
#[test]
fn open_port_names_other_rule_letting_visitors_in() {
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Nothing,
        blocking_rule: None,
        blocked_program_rule: None,
        other_rule_letting_visitors_in: Some("Java".to_string()),
        this_network: crate::screen::ThisNetwork::Home,
    };
    let words: String = rendered_block(&open_port_confirmation_screen(&request))
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    assert!(words.contains("The rule \"Java\" also lets visitors in on port 25565."));
}

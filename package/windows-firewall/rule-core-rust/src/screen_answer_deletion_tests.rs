//! Controls for forgetting one of the person's own answers.

/// What:
///     `super::fixture_support` holds the shared test builders:
///     `path`,
///     `rendered_block` and `assert_wrapped_screen_matches_section`.
/// Why:
///     Each control builds one own-answer deletion screen and compares
///     its rendered words with a further-screens fixture section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertWrappedScreenMatchesSection, path, renderedBlock } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `OwnAnswerDeletion` value and the `delete_own_answer_confirmation_screen` builder under control here.
/// Why:
///     The controls build the deletion screen through the same module a command uses
///     and compare its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// The five added deletion screens match their further fixture sections as whole text.
#[test]
fn added_own_answer_deletion_screens_match_the_file() {
    let cargo_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let acrobat_path: &str = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let stopped_program: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(cargo_path),
        programs_without_answer_may_use_internet: Some(false),
        wider_folder_action: None,
        deciding_rule: None,
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&stopped_program),
        "Delete your own answer for a program (programs without an answer are stopped on this PC)",
    );
    let default_allow_program: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(cargo_path),
        programs_without_answer_may_use_internet: Some(true),
        wider_folder_action: None,
        deciding_rule: None,
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&default_allow_program),
        "The same, where programs without an answer may use the internet",
    );
    let folder: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 267,
        programs_without_answer_may_use_internet: Some(false),
        programs_with_own_decision: 0,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&folder),
        "Delete your own answer for a folder",
    );
    let port: OwnAnswerDeletion = OwnAnswerDeletion::Port {
        port: 25565,
        other_rule_name: None,
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&port),
        "Delete your own answer for a port",
    );
    let wider: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(acrobat_path),
        programs_without_answer_may_use_internet: Some(false),
        wider_folder_action: Some(Action::Block),
        deciding_rule: None,
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&wider),
        "Delete an answer when a wider one takes over",
    );
    let one_stopped: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 1,
        programs_without_answer_may_use_internet: Some(false),
        programs_with_own_decision: 0,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&one_stopped),
        "Delete your own answer for a folder with one program (programs without an answer are stopped on this PC)",
    );
    let one_allowed: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 1,
        programs_without_answer_may_use_internet: Some(true),
        programs_with_own_decision: 0,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&one_allowed),
        "Delete your own answer for a folder with one program (programs without an answer may use the internet)",
    );
}

/// Deleting an own program or folder names a rule of Windows that still decides about it.
#[test]
fn deletion_names_rule_of_windows_deciding_afterward() {
    let blocked: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(r"C:\trial-allow\win2.exe"),
        programs_without_answer_may_use_internet: Some(true),
        wider_folder_action: None,
        deciding_rule: Some(OtherRuleDecision {
            rule_name: "trial-win-block".to_string(),
            action: Action::Block,
        }),
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&blocked),
        "Delete your own answer for a program when a rule of Windows still blocks it",
    );
    let allowed: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(r"C:\Games\cargo.exe"),
        programs_without_answer_may_use_internet: Some(false),
        wider_folder_action: None,
        deciding_rule: Some(OtherRuleDecision {
            rule_name: "trial-win-allow".to_string(),
            action: Action::Allow,
        }),
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&allowed),
        "Delete your own answer for a program when a rule of Windows still lets it out",
    );
    let folder: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 2,
        programs_without_answer_may_use_internet: Some(true),
        programs_with_own_decision: 0,
        other_rule_decisions: vec![OtherRuleProgramDecision {
            path: path(r"C:\Program Files\Adobe\Acrobat.exe"),
            rule_name: "trial-win-block".to_string(),
            action: Action::Block,
        }],
        other_rules_read_failed: false,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&folder),
        "Delete your own answer for a folder when a rule of Windows decides about a program in it",
    );
    let folder_without_other_rule: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 2,
        programs_without_answer_may_use_internet: Some(true),
        programs_with_own_decision: 0,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    let plain_text: String = rendered_block(&delete_own_answer_confirmation_screen(
        &folder_without_other_rule,
    ))
    .split_whitespace()
    .collect::<Vec<&str>>()
    .join(" ");
    assert!(plain_text.contains(
        "This forgets what you decided about C:\\Program Files\\Adobe and the 2 programs in it. They can use the internet, like any program you did not decide on."
    ));
    let folder_allowed: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 1,
        programs_without_answer_may_use_internet: Some(false),
        programs_with_own_decision: 0,
        other_rule_decisions: vec![OtherRuleProgramDecision {
            path: path(r"C:\Program Files\Adobe\Acrobat.exe"),
            rule_name: "trial-win-allow".to_string(),
            action: Action::Allow,
        }],
        other_rules_read_failed: false,
    };
    let allowed_text: String =
        rendered_block(&delete_own_answer_confirmation_screen(&folder_allowed))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
    assert!(
        allowed_text.contains("The rule \"trial-win-allow\" lets Acrobat.exe use the internet.")
    );
    let unread_program: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(r"C:\Games\cargo.exe"),
        programs_without_answer_may_use_internet: Some(true),
        wider_folder_action: None,
        deciding_rule: None,
        other_rules_read_failed: true,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&unread_program),
        "Delete your own answer for a program when other rules could not be read",
    );
    let unread_folder: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 2,
        programs_without_answer_may_use_internet: Some(true),
        programs_with_own_decision: 0,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: true,
    };
    assert_wrapped_screen_matches_section(
        &delete_own_answer_confirmation_screen(&unread_folder),
        "Delete your own answer for a folder when other rules could not be read",
    );
}

/// A folder on a PC where programs without an answer may use the internet says so.
#[test]
fn folder_deletion_uses_the_second_wording_where_unanswered_programs_may_use_the_internet() {
    let folder: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Program Files\Adobe"),
        program_count: 267,
        programs_without_answer_may_use_internet: Some(true),
        programs_with_own_decision: 0,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    let expected: String = [
        "  This forgets what you decided about C:\\Program Files\\Adobe and the 267 programs in it.",
        "  They can use the internet, like any program you did not decide on.",
        "",
        "  Type y to do it, or press Enter to leave it: ",
    ]
    .join("\n");
    assert_eq!(
        rendered_block(&delete_own_answer_confirmation_screen(&folder)),
        expected
    );
}

/// A wider folder allow is also named as the answer that decides again.
#[test]
fn wider_folder_allow_says_allowed_again() {
    let wider: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"),
        programs_without_answer_may_use_internet: Some(false),
        wider_folder_action: Some(Action::Allow),
        deciding_rule: None,
        other_rules_read_failed: false,
    };
    let expected: String = [
        "  This forgets what you decided about Acrobat.exe. What you decided about its folder",
        "  counts again: allowed.",
        "  C:\\Program Files\\Adobe\\Acrobat DC\\Acrobat\\Acrobat.exe",
        "",
        "  Type y to do it, or press Enter to leave it: ",
    ]
    .join("\n");
    assert_eq!(
        rendered_block(&delete_own_answer_confirmation_screen(&wider)),
        expected
    );
}

/// Unknown Windows defaults and folder programs with own decisions have their own sentences.
#[test]
fn deletion_covers_unknown_default_and_own_decisions_in_folder() {
    let unknown_program: OwnAnswerDeletion = OwnAnswerDeletion::Program {
        path: path(r"C:\Apps\cargo.exe"),
        programs_without_answer_may_use_internet: None,
        wider_folder_action: None,
        deciding_rule: None,
        other_rules_read_failed: false,
    };
    let unknown_program_text: String =
        rendered_block(&delete_own_answer_confirmation_screen(&unknown_program))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
    assert!(unknown_program_text.contains("What Windows does with it then could not be read."));
    let mixed_stopped: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 2,
        programs_without_answer_may_use_internet: Some(false),
        programs_with_own_decision: 1,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    let stopped_text: String =
        rendered_block(&delete_own_answer_confirmation_screen(&mixed_stopped))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
    assert!(stopped_text.contains(
        "1 program keeps what you decided about it. The other program will be stopped again until you decide."
    ));
    let all_own: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 2,
        programs_without_answer_may_use_internet: Some(true),
        programs_with_own_decision: 2,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    let own_text: String = rendered_block(&delete_own_answer_confirmation_screen(&all_own))
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    assert!(own_text.contains(
        "2 programs keep what you decided about them. None of them follows this folder decision."
    ));
    let mixed_unknown: OwnAnswerDeletion = OwnAnswerDeletion::Folder {
        path: path(r"C:\Apps"),
        program_count: 3,
        programs_without_answer_may_use_internet: None,
        programs_with_own_decision: 1,
        other_rule_decisions: Vec::new(),
        other_rules_read_failed: false,
    };
    let unknown_text: String =
        rendered_block(&delete_own_answer_confirmation_screen(&mixed_unknown))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
    assert!(unknown_text.contains("What Windows does with them then could not be read."));
    let port_other: OwnAnswerDeletion = OwnAnswerDeletion::Port {
        port: 25565,
        other_rule_name: Some("Java".to_string()),
        other_rules_read_failed: false,
    };
    let port_other_text: String =
        rendered_block(&delete_own_answer_confirmation_screen(&port_other))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
    assert!(port_other_text.contains("The rule \"Java\" still lets them in."));
    let port_unknown: OwnAnswerDeletion = OwnAnswerDeletion::Port {
        port: 25565,
        other_rule_name: None,
        other_rules_read_failed: true,
    };
    let port_unknown_text: String =
        rendered_block(&delete_own_answer_confirmation_screen(&port_unknown))
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
    assert!(port_unknown_text.contains("What else lets visitors in could not be read."));
}

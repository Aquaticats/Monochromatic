//! Controls for putting the person's own answers first and grouping answers nobody gave.

/// What:
///     `super::fixture_support` holds the shared test builders and comparison helpers:
///     `assert_screen_matches_section`,
///     `program_rule`,
///     `folder_rule`,
///     `rule_entry`,
///     `rendered_block` and `NOW`.
/// Why:
///     These controls build rules lists with own and unanswered answers
///     and compare their whole text with further-screens fixture sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOW, assertScreenMatchesSection, folderRule, programRule, renderedBlock,
///   ruleEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `RuleEntry`,
///     `FolderSummary`,
///     `RulesList`,
///     `StatusNotices` and `Screen` values and the `rules_list_screen` builder under control.
/// Why:
///     The controls build the rules list through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Builds the cargo rule the accepted rules list uses.
fn cargo_own() -> RuleEntry {
    return rule_entry(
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
    );
}

/// Builds the Adobe folder rule the accepted rules list uses.
fn adobe_own() -> RuleEntry {
    return rule_entry(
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
    );
}

/// Builds one program answer nobody gave until it ends with the PC restart.
fn unanswered(app: &str) -> RuleEntry {
    let path_text: String = format!(r"C:\wfwc-build8\{app}");
    return rule_entry(
        program_rule(
            path_text.as_str(),
            Action::Block,
            None,
            None,
            Expiry::UntilRestart {
                boot_id: 7,
            },
        ),
        None,
        None,
        None,
        None,
        true,
    );
}

/// Own answers come first and unanswered answers sit in a compact group with one sentence.
#[test]
fn rules_list_puts_own_first_and_groups_unanswered_matches_the_file() {
    let entries: Vec<RuleEntry> = vec![
        unanswered("app8.exe"),
        adobe_own(),
        unanswered("app9.exe"),
        cargo_own(),
        unanswered("app10.exe"),
    ];
    let list: RulesList = RulesList {
        entries,
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    let screen: Screen = rules_list_screen(&list, NOW);
    assert_screen_matches_section(
        &screen,
        "wfwc rules with own answers and programs nobody answered about (3 unanswered)",
    );
    let text: String = rendered_block(&screen);
    assert_eq!(
        text.matches("until the PC restarts").count(),
        1,
        "one sentence carries the restart wording"
    );
    assert!(
        !text.contains("nobody answered"),
        "the group sentence replaces the per-entry note"
    );
    for app in ["app8.exe", "app9.exe", "app10.exe"] {
        let full_path: String = format!(r"C:\wfwc-build8\{app}");
        assert!(
            text.contains(full_path.as_str()),
            "full path stays readable"
        );
    }
}

/// Forty unanswered answers show five and name how many remain reachable by words.
#[test]
fn rules_list_caps_forty_unanswered_and_names_the_rest_matches_the_file() {
    let mut entries: Vec<RuleEntry> = vec![adobe_own(), cargo_own()];
    for index in 1..=40usize {
        let app: String = format!("app{index}.exe");
        entries.push(unanswered(app.as_str()));
    }
    let list: RulesList = RulesList {
        entries,
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    let screen: Screen = rules_list_screen(&list, NOW);
    assert_screen_matches_section(
        &screen,
        "wfwc rules with forty programs nobody answered about",
    );
    let text: String = rendered_block(&screen);
    assert!(text.contains("35 older ones are blocked the same way."));
    assert!(
        !text.contains("app35.exe"),
        "hidden entries stay off the screen"
    );
    assert!(text.ends_with("Type a number to change or delete one, or press Enter to leave: "));
    assert!(
        text.lines().count() < 30,
        "the screen stays one terminal tall"
    );
}

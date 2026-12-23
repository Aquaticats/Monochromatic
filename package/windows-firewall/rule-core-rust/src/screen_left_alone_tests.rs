//! Controls for the screens about rules and folders this wfwc left as they were.

/// What:
///     `super::fixture_support` holds the shared test builders and comparison helpers:
///     `assert_screen_matches_section`,
///     `program_rule`,
///     `rule_entry`,
///     `path`,
///     `rendered`,
///     `rendered_block` and `NOW`.
/// Why:
///     These controls build left-alone screens and compare their whole text with further-screens fixture sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOW, assertScreenMatchesSection, path, programRule, rendered, renderedBlock,
///   ruleEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `LeftAloneFolder`,
///     `LeftAloneList`,
///     `RuleChoiceList` values and `left_alone_screen` / `left_alone_none_screen` builders.
/// Why:
///     The controls build every left-alone screen through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;
/// What:
///     `crate::left_alone::{ LeftAloneReason, person_reason }` are the reason kinds and cause sentences under test.
/// Why:
///     The tests compare the fixture screens and prove every raw inside word becomes a person sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneReason, personReason } from '../left_alone.ts';
/// ```
use crate::left_alone::{
    LeftAloneReason,
    person_reason,
};

/// Builds one rule choice for a blocked program at a full path.
fn kept_choice(program: &str) -> RuleChoice {
    return RuleChoice {
        action: Action::Block,
        direction: Direction::Outgoing,
        networks: Networks::ALL,
        address: None,
        local_port: None,
        remote_port: None,
        program_path: Some(path(program)),
        came_with_windows: false,
    };
}

/// Builds one left-alone row for a blocked program and a reason.
fn kept_row(
    program: &str,
    reason: LeftAloneReason,
) -> LeftAloneRuleRow {
    return LeftAloneRuleRow {
        choice: kept_choice(program),
        reason,
    };
}

/// The rules list with and without own answers matches its fixture sections.
#[test]
fn rules_list_left_alone_summary_matches_the_file() {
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
        left_alone_count: 3,
    };
    assert_screen_matches_section(
        &rules_list_screen(&list, NOW),
        "wfwc rules, with rules and folders left alone",
    );
    let empty: RulesList = RulesList {
        entries: Vec::new(),
        notices: StatusNotices::all_good(),
        left_alone_count: 2,
    };
    assert_screen_matches_section(
        &rules_list_screen(&empty, NOW),
        "wfwc rules, nothing decided yet, with rules left alone",
    );
    let apart: RulesList = RulesList {
        entries: list.entries.clone(),
        notices: StatusNotices::all_good(),
        left_alone_count: 156,
    };
    assert_screen_matches_section(
        &rules_list_screen_with_left_alone(&apart, NOW, 3, 153),
        "wfwc rules, folders and rules counted apart",
    );
    let empty_apart: RulesList = RulesList {
        entries: Vec::new(),
        notices: StatusNotices::all_good(),
        left_alone_count: 2,
    };
    assert_screen_matches_section(
        &rules_list_screen_with_left_alone(&empty_apart, NOW, 1, 1),
        "wfwc rules, nothing decided yet, folders and rules counted apart",
    );
}

/// A kept rule choice and matching kept folder match the fixture section.
#[test]
fn rule_choice_with_left_alone_rule_and_folder_matches_the_file() {
    let list: RuleChoiceList = RuleChoiceList {
        name: String::new(),
        choices: vec![kept_choice(r"C:\Tools\old.exe")],
        left_alone_reasons: vec![Some(LeftAloneReason::ServiceTied)],
        folders_left_alone: vec![LeftAloneFolder {
            path: path(r"C:\Old\Folder"),
            reason: LeftAloneReason::FolderExceptions,
        }],
    };
    assert_screen_matches_section(
        &rule_choices_screen(&list),
        "wfwc rules, a rule left alone by the older wfwc",
    );
}

/// Searching only a kept folder shows the folder and its reason.
#[test]
fn folder_only_search_matches_the_file() {
    let list: RuleChoiceList = RuleChoiceList {
        name: String::new(),
        choices: Vec::new(),
        left_alone_reasons: Vec::new(),
        folders_left_alone: vec![LeftAloneFolder {
            path: path(r"C:\Old\Folder"),
            reason: LeftAloneReason::FolderExceptions,
        }],
    };
    assert_screen_matches_section(
        &rule_choices_screen(&list),
        "wfwc rules, a folder left alone by the older wfwc",
    );
}

/// Several reasons each stand once as the heading of the rules they apply to.
#[test]
fn full_left_alone_list_matches_the_file() {
    let list: LeftAloneList = LeftAloneList {
        rules: vec![
            kept_row(r"C:\Tools\old.exe", LeftAloneReason::ServiceTied),
            kept_row(r"C:\Tools\older.exe", LeftAloneReason::ServiceTied),
            kept_row(r"C:\Tools\net.exe", LeftAloneReason::SomeNetworks),
        ],
        folders: vec![LeftAloneFolder {
            path: path(r"C:\Old\Folder"),
            reason: LeftAloneReason::FolderExceptions,
        }],
    };
    assert_screen_matches_section(
        &left_alone_screen(&list),
        "wfwc rules left alone, all kept things",
    );
    let reasons_only: LeftAloneList = LeftAloneList {
        rules: vec![
            kept_row(r"C:\Tools\old.exe", LeftAloneReason::ServiceTied),
            kept_row(r"C:\Tools\older.exe", LeftAloneReason::ServiceTied),
            kept_row(r"C:\Tools\net.exe", LeftAloneReason::SomeNetworks),
        ],
        folders: Vec::new(),
    };
    assert_screen_matches_section(
        &left_alone_screen(&reasons_only),
        "wfwc rules left alone, several reasons",
    );
}

/// About 150 rules keep the screen usable,
/// count the hidden ones and keep the question in sight.
#[test]
fn about_150_left_alone_rules_match_the_file() {
    let mut rules: Vec<LeftAloneRuleRow> = Vec::new();
    for number in 1..=150 {
        rules.push(kept_row(
            format!(r"C:\Tools\old{number}.exe").as_str(),
            LeftAloneReason::ServiceTied,
        ));
    }
    let list: LeftAloneList = LeftAloneList {
        rules,
        folders: Vec::new(),
    };
    assert_screen_matches_section(
        &left_alone_screen(&list),
        "wfwc rules left alone, about 150 rules",
    );
}

/// Folders only show their commands with the full path and no question.
#[test]
fn folders_only_left_alone_list_matches_the_file() {
    let list: LeftAloneList = LeftAloneList {
        rules: Vec::new(),
        folders: vec![LeftAloneFolder {
            path: path(r"C:\Old\Folder"),
            reason: LeftAloneReason::FolderExceptions,
        }],
    };
    assert_screen_matches_section(
        &left_alone_screen(&list),
        "wfwc rules left alone, folders only",
    );
}

/// A saved rule without a usable Windows name is shown only by what it does.
#[test]
fn rule_change_without_a_name_shows_only_what_it_does() {
    let change: OtherRuleChange = OtherRuleChange {
        name: String::new(),
        rule: kept_choice(r"C:\Tools\old.exe"),
    };
    let rendered: String = rendered_block(&other_rule_change_screen(&change));
    assert!(
        rendered.contains("  old.exe is kept off the internet.\n"),
        "rendered: {rendered}"
    );
    assert!(!rendered.contains("\"\""), "rendered: {rendered}");
}

/// Nothing left alone says so instead of saying no rule matches the words.
#[test]
fn nothing_left_alone_screen_matches_the_file() {
    assert_screen_matches_section(
        &left_alone_none_screen(),
        "wfwc rules left alone, nothing left alone",
    );
}

/// Every reason says a plain cause sentence and never repeats inside or old wording.
#[test]
fn every_reason_has_a_person_sentence_without_inside_words() {
    let reasons: Vec<LeftAloneReason> = Vec::from([
        LeftAloneReason::ServiceTied,
        LeftAloneReason::SwitchedOff,
        LeftAloneReason::SomeNetworks,
        LeftAloneReason::IncomingOnly,
        LeftAloneReason::Unexpressible,
        LeftAloneReason::NotSingleProgram,
        LeftAloneReason::NotCovered,
        LeftAloneReason::ChangedInWindows,
        LeftAloneReason::OrphanFolder,
        LeftAloneReason::ConflictingDecisions,
        LeftAloneReason::UnreadableName,
        LeftAloneReason::UnreadableDescription,
        LeftAloneReason::FolderSwitchedOff,
        LeftAloneReason::FolderExceptions,
        LeftAloneReason::FolderDepthLimit,
        LeftAloneReason::FolderTopOnly,
        LeftAloneReason::FolderOtherFiles,
        LeftAloneReason::FolderSomeNetworks,
        LeftAloneReason::FolderIncomingOnly,
        LeftAloneReason::FolderNoDirection,
        LeftAloneReason::FolderDuplicate,
        LeftAloneReason::FolderNoId,
        LeftAloneReason::Unknown,
    ]);
    for reason in reasons {
        let sentence: &str = person_reason(reason);
        assert!(
            !sentence.trim().is_empty(),
            "reason {reason:?} has a sentence"
        );
        assert!(
            !sentence.contains('\n'),
            "reason {reason:?} stays on one line"
        );
        assert!(
            !sentence.ends_with('.'),
            "whoever shows reason {reason:?} adds the full stop: {sentence}"
        );
        for inside in [
            "orphan-watch",
            "incoming-only",
            "unexpressible",
            "watch_id",
            "answers",
            "could not read its name",
            "_",
        ] {
            assert!(
                !sentence.contains(inside),
                "reason {reason:?} does not show inside word {inside}: {sentence}"
            );
        }
    }
}

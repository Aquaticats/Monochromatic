//! Controls for the screens about rules and folders the take-over left alone.

/// Builders and fixture parsers shared by the screen test files.
use super::fixture_support::*;
/// Everything visible through the screen module.
use super::*;
/// What:
///     `crate::left_alone::{ LeftAloneReason, person_reason }` are the reason kinds and sentences under test.
/// Why:
///     The tests compare the fixture screens and also prove every raw inside word becomes a person sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneReason, personReason } from '../left_alone.ts';
/// ```
use crate::left_alone::{
    LeftAloneReason,
    person_reason,
};

/// Builds one rule choice for a program rule that was left alone.
fn kept_program_choice() -> RuleChoice {
    return RuleChoice {
        action: Action::Block,
        direction: Direction::Outgoing,
        networks: Networks::ALL,
        address: None,
        local_port: None,
        remote_port: None,
        program_path: Some(path(r"C:\Tools\old.exe")),
        came_with_windows: false,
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
}

/// A kept rule choice and matching kept folder match the fixture section.
#[test]
fn rule_choice_with_left_alone_rule_and_folder_matches_the_file() {
    let list: RuleChoiceList = RuleChoiceList {
        name: "wfwc bbbb old.exe".to_string(),
        choices: vec![kept_program_choice()],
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

/// The full left-alone list matches the fixture section.
#[test]
fn full_left_alone_list_matches_the_file() {
    let list: LeftAloneList = LeftAloneList {
        rules: vec![LeftAloneRuleRow {
            name: "wfwc bbbb old.exe".to_string(),
            program: r"C:\Tools\old.exe".to_string(),
            reason: LeftAloneReason::ServiceTied,
        }],
        folders: vec![LeftAloneFolder {
            path: path(r"C:\Old\Folder"),
            reason: LeftAloneReason::FolderExceptions,
        }],
    };
    assert_screen_matches_section(
        &left_alone_screen(&list),
        "wfwc rules left alone, all kept things",
    );
}

/// Every reason says a plain sentence and never repeats the report's inside wording.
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
        for inside in [
            "orphan-watch",
            "incoming-only",
            "unexpressible",
            "_",
            "watch_id",
        ] {
            assert!(
                !sentence.contains(inside),
                "reason {reason:?} does not show inside word {inside}: {sentence}"
            );
        }
    }
}

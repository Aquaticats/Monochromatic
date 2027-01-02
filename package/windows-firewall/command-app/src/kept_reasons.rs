//! What:
//!     Matching the service's left-alone report values against the rules Windows has now.
//! Why:
//!     A changed or deleted rule must show no old reason,
//!     and a rule with the same name for another program must never get one;
//!     only this module decides that match.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTakeoverKept(env: Environment): TakeoverKeptView;
//! export function keptReasonFor(rule: OtherRule, kept: TakeoverKeptView): LeftAloneReason | undefined;
//! export function leftAloneCount(current: OtherRule[], kept: TakeoverKeptView): number;
//! export function leftAloneList(current: OtherRule[], kept: TakeoverKeptView): LeftAloneList;
//! ```

/// What:
///     `crate::environment::{ Environment, ReadAnswer }` read the service's report reply.
/// Why:
///     The report stays private to the service and the command reads it only over the read pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::rule_shapes::rule_choice_from_other` describes a Windows rule for the screen.
/// Why:
///     A rule left alone is shown by what it does and its full program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::rule_choice_from_other;
/// What:
///     `wfwc_rule_core::WindowsPath` compares Windows program paths without regard to letter case.
/// Why:
///     A legacy report entry has only the program path and must still match the same program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::left_alone::{ LEFT_ALONE_SEARCH_WORDS, LeftAloneReason }`
///     name the search phrase and the plain reason kind.
/// Why:
///     The all-at-once search and the reported reasons share one source of truth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEFT_ALONE_SEARCH_WORDS, LeftAloneReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::left_alone::{
    LEFT_ALONE_SEARCH_WORDS,
    LeftAloneReason,
};
/// What:
///     `wfwc_rule_core::screen::{ LeftAloneFolder, LeftAloneList, LeftAloneRuleRow }` are the screen values.
/// Why:
///     This module builds those plain values from the service reply and current rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneFolder, LeftAloneList, LeftAloneRuleRow } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    LeftAloneFolder,
    LeftAloneList,
    LeftAloneRuleRow,
};
/// What:
///     `wfwc_service_messages::{ KeptFolderView, KeptRuleView, OtherRule, TakeoverKeptView }`
///     are the report reply and the current Windows rule shapes.
/// Why:
///     Matching compares one current rule with one kept entry and turns folders into search results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptFolderView, KeptRuleView, OtherRule, TakeoverKeptView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    KeptFolderView,
    KeptRuleView,
    OtherRule,
    TakeoverKeptView,
};

/// What:
///     `read_takeover_kept` returns the service's report values or empty ones when no reply came.
/// Why:
///     A missing or refused reply must never break `wfwc rules`;
///     it only means there is nothing to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTakeoverKept(env: Environment): TakeoverKeptView
/// ```
pub fn read_takeover_kept(env: &mut dyn Environment) -> TakeoverKeptView {
    // `match` keeps a value reply and turns refusal or silence into empty lists.
    match env.service_takeover_kept() {
        ReadAnswer::Value(mut value) => {
            for entry in &mut value.rules {
                // `disk_case_path` spells the kept rule's program path as Windows writes it on disk.
                entry.program = crate::path_case::disk_case_path(entry.program.as_str());
                if let Some(rule) = &mut entry.rule {
                    // `disk_case_path` spells the stored rule's program path as Windows writes it on disk.
                    rule.application_name =
                        crate::path_case::disk_case_path(rule.application_name.as_str());
                }
            }
            for folder in &mut value.folders {
                // `disk_case_path` spells the kept folder path as Windows writes it on disk.
                folder.root = crate::path_case::disk_case_path(folder.root.as_str());
            }
            return value;
        }
        ReadAnswer::Refused(_) | ReadAnswer::StillWorking | ReadAnswer::NoAnswer => {
            return TakeoverKeptView::default();
        }
    }
}

/// What:
///     `entry_matches_rule` says whether one kept entry names exactly the current rule.
/// Why:
///     The full rule must equal the one the take-over kept;
///     a report without the full rule falls back to its name and program only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryMatchesRule(rule: OtherRule, entry: KeptRuleView): boolean
/// ```
fn entry_matches_rule(
    rule: &OtherRule,
    entry: &KeptRuleView,
) -> bool {
    // `Some(saved)` is the full rule the take-over left, which must be unchanged.
    match &entry.rule {
        Some(saved) => return rule == saved,
        None => {
            let same_name: bool = rule.name.eq_ignore_ascii_case(entry.name.as_str());
            let same_program: bool = WindowsPath::new(rule.application_name.as_str())
                == WindowsPath::new(entry.program.as_str());
            return same_name && same_program;
        }
    }
}

/// What:
///     `kept_reason_for` finds the reason only when a kept entry still matches this exact rule.
/// Why:
///     A changed rule,
///     a deleted rule or a same-named rule for another program gets no wrong reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptReasonFor(rule: OtherRule, kept: TakeoverKeptView): LeftAloneReason | undefined
/// ```
pub fn kept_reason_for(
    rule: &OtherRule,
    kept: &TakeoverKeptView,
) -> Option<LeftAloneReason> {
    for entry in &kept.rules {
        if entry_matches_rule(rule, entry) {
            // `Some(...)` wraps the reason that still belongs to this unchanged rule.
            return Some(entry.reason);
        }
    }
    return None;
}

/// What:
///     `current_kept_rules` pairs each current Windows rule still left alone with its reason.
/// Why:
///     The list sentence and the all-at-once screen count only rules that still exist unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentKeptRules(current: OtherRule[], kept: TakeoverKeptView): [OtherRule, LeftAloneReason][]
/// ```
pub fn current_kept_rules(
    current: &[OtherRule],
    kept: &TakeoverKeptView,
) -> Vec<(OtherRule, LeftAloneReason)> {
    // `Vec::new()` starts the matched current rules empty.
    let mut found: Vec<(OtherRule, LeftAloneReason)> = Vec::new();
    for rule in current {
        let reason: Option<LeftAloneReason> = kept_reason_for(rule, kept);
        if let Some(value) = reason {
            found.push((rule.clone(), value));
        }
    }
    return found;
}

/// What:
///     `left_alone_counts` counts unchanged kept rules and kept folders apart as `(folders, rules)`.
/// Why:
///     The sentence at the end of `wfwc rules` names each count,
///     so no folder hides among the rule count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneCounts(current: OtherRule[], kept: TakeoverKeptView): [number, number] {
///   return [kept.folders.length, currentKeptRules(current, kept).length];
/// }
/// ```
pub fn left_alone_counts(
    current: &[OtherRule],
    kept: &TakeoverKeptView,
) -> (usize, usize) {
    let folders: usize = kept.folders.len();
    let rules: usize = current_kept_rules(current, kept).len();
    return (folders, rules);
}

/// What:
///     `left_alone_count` counts the unchanged kept rules plus every kept folder.
/// Why:
///     The older count entry point keeps its sum for callers that only need one total.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneCount(current: OtherRule[], kept: TakeoverKeptView): number
/// ```
pub fn left_alone_count(
    current: &[OtherRule],
    kept: &TakeoverKeptView,
) -> usize {
    let (folders, rules): (usize, usize) = left_alone_counts(current, kept);
    return rules.saturating_add(folders);
}

/// What:
///     `left_alone_list` builds the all-at-once screen value from current rules and kept folders.
/// Why:
///     `wfwc rules left alone` shows every unchanged kept rule and folder with its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneList(current: OtherRule[], kept: TakeoverKeptView): LeftAloneList
/// ```
pub fn left_alone_list(
    current: &[OtherRule],
    kept: &TakeoverKeptView,
) -> LeftAloneList {
    // `Vec::new()` starts the screen's rule rows empty.
    let mut rules: Vec<LeftAloneRuleRow> = Vec::new();
    for (rule, reason) in current_kept_rules(current, kept) {
        rules.push(LeftAloneRuleRow {
            choice: rule_choice_from_other(&rule),
            reason,
        });
    }
    // `Vec::new()` starts the screen's folder rows empty.
    let mut folders: Vec<LeftAloneFolder> = Vec::new();
    for folder in &kept.folders {
        folders.push(LeftAloneFolder {
            path: WindowsPath::new(folder.root.as_str()),
            reason: folder.reason,
        });
    }
    return LeftAloneList {
        rules,
        folders,
    };
}

/// What:
///     `folders_matching_words` finds kept folders whose path contains every typed word.
/// Why:
///     A folder left alone is found the same way as a rule by typing words from its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersMatchingWords(folders: KeptFolderView[], words: string): LeftAloneFolder[]
/// ```
pub fn folders_matching_words(
    folders: &[KeptFolderView],
    words: &str,
) -> Vec<LeftAloneFolder> {
    // `Vec::new()` starts the lowercase search words empty.
    let mut needles: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        needles.push(word.to_lowercase());
    }
    // `Vec::new()` starts the matching folder screen values empty.
    let mut found: Vec<LeftAloneFolder> = Vec::new();
    for folder in folders {
        let path_text: String = folder.root.to_lowercase();
        let mut all_present: bool = true;
        for needle in &needles {
            if !path_text.contains(needle.as_str()) {
                all_present = false;
                break;
            }
        }
        if all_present {
            found.push(LeftAloneFolder {
                path: WindowsPath::new(folder.root.as_str()),
                reason: folder.reason,
            });
        }
    }
    return found;
}

/// What:
///     `is_left_alone_search` says whether the typed words are the all-at-once search phrase.
/// Why:
///     The sentence at the end of `wfwc rules` names this exact phrase the search understands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLeftAloneSearch(words: string): boolean
/// ```
pub fn is_left_alone_search(words: &str) -> bool {
    // `Vec::new()` starts the normalized word list empty.
    let mut normalized: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        normalized.push(word.to_lowercase());
    }
    return normalized.join(" ") == LEFT_ALONE_SEARCH_WORDS;
}

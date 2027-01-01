//! What:
//!     The plain takeover report the plan command prints and the person confirms.
//! Why:
//!     Asking for takeover without doing it gives the counts and what stays with its reason first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TakeoverPlan = { trusted: boolean; problems: string[]; older: boolean; ... };
//! ```

/// What:
///     `StoredFirewallRule` is the plain JSON copy of one older Windows rule as the take-over left it.
/// Why:
///     Keeping the exact rule lets the service show a reason only while that same rule still exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from './takeover_stored_rule.ts';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;
/// What:
///     `serde::{ Deserialize, Serialize }` turn the plan report into JSON and read it back.
/// Why:
///     The command line prints one machine-readable JSON document before the person confirms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON serialization.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `KeptRuleReport` names one older Windows rule takeover leaves exactly as it is and why.
/// Why:
///     The person sees which rules stay and the reason before confirming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptRuleReport = { name: string; program: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct KeptRuleReport {
    /// The older rule's display name.
    pub name: String,
    /// The program path the older rule names,
    /// or empty for a rule without one.
    pub program: String,
    /// Why the new version has no answer that covers this rule.
    pub reason: String,
    /// Every property of the older rule as the take-over left it,
    /// or `None` in a report written before this field existed.
    #[serde(default)]
    pub rule: Option<StoredFirewallRule>,
}

/// What:
///     `KeptFolderReport` names one older folder rule that cannot become a new folder answer and why.
/// Why:
///     The plan lists every folder left to the older behavior with the property that stopped takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptFolderReport = { id: string; root: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct KeptFolderReport {
    /// The older folder rule's id.
    pub id: String,
    /// The folder path the older rule watched.
    pub root: String,
    /// Why this folder rule cannot become one new folder answer.
    pub reason: String,
}

/// What:
///     `AnswerReport` names one new answer takeover will store.
/// Why:
///     The person sees what becomes a folder or program answer before confirming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerReport = { id: string; kind: string; path: string; action: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnswerReport {
    /// The stored answer's id.
    pub id: String,
    /// Whether the answer covers a folder or a single program.
    pub kind: String,
    /// The folder or program path the answer covers.
    pub path: String,
    /// Whether the answer allows or blocks.
    pub action: String,
}

/// What:
///     `TakeoverPlan` is every number and every kept thing the plan command reports.
/// Why:
///     Confirmation needs one document with counts,
///     kept rules and folders with reasons,
///     and the names of the older files kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverPlan = {
///   trusted: boolean; problems: string[]; unreadable: string[]; put_aside: string[]; older: boolean;
///   unfinished: boolean; rolling_back: boolean; folders: number; folder_answers: number; folders_kept: number;
///   single_programs: number; programs: number; answers: number;
///   old_rules: number; new_rules: number; rules_to_remove: number; rules_kept: number;
///   kept_by_reason: Record<string, number>; kept: KeptRuleReport[];
///   kept_folders: KeptFolderReport[]; answers_detail: AnswerReport[];
///   old_files_kept: string[]; state_file: string;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TakeoverPlan {
    /// Whether the older watch list passed the owner and rights check.
    pub trusted: bool,
    /// Why an untrusted watch list was refused;
    /// empty when trusted.
    pub problems: Vec<String>,
    /// What an ordinary user could not read while planning;
    /// empty when every needed file and rule was read.
    pub unreadable: Vec<String>,
    /// Names of untrusted record or folder items put aside when no older version exists.
    #[serde(default)]
    pub put_aside: Vec<String>,
    /// Whether an older wfwc installation was found at all.
    pub older: bool,
    /// Whether a recorded take-over was begun and has not finished,
    /// so confirming the plan goes on with it.
    #[serde(default)]
    pub unfinished: bool,
    /// Whether the older version is being put back after a take-over was cut off.
    #[serde(default)]
    pub rolling_back: bool,
    /// How many folder rules the older watch list holds.
    pub folders: usize,
    /// How many folder rules become new folder answers.
    pub folder_answers: usize,
    /// How many folder rules stay as they are because the new version has no answer.
    pub folders_kept: usize,
    /// How many single-program decisions become new program answers.
    pub single_programs: usize,
    /// How many distinct program files the new answers cover now or keep without the file present.
    pub programs: usize,
    /// How many new stored answers takeover will write.
    pub answers: usize,
    /// How many older `wfwc` Windows rules were found.
    pub old_rules: usize,
    /// How many Windows rules the new answers require.
    pub new_rules: usize,
    /// How many older Windows rules are covered and will be removed after the new ones exist.
    pub rules_to_remove: usize,
    /// How many older Windows rules stay exactly as they are.
    pub rules_kept: usize,
    /// How many kept older rules fall under each reason.
    pub kept_by_reason: std::collections::BTreeMap<String, usize>,
    /// Each kept older rule with its name,
    /// program and reason.
    pub kept: Vec<KeptRuleReport>,
    /// Each older folder rule that stays as it is,
    /// with its reason.
    pub kept_folders: Vec<KeptFolderReport>,
    /// Each new answer that will be stored.
    pub answers_detail: Vec<AnswerReport>,
    /// The renamed names the older files keep for going back.
    pub old_files_kept: Vec<String>,
    /// The new state file's name inside the data folder.
    pub state_file: String,
}

/// What:
///     `refused_plan` builds the plan report for an untrusted watch file.
/// Why:
///     The command says what is wrong and takes nothing over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedPlan(problems: string[]): TakeoverPlan
/// ```
pub fn refused_plan(problems: Vec<String>) -> TakeoverPlan {
    // `TakeoverPlan { ... }` fills the refused fields and leaves every count at zero.
    return TakeoverPlan {
        trusted: false,
        problems,
        older: true,
        ..TakeoverPlan::default()
    };
}

/// What:
///     `unreadable_plan` reports what the planning user could not read without refusing the whole plan.
/// Why:
///     Ordinary users can run the dry run and see which inputs need higher rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unreadablePlan(messages: string[]): TakeoverPlan
/// ```
pub fn unreadable_plan(messages: Vec<String>) -> TakeoverPlan {
    return TakeoverPlan {
        trusted: true,
        unreadable: messages,
        ..TakeoverPlan::default()
    };
}

/// What:
///     `refused_record_plan` builds the plan report for an untrusted takeover record.
/// Why:
///     The command says who could have written the record and takes nothing over,
///     even when no older version exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedRecordPlan(problems: string[]): TakeoverPlan
/// ```
pub fn refused_record_plan(problems: Vec<String>) -> TakeoverPlan {
    return TakeoverPlan {
        trusted: false,
        problems,
        older: false,
        ..TakeoverPlan::default()
    };
}

/// What:
///     `no_older_plan` builds the report when no older wfwc installation exists.
/// Why:
///     A repeated takeover after success says there is nothing to take over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noOlderPlan(): TakeoverPlan
/// ```
pub fn no_older_plan() -> TakeoverPlan {
    // `TakeoverPlan::default()` builds zero counts with `trusted` false and `older` false.
    return TakeoverPlan {
        older: false,
        ..TakeoverPlan::default()
    };
}

/// What:
///     `mod tests` declares the sidecar report controls.
/// Why:
///     The plan JSON fields and defaults are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_report_tests.rs` beside `takeover_report.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_report_tests.rs"]
mod tests;

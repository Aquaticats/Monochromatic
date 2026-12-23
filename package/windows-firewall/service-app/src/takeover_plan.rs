//! What:
//!     Turning the older watch list and older wfwc rules into one takeover computation.
//! Why:
//!     Folders become one answer each,
//!     single programs one answer each with a looked-up signer,
//!     and every older rule ends either covered by a new answer or kept with its reason.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function planTakeover(...): TakeoverComputation
//! ```

/// What:
///     `BTreeMap` provide the ordered map and set types this module groups values with.
/// Why:
///     Ordered keys make report and rule output deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from 'std::collections';
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///     `NEW_SERVICE_STATE_FILE, old_kept_names` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEW_SERVICE_STATE_FILE, old_kept_names } from 'crate::takeover_files';
/// ```
use crate::takeover_files::{
    NEW_SERVICE_STATE_FILE,
    old_kept_names,
};
/// What:
///     `OldWatchConfig` hold the older watch list,
///     rule metadata and id readers.
/// Why:
///     Takeover reads older files directly without calling the older code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OldWatchConfig } from 'crate::takeover_old';
/// ```
use crate::takeover_old::OldWatchConfig;
/// What:
///     `RuleOrigin, classify_old_origin` classify which older watch or manual decision a rule came from.
/// Why:
///     Coverage and single-program answers need the rule origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleOrigin, classify_old_origin } from 'crate::takeover_origin';
/// ```
use crate::takeover_origin::{
    RuleOrigin,
    classify_old_origin,
};
/// What:
///     `ProgramDecision, ProgramObservation, add_program_answers` group older single-program rules into one answer with its signer.
/// Why:
///     A single program keeps one decision and conflicting decisions stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramDecision, ProgramObservation, add_program_answers } from 'crate::takeover_programs';
/// ```
use crate::takeover_programs::{
    ProgramDecision,
    ProgramObservation,
    add_program_answers,
};
/// What:
///     `AnswerReport, KeptFolderReport, TakeoverPlan` hold the report numbers and kept-reason types the plan prints.
/// Why:
///     The person confirms the same values that apply later writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerReport, KeptFolderReport, TakeoverPlan } from 'crate::takeover_report';
/// ```
use crate::takeover_report::{
    AnswerReport,
    KeptFolderReport,
    TakeoverPlan,
};
/// What:
///     `Action, Expiry, PresentFile, Rule, Signature, Target, WindowsPath, WindowsRule, compute_windows_rules` provide the answer,
///     target and Windows-rule values takeover plans with.
/// Why:
///     The new service state and desired rules use the shared rule model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PresentFile, Rule, Signature, Target, WindowsPath, WindowsRule, compute_windows_rules } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    PresentFile,
    Rule,
    Signature,
    Target,
    WindowsPath,
    WindowsRule,
    compute_windows_rules,
};
/// What:
///     `FirewallRule` read,
///     change and translate Windows firewall rules and program files.
/// Why:
///     Takeover works on the exact Windows rules and plain firewall fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `takeover_plan_folders` gives the folder checks and the reasons a folder stays unchanged.
/// Why:
///     The planner re-exports them so callers keep one planner import path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './takeover_plan_folders.ts';
/// ```
pub use crate::takeover_plan_folders::{
    FOLDER_DEPTH_REASON,
    FOLDER_DUPLICATE_REASON,
    FOLDER_EXCLUDES_REASON,
    FOLDER_EXT_REASON,
    FOLDER_FLAT_REASON,
    FOLDER_IN_ONLY_REASON,
    FOLDER_NETWORKS_REASON,
    FOLDER_NO_DIRECTIONS_REASON,
    FOLDER_NO_ID_REASON,
    FOLDER_OFF_REASON,
    WatchAvailability,
    old_watch_action,
    old_watch_problem,
    watch_can_be_scanned,
};

/// What:
///     `TakeoverComputation` holds the report and the values the service state and firewall need.
/// Why:
///     Dry-run uses the plan report;
///     apply uses the answers,
///     present files,
///     wanted rules and old rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverComputation = {
///   plan: TakeoverPlan; answers: Rule[]; present: PresentFile[];
///   desired_rules: WindowsRule[]; old_rules_to_remove: FirewallRule[]; old_rules_kept: FirewallRule[];
/// };
/// ```
#[derive(Clone, Debug)]
pub struct TakeoverComputation {
    /// The numbers and kept items shown before confirmation.
    pub plan: TakeoverPlan,
    /// New folder and program answers to store.
    pub answers: Vec<Rule>,
    /// Present program files the answers cover now or keep absent.
    pub present: Vec<PresentFile>,
    /// Exact new Windows rules required by the answers.
    pub desired_rules: Vec<WindowsRule>,
    /// Older Windows rules covered by new answers and removed after the new rules exist.
    pub old_rules_to_remove: Vec<FirewallRule>,
    /// Older Windows rules left untouched.
    pub old_rules_kept: Vec<FirewallRule>,
}

/// What:
///     `insert_present_file` adds one present row only when its path is not already present.
/// Why:
///     Folder scans,
///     old watch rules and program answers can meet at the same program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertPresentFile(present: PresentFile[], row: PresentFile): void
/// ```
fn insert_present_file(
    present: &mut Vec<PresentFile>,
    seen: &mut BTreeSet<WindowsPath>,
    row: PresentFile,
) {
    if seen.insert(row.path.clone()) {
        present.push(row);
    }
}

/// What:
///     `plan_takeover` computes all answers,
///     present rows,
///     wanted rules and kept older rules.
/// Why:
///     One pure function answers both the dry-run report and the apply step identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planTakeover(watches, oldRules, scans, observations, now, boot): TakeoverComputation
/// ```
pub fn plan_takeover(
    watches: &OldWatchConfig,
    old_rules: &[FirewallRule],
    folder_scans: &BTreeMap<WindowsPath, Vec<PresentFile>>,
    observations: &BTreeMap<WindowsPath, ProgramObservation>,
    now: i64,
    boot: u32,
) -> TakeoverComputation {
    let origins: Vec<RuleOrigin> = old_rules.iter().map(classify_old_origin).collect();
    let mut root_counts: BTreeMap<WindowsPath, usize> = BTreeMap::new();
    for watch in &watches.watches {
        let key: WindowsPath = WindowsPath::new(watch.root.as_str());
        *root_counts.entry(key).or_default() += 1;
    }
    let mut availability: BTreeMap<String, WatchAvailability> = BTreeMap::new();
    let mut kept_folders: Vec<KeptFolderReport> = Vec::new();
    let mut answers: Vec<Rule> = Vec::new();
    let mut folder_answers: usize = 0;
    for watch in &watches.watches {
        let key: WindowsPath = WindowsPath::new(watch.root.as_str());
        let duplicate: bool = root_counts.get(&key).copied().unwrap_or(0) > 1;
        let problem: Option<String> = old_watch_problem(watch, duplicate);
        if let Some(reason) = problem {
            availability.insert(
                watch.id.clone(),
                WatchAvailability::Unsupported {
                    reason: reason.clone(),
                },
            );
            kept_folders.push(KeptFolderReport {
                id: watch.id.clone(),
                root: watch.root.clone(),
                reason,
            });
            continue;
        }
        let action: Action = old_watch_action(watch.action);
        let root: WindowsPath = WindowsPath::new(watch.root.as_str());
        answers.push(Rule::new(
            watch.id.as_str(),
            action,
            Target::Folder {
                path: root,
            },
            Expiry::Forever,
        ));
        availability.insert(
            watch.id.clone(),
            WatchAvailability::Supported {
                action,
            },
        );
        folder_answers += 1;
    }
    let mut present: Vec<PresentFile> = Vec::new();
    let mut present_seen: BTreeSet<WindowsPath> = BTreeSet::new();
    for watch in &watches.watches {
        let Some(WatchAvailability::Supported {
            ..
        }) = availability.get(&watch.id)
        else {
            continue;
        };
        let scan_key: WindowsPath = WindowsPath::new(watch.root.as_str());
        if let Some(files) = folder_scans.get(&scan_key) {
            for file in files {
                insert_present_file(&mut present, &mut present_seen, file.clone());
            }
        }
        for (index, rule) in old_rules.iter().enumerate() {
            let Some(RuleOrigin::Watch {
                watch_id,
                ..
            }) = origins.get(index)
            else {
                continue;
            };
            if watch_id != &watch.id {
                continue;
            }
            let program: &str = rule.application_name.trim();
            if program.is_empty() {
                continue;
            }
            let path: WindowsPath = WindowsPath::new(program);
            insert_present_file(
                &mut present,
                &mut present_seen,
                PresentFile {
                    path: path.clone(),
                    real_path: path,
                    signer: Signature::Unchecked,
                },
            );
        }
    }
    let decisions: BTreeMap<WindowsPath, ProgramDecision> = add_program_answers(
        old_rules,
        &origins,
        observations,
        &mut answers,
        &mut present,
    );
    let computed = compute_windows_rules(&answers, &present, now, boot);
    let desired_rules: Vec<WindowsRule> = computed.rules;
    let coverage = crate::takeover_coverage::apply_coverage(
        old_rules,
        &origins,
        &availability,
        &decisions,
        &desired_rules,
    );
    let mut answers_detail: Vec<AnswerReport> = Vec::new();
    for answer in &answers {
        let (kind, path): (&str, String) = match &answer.target {
            Target::Folder {
                path,
            } => ("folder", path.as_str().to_string()),
            Target::Program {
                path,
                ..
            } => ("program", path.as_str().to_string()),
            Target::Port {
                ..
            } => continue,
        };
        answers_detail.push(AnswerReport {
            id: answer.id.clone(),
            kind: kind.to_string(),
            path,
            action: match answer.action {
                Action::Allow => "allow".to_string(),
                Action::Block => "block".to_string(),
            },
        });
    }
    let mut single_programs: usize = 0;
    for decision in decisions.values() {
        if matches!(decision, ProgramDecision::Answer { .. }) {
            single_programs += 1;
        }
    }
    let plan: TakeoverPlan = TakeoverPlan {
        trusted: true,
        problems: Vec::new(),
        unreadable: Vec::new(),
        put_aside: Vec::new(),
        older: true,
        unfinished: false,
        rolling_back: false,
        folders: watches.watches.len(),
        folder_answers,
        folders_kept: kept_folders.len(),
        single_programs,
        programs: present.len(),
        answers: answers.len(),
        old_rules: coverage.old_rules,
        new_rules: desired_rules.len(),
        rules_to_remove: coverage.old_rules_to_remove.len(),
        rules_kept: coverage.old_rules_kept.len(),
        kept_by_reason: coverage.kept_by_reason,
        kept: coverage.kept_reports,
        kept_folders,
        answers_detail,
        old_files_kept: old_kept_names(),
        state_file: NEW_SERVICE_STATE_FILE.to_string(),
    };
    return TakeoverComputation {
        plan,
        answers,
        present,
        desired_rules,
        old_rules_to_remove: coverage.old_rules_to_remove,
        old_rules_kept: coverage.old_rules_kept,
    };
}

/// What:
///     `mod tests` declares the sidecar planner controls.
/// Why:
///     Planning is pure and tested on Linux with fictional old rules.
#[cfg(test)]
#[path = "takeover_plan_tests.rs"]
mod tests;

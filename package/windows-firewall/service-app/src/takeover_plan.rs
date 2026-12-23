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
///     `BTreeMap` is the standard library's sorted map (owned keys,
///     a value each)
///     and `BTreeSet` its sorted unique key set;
///     their siblings are `HashMap` and `HashSet`,
///     which are hashed and unordered.
/// Why:
///     The plan keys folder scans,
///     program observations,
///     folder counts and availability by path or id,
///     and keeps present files in a set,
///     so sorted keys make report and rule output deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()` and `new Set()`.
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///     `NEW_SERVICE_STATE_FILE` is the new state file's name `service-state.json`,
///     and `old_kept_names` is the list of older data file and folder names takeover keeps.
/// Why:
///     The plan reports that file name as `state_file` and those names as `old_files_kept`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEW_SERVICE_STATE_FILE, oldKeptNames } from './takeover_files.ts';
/// ```
use crate::takeover_files::{
    NEW_SERVICE_STATE_FILE,
    old_kept_names,
};
/// What:
///     `OldWatchConfig` is the parsed version 1 watch list with its watch entries and manual metadata.
/// Why:
///     `plan_takeover` turns each `Supported` watch into one folder answer
///     and scans the folders its watches name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OldWatchConfig } from './takeover_old.ts';
/// ```
use crate::takeover_old::OldWatchConfig;
/// What:
///     `RuleOrigin` says whether an older Windows rule came from a folder watch,
///     a manual rule
///     or another source,
///     and `classify_old_origin` reads that origin from one rule.
/// Why:
///     `plan_takeover` classifies every old rule once and then adds present files only for
///     `RuleOrigin::Watch` rules of a supported watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleOrigin, classifyOldOrigin } from './takeover_origin.ts';
/// ```
use crate::takeover_origin::{
    RuleOrigin,
    classify_old_origin,
};
/// What:
///     `ProgramDecision` is one program's grouped answer kind:
///     `Answer`,
///     `Kept` or unchanged;
///     `ProgramObservation` is the looked-up signer and real path of one existing program;
///     and `add_program_answers` turns older manual rules into program answers and present rows.
/// Why:
///     `plan_takeover` passes the observations to `add_program_answers`,
///     gets one decision per program
///     and reports an `AnswerReport` only for programs whose decision is an `Answer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramDecision, ProgramObservation, addProgramAnswers } from './takeover_programs.ts';
/// ```
use crate::takeover_programs::{
    ProgramDecision,
    ProgramObservation,
    add_program_answers,
};
/// What:
///     `AnswerReport` is one answer's kind,
///     path and action in the report;
///     `KeptFolderReport` is one untouched folder's id,
///     root and reason;
///     and `TakeoverPlan` is the report record of counts,
///     trust state and kept reasons.
/// Why:
///     `plan_takeover` fills the kept-folder and answer report lists
///     and returns the plan inside its `TakeoverComputation`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerReport, KeptFolderReport, TakeoverPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::{
    AnswerReport,
    KeptFolderReport,
    TakeoverPlan,
};
/// What:
///     `Action` is allow or block;
///     `Expiry` is when an answer ends (forever,
///     at a time or at a boot count);
///     `PresentFile` is one known program file with its paths and signer;
///     `Rule` is one stored answer;
///     `Signature` is signed,
///     unsigned or unchecked;
///     `Target` is what an answer covers (program,
///     folder or port);
///     `WindowsPath` is a normalized Windows path string;
///     `WindowsRule` is one desired Windows firewall rule;
///     and `compute_windows_rules` turns answers and present files into the desired rules.
/// Why:
///     The planner turns each supported watch into a folder `Rule` ending `Forever`,
///     collects `PresentFile` rows,
///     computes the desired `WindowsRule` values and compares their paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PresentFile, Rule, Signature, Target, WindowsPath, WindowsRule,
///   computeWindowsRules } from 'wfwc_rule_core';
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
///     `FirewallRule` is the plain record of one Windows firewall rule.
/// Why:
///     `plan_takeover` classifies each current `FirewallRule` into old rules to remove
///     and old rules kept untouched,
///     and the computation carries both lists as `FirewallRule` values.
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
                // `disk_case_path` spells the kept folder path as Windows writes it on disk.
                root: wfwc_windows_access::disk_case_path(watch.root.as_str()),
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
            } => ("folder", wfwc_windows_access::disk_case_path(path.as_str())),
            Target::Program {
                path,
                ..
            } => (
                "program",
                wfwc_windows_access::disk_case_path(path.as_str()),
            ),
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

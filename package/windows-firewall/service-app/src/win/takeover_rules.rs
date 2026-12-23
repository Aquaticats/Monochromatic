//! What:
//!     Applying the new Windows rules before removing covered old ones,
//!     and restoring removed old rules during rollback.
//! Why:
//!     New answers must cover every folder before old rules leave,
//!     and rollback must bring back every removed decision exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyTakeoverRules(desired: WindowsRule[], oldRemoved: FirewallRule[]): void
//! export function rollbackTakeoverRules(journal: TakeoverJournal): void
//! ```

/// What:
///     `BTreeSet` provide the ordered map and set types this module groups values with.
/// Why:
///     Ordered keys make report and rule output deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeSet } from 'std::collections';
/// ```
use std::collections::{
    BTreeSet,
    HashSet,
};

/// What:
///     `read_service_state` read and write the service state file.
/// Why:
///     The prepared takeover state uses the same state file format as the running service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_service_state } from 'crate::state_store';
/// ```
use crate::state_store::read_service_state;
/// What:
///     `NEW_SERVICE_STATE_FILE` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEW_SERVICE_STATE_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::NEW_SERVICE_STATE_FILE;
/// What:
///     `TakeoverJournal` carry the takeover journal version,
///     phases and file helpers.
/// Why:
///     Every phase is recorded before the next step so a killed takeover can resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::TakeoverJournal;
/// What:
///     `WindowsRule` provide the answer,
///     target and Windows-rule values takeover plans with.
/// Why:
///     The new service state and desired rules use the shared rule model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsRule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsRule;
/// What:
///     `FirewallRule, apply_firewall_changes_with_progress, firewall_rule_from_windows_rule, firewall_rules, is_wfwc_rule` read,
///     change and translate Windows firewall rules and program files.
/// Why:
///     Takeover works on the exact Windows rules and plain firewall fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, apply_firewall_changes_with_progress, firewall_rule_from_windows_rule, firewall_rules, is_wfwc_rule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    apply_firewall_changes_with_progress,
    firewall_rule_from_windows_rule,
    firewall_rules,
    is_wfwc_rule,
};

/// What:
///     `print_rule_progress` writes rule counts as values while a large rule change runs.
/// Why:
///     The person sees how many of the new and old rules were handled without a spinner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printRuleProgress(phase: string, done: number, total: number): void
/// ```
pub(crate) fn print_rule_progress(
    phase: &'static str,
    done: usize,
    total: usize,
) {
    if phase == "adding" || phase == "removing" {
        println!("{phase} 0 of {total} rules");
        return;
    }
    if phase == "removed" {
        println!("removed {done} of {total} rules");
        return;
    }
    if phase == "added" && (done == total || done.is_multiple_of(100)) {
        println!("added {done} of {total} rules");
    }
}

/// What:
///     `apply_takeover_rules` adds missing wanted new rules and removes the old rules still present.
/// Why:
///     The Windows access call adds every rule before removing any,
///     and a killed attempt resumes by looking at what Windows holds now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyTakeoverRules(desired: WindowsRule[], oldRemoved: FirewallRule[]): void
/// ```
pub(crate) fn apply_takeover_rules(
    desired: &[WindowsRule],
    old_removed: &[FirewallRule],
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), String> {
    let existing: Vec<FirewallRule> = firewall_rules().map_err(|error| return error.to_string())?;
    let existing_set: HashSet<FirewallRule> = existing.iter().cloned().collect();
    let mut additions: Vec<FirewallRule> = Vec::new();
    for wanted in desired {
        let plain: FirewallRule = firewall_rule_from_windows_rule(wanted, "");
        if !existing_set.contains(&plain) {
            additions.push(plain);
        }
    }
    let wanted_old: HashSet<FirewallRule> = old_removed.iter().cloned().collect();
    let mut removals: Vec<FirewallRule> = Vec::new();
    for rule in &existing {
        if wanted_old.contains(rule) {
            removals.push(rule.clone());
        }
    }
    return apply_firewall_changes_with_progress(
        additions.as_slice(),
        removals.as_slice(),
        progress,
    )
    .map_err(|error| return error.to_string());
}

/// What:
///     `managed_names_for_rollback` reads the current new state's owned rule names,
///     falling back to the journal's names.
/// Why:
///     New service may have added rules for new programs after takeover,
///     and rollback must remove every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function managedNamesForRollback(journal: TakeoverJournal): Set<string>
/// ```
fn managed_names_for_rollback(journal: &TakeoverJournal) -> BTreeSet<String> {
    let path = std::path::Path::new(journal.data_folder.as_str()).join(NEW_SERVICE_STATE_FILE);
    let state = read_service_state(path.as_path());
    let names: &[String] = match &state {
        Ok(data) => data.managed_rule_names.as_slice(),
        Err(_) => journal.new_state.managed_rule_names.as_slice(),
    };
    let mut set: BTreeSet<String> = BTreeSet::new();
    for name in names {
        set.insert(name.clone());
    }
    for name in &journal.new_state.managed_rule_names {
        set.insert(name.clone());
    }
    return set;
}

/// What:
///     `rollback_takeover_rules` restores removed old rules and removes the new answer rules.
/// Why:
///     Old version then manages its own rules again and new rules do not linger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rollbackTakeoverRules(journal: TakeoverJournal): void
/// ```
pub(crate) fn rollback_takeover_rules(
    journal: &TakeoverJournal,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), String> {
    let existing: Vec<FirewallRule> = firewall_rules().map_err(|error| return error.to_string())?;
    let existing_set: HashSet<FirewallRule> = existing.iter().cloned().collect();
    let mut additions: Vec<FirewallRule> = Vec::new();
    for stored in &journal.old_rules_removed {
        let old: FirewallRule = FirewallRule::from(stored);
        if !existing_set.contains(&old) {
            additions.push(old);
        }
    }
    let managed: BTreeSet<String> = managed_names_for_rollback(journal);
    let mut removals: Vec<FirewallRule> = Vec::new();
    for rule in &existing {
        if is_wfwc_rule(rule) && rule.description.is_empty() && managed.contains(&rule.name) {
            removals.push(rule.clone());
        }
    }
    return apply_firewall_changes_with_progress(
        additions.as_slice(),
        removals.as_slice(),
        progress,
    )
    .map_err(|error| return error.to_string());
}

/// What:
///     `mod tests` declares the pure helper controls.
/// Why:
///     Only pure values are tested on Linux;
///     the Windows call is verified on a throwaway VM.
#[cfg(test)]
#[path = "takeover_rules_tests.rs"]
mod tests;

//! What:
//!     The exact Windows Firewall rules a set of stored rules requires,
//!     and the smallest list of additions and removals against the rules that exist.
//! Why:
//!     Windows Firewall names one exact program file per rule,
//!     so folder rules become one exact rule per present file and the service can compare both lists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function computeWindowsRules(rules: Rule[], present: PresentFile[],
//!   now: number, pcRestarted: boolean): WindowsRule[]
//! export function planChanges(desired: WindowsRule[], existing: WindowsRule[]): RuleChanges
//! ```

/// What:
///     `crate::precedence::winning_rule` chooses the stored rule that answers for one file.
/// Why:
///     Each present file gets at most one exact Windows rule from the winning stored rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { winningRule } from './precedence.ts';
/// ```
use crate::precedence::winning_rule;
/// What:
///     `crate::rule::{ Action, Rule, Target }` are the stored answer,
///     its action and its target.
/// Why:
///     The desired Windows rules carry the winning rule's action and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Rule, Target } from './rule.ts';
/// ```
use crate::rule::{
    Action,
    Rule,
    Target,
};
/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     A Windows rule names an exact program file as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn a value into stored data
///     and build it back from stored data.
/// Why:
///     A present file and a Windows rule are carried between pieces that exchange JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `std::collections::BTreeMap` is an ordered map from a key to a value.
///     Its sibling `HashMap` has no order,
///     which would make output order vary between runs.
/// Why:
///     Counts of desired and existing rules must be matched and reported in one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()` keeps insertion order.
/// ```
use std::collections::BTreeMap;

/// What:
///     `PresentFile` is one file found on the PC and the valid signer its signature names.
/// Why:
///     Folder and update-following rules need the file's path and signer together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PresentFile = { path: WindowsPath; signer?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PresentFile {
    /// Where the file is now.
    pub path: WindowsPath,
    /// The company its valid signature names,
    /// or `None` when it has none.
    pub signer: Option<String>,
}

/// What:
///     `WindowsRule` is one exact rule Windows Firewall can hold.
///     Its sibling is `Rule`,
///     which may cover a folder;
///     Windows needs one file per rule.
/// Why:
///     Comparing what must exist with what exists needs the Windows-level fields only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowsRule = {
///   program?: WindowsPath;
///   action: Action;
///   port?: number;
///   address?: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct WindowsRule {
    /// The exact program file,
    /// or `None` for a rule about visitors on a port.
    pub program: Option<WindowsPath>,
    /// Whether matching traffic is allowed or blocked.
    pub action: Action,
    /// The restricted port,
    /// or `None` for any port.
    ///
    /// `u16` is the width of a Windows Firewall port;
    /// `u32` would need a range check.
    pub port: Option<u16>,
    /// The restricted address,
    /// or `None` for any address.
    pub address: Option<String>,
}

/// What:
///     `RuleChanges` is the smallest list of additions and removals needed to turn
///     the existing Windows rules into the desired ones.
/// Why:
///     The caller applies only what changed,
///     in either direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleChanges = { additions: WindowsRule[]; removals: WindowsRule[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleChanges {
    /// Rules that must be added.
    pub additions: Vec<WindowsRule>,
    /// Rules that must be removed.
    pub removals: Vec<WindowsRule>,
}

/// What:
///     `compute_windows_rules` turns active stored rules and present files into the exact
///     Windows Firewall rules that must exist.
/// Why:
///     Folder rules expand to one exact rule per present file,
///     program rules follow updates,
///     and a file keeps only its winning rule so a folder block never fights an inner allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeWindowsRules(rules: Rule[], present: PresentFile[],
///   nowUnixSeconds: number, pcRestarted: boolean): WindowsRule[]
/// ```
pub fn compute_windows_rules(
    rules: &[Rule],
    present: &[PresentFile],
    now_unix_seconds: i64,
    pc_restarted: bool,
) -> Vec<WindowsRule> {
    // An owned list starts empty; `Vec::new()` makes one.
    let mut desired: Vec<WindowsRule> = Vec::new();
    for file in present {
        // `.as_deref()` lends the signer text instead of copying the owned String.
        let winner: Option<&Rule> = winning_rule(
            rules,
            &file.path,
            file.signer.as_deref(),
            now_unix_seconds,
            pc_restarted,
        );
        // `if let Some(...)` runs the block only when one rule won for this file.
        if let Some(winner_rule) = winner {
            desired.push(rule_for_file(&file.path, winner_rule));
        }
    }
    for rule in rules {
        if !rule.is_active(now_unix_seconds, pc_restarted) {
            continue;
        }
        if let Target::Port {
            port,
        } = &rule.target
        {
            // `Some(...)` and `None` wrap the optional program and port fields;
            // `None` as the program makes this a rule about visitors on a local port.
            desired.push(WindowsRule {
                program: None,
                action: rule.action,
                port: Some(*port),
                address: rule.address.clone(),
            });
        }
    }
    // Sorting and `dedup()` make duplicate desired rules collapse to one exact rule.
    desired.sort();
    desired.dedup();
    return desired;
}

/// What:
///     `rule_for_file` builds the exact Windows rule for one present file from the stored rule
///     that won it.
/// Why:
///     The winning rule's action and limits carry over to the exact file rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleForFile(filePath: WindowsPath, rule: Rule): WindowsRule
/// ```
fn rule_for_file(
    file_path: &WindowsPath,
    rule: &Rule,
) -> WindowsRule {
    // `.clone()` copies the borrowed path into the owned Windows rule.
    let program: Option<WindowsPath> = Some(file_path.clone());
    let address: Option<String> = rule.address.clone();
    return WindowsRule {
        program,
        action: rule.action,
        port: rule.port,
        address,
    };
}

/// What:
///     `plan_changes` finds the smallest list of additions and removals between the desired
///     rules and the rules that exist.
/// Why:
///     Comparing counts per exact rule removes nothing that is needed and adds nothing already present,
///     and repeated existing copies are removed down to the one desired copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planChanges(desired: WindowsRule[], existing: WindowsRule[]): RuleChanges
/// ```
pub fn plan_changes(
    desired: &[WindowsRule],
    existing: &[WindowsRule],
) -> RuleChanges {
    // Count both sides by exact rule so duplicates and differences are visible.
    let desired_counts: BTreeMap<&WindowsRule, usize> = count_rules(desired);
    // The existing side gets the same count map.
    let existing_counts: BTreeMap<&WindowsRule, usize> = count_rules(existing);
    // Both lists start empty; each difference appends exact rules to change.
    let mut additions: Vec<WindowsRule> = Vec::new();
    let mut removals: Vec<WindowsRule> = Vec::new();
    for (rule, desired_count) in &desired_counts {
        let existing_count: usize = match existing_counts.get(rule) {
            Some(count) => *count,
            None => 0,
        };
        if *desired_count > existing_count {
            for _ in 0..(*desired_count - existing_count) {
                // `(*rule).clone()` dereferences the borrowed map key and owns a copy for the list.
                additions.push((*rule).clone());
            }
        }
    }
    for (rule, existing_count) in &existing_counts {
        let desired_count: usize = match desired_counts.get(rule) {
            Some(count) => *count,
            None => 0,
        };
        if *existing_count > desired_count {
            for _ in 0..(*existing_count - desired_count) {
                // `(*rule).clone()` copies the key, so the committed rule outlives the count map.
                removals.push((*rule).clone());
            }
        }
    }
    return RuleChanges {
        additions,
        removals,
    };
}

/// What:
///     `count_rules` counts how many times each exact rule appears in a list.
/// Why:
///     Windows allows duplicates,
///     so one desired copy among two existing copies needs one removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countRules(rules: WindowsRule[]): Map<WindowsRule, number>
/// ```
fn count_rules(rules: &[WindowsRule]) -> BTreeMap<&WindowsRule, usize> {
    // An ordered map starts empty with `BTreeMap::new()`.
    let mut counts: BTreeMap<&WindowsRule, usize> = BTreeMap::new();
    for rule in rules {
        // `.entry(rule)` looks up the rule and `.or_insert(0)` starts its count at zero.
        let count: &mut usize = counts.entry(rule).or_insert(0);
        // `*count += 1` writes through the lent counter.
        *count += 1;
    }
    return counts;
}

/// What:
///     `reconcile` computes the desired exact Windows rules and the smallest changes from the
///     existing ones in one call.
/// Why:
///     The service needs both answers together after every rule,
///     file or restarted check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcile(rules: Rule[], present: PresentFile[], existing: WindowsRule[],
///   nowUnixSeconds: number, pcRestarted: boolean): RuleChanges
/// ```
pub fn reconcile(
    rules: &[Rule],
    present: &[PresentFile],
    existing: &[WindowsRule],
    now_unix_seconds: i64,
    pc_restarted: bool,
) -> RuleChanges {
    let desired: Vec<WindowsRule> =
        compute_windows_rules(rules, present, now_unix_seconds, pc_restarted);
    // `&desired` lends the list to the diff without giving it up.
    return plan_changes(&desired, existing);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "windows_rules_tests.rs"]
mod tests;

//! What:
//!     Verifying a batch change touches only its own rules and taking back only its own steps.
//! Why:
//!     Other programs may change their firewall rules meanwhile,
//!     and wfwc must neither report nor undo those changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function verifyAfterChange(...): void
//! export function takeBack(...): [FirewallRule[], FirewallRule[]]
//! ```

/// What:
///     `std::collections::HashMap` counts exact rule values of a snapshot.
/// Why:
///     Verification compares counts of touched rules without ordering the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`.
/// ```
use std::collections::HashMap;

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A missing added rule,
///     remaining removed rule or missing own rule becomes an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_apply_windows::remove_selected_rules` removes excess added rules through the fast plan.
/// Why:
///     Taking back uses the same fast name and exact removal routes as the change itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeSelectedRules } from './firewall_apply_windows.ts';
/// ```
use crate::firewall_apply_windows::remove_selected_rules;
/// What:
///     `crate::firewall_rule::{ FirewallRule, is_wfwc_rule }` are the plain rule and its ownership test.
/// Why:
///     Verification checks that our own rules to stay are still present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, isWfwcRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    FirewallRule,
    is_wfwc_rule,
};
/// What:
///     `crate::firewall_windows::{ add_rule_object, enumerate_objects }` read and add rule objects through COM.
/// Why:
///     Taking back adds restored rules with the one-rule COM helper and reads fresh rule objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addRuleObject, enumerateObjects } from './firewall_windows.ts';
/// ```
use crate::firewall_windows::{
    add_rule_object,
    enumerate_objects,
};
/// What:
///     `windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwPolicy2, INetFwRules }`
///     are the policy and rule collection COM types.
/// Why:
///     Verification and taking back read and add rules through these COM objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Firewall automation interfaces.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2,
    INetFwRules,
};

/// What:
///     `NameDeletionReport` records one netsh name line and how many rules netsh said it deleted.
/// Why:
///     A count above the expected number means netsh also took a rule that carried that very name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NameDeletionReport = { name: string; expected: number; deleted: number };
/// ```
pub(crate) struct NameDeletionReport {
    /// The display name given to the netsh name line.
    pub(crate) name: String,
    /// The number of intended rules the name group held.
    pub(crate) expected: u64,
    /// The number of rules netsh reported deleting for that line.
    pub(crate) deleted: u64,
}

/// What:
///     `verify_after_change` checks only rules this call added,
///     removed or had to keep,
///     and puts back any known rule a netsh name line took along under that very name.
/// Why:
///     Rules of other programs changed meanwhile are neither an error nor touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyAfterChange(policy, rules, initial, removals, added, preRules, selectedPre, reports): void
/// ```
pub(crate) fn verify_after_change(
    policy: &INetFwPolicy2,
    rules: &INetFwRules,
    initial_rules: &[FirewallRule],
    removal_values: &[FirewallRule],
    added: &[FirewallRule],
    pre_rules: &[FirewallRule],
    selected_pre: &[usize],
    reports: &[NameDeletionReport],
) -> Result<(), AccessError> {
    let mut after: Vec<FirewallRule> = current_rules(policy)?;
    let mut after_counts: HashMap<FirewallRule, usize> = counts(after.as_slice());
    for report in reports {
        let extra: u64 = report.deleted.saturating_sub(report.expected);
        if extra == 0 {
            continue;
        }
        let mut left_to_restore: u64 = extra;
        for (index, rule) in pre_rules.iter().enumerate() {
            if left_to_restore == 0 {
                break;
            }
            if selected_pre.contains(&index)
                || !rule.name.eq_ignore_ascii_case(report.name.as_str())
            {
                continue;
            }
            let pre_count: usize = pre_rules
                .iter()
                .filter(|candidate| return *candidate == rule)
                .count();
            let now: usize = after_counts.get(rule).copied().unwrap_or(0);
            if now >= pre_count {
                continue;
            }
            add_rule_object(rules, rule)?;
            *after_counts.entry(rule.clone()).or_insert(0) += 1;
            after.push(rule.clone());
            left_to_restore -= 1;
        }
    }
    let initial_counts = counts(initial_rules);
    let removal_counts = counts(removal_values);
    for (rule, added_count) in counts(added) {
        let have: usize = after_counts.get(&rule).copied().unwrap_or(0);
        if have < added_count {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("added rule {:?} is not there after the change", rule.name),
            ));
        }
    }
    for (rule, removed_count) in &removal_counts {
        let initial: usize = initial_counts.get(rule).copied().unwrap_or(0);
        let allowed: usize = initial.saturating_sub(*removed_count);
        let have: usize = after_counts.get(rule).copied().unwrap_or(0);
        if have > allowed {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("rule to remove {:?} is still present", rule.name),
            ));
        }
    }
    let mut wfwc_initial: HashMap<FirewallRule, usize> = HashMap::new();
    for rule in initial_rules {
        if is_wfwc_rule(rule) {
            *wfwc_initial.entry(rule.clone()).or_insert(0) += 1;
        }
    }
    for (rule, initial_count) in wfwc_initial {
        let removed_count: usize = removal_counts.get(&rule).copied().unwrap_or(0);
        let stayed: usize = initial_count.saturating_sub(removed_count);
        let have: usize = after_counts.get(&rule).copied().unwrap_or(0);
        if have < stayed {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("rule of ours that was to stay {:?} is missing", rule.name),
            ));
        }
    }
    return Ok(());
}

/// What:
///     `take_back` removes only the additions this call completed and puts back only the removals this call completed.
///     It returns the added rules still present and the removed rules still missing.
/// Why:
///     Another program's rules changed in the meantime are never removed,
///     restored or reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeBack(policy, rules, initial, added, removed): [FirewallRule[], FirewallRule[]]
/// ```
pub(crate) fn take_back(
    policy: &INetFwPolicy2,
    rules: &INetFwRules,
    initial_rules: &[FirewallRule],
    added: &[FirewallRule],
    removed: &[FirewallRule],
) -> (Vec<FirewallRule>, Vec<FirewallRule>) {
    if !added.is_empty()
        && let Ok(objects) = enumerate_objects(policy)
    {
        let current: Vec<FirewallRule> = objects
            .iter()
            .map(|(_, read)| return read.clone())
            .collect();
        let selected: Vec<usize> = select_present_indices(current.as_slice(), added);
        if !selected.is_empty() {
            let mut ignored_removed: Vec<FirewallRule> = Vec::new();
            let mut ignored_reports: Vec<NameDeletionReport> = Vec::new();
            let _ = remove_selected_rules(
                rules,
                current.as_slice(),
                &objects,
                selected.as_slice(),
                &mut ignored_removed,
                &mut ignored_reports,
            );
        }
    }
    let initial_counts = counts(initial_rules);
    let after_remove = current_rules(policy).unwrap_or_default();
    let current_counts = counts(after_remove.as_slice());
    for (rule, removed_count) in counts(removed) {
        let initial: usize = initial_counts.get(&rule).copied().unwrap_or(0);
        let current: usize = current_counts.get(&rule).copied().unwrap_or(0);
        let deficit: usize = removed_count.min(initial.saturating_sub(current));
        for _ in 0..deficit {
            let _ = add_rule_object(rules, &rule);
        }
    }
    let final_rules = current_rules(policy).unwrap_or_default();
    let final_counts = counts(final_rules.as_slice());
    let mut left_added: Vec<FirewallRule> = Vec::new();
    for (rule, added_count) in counts(added) {
        let initial: usize = initial_counts.get(&rule).copied().unwrap_or(0);
        let final_count: usize = final_counts.get(&rule).copied().unwrap_or(0);
        if final_count > initial {
            for _ in 0..(final_count - initial).min(added_count) {
                left_added.push(rule.clone());
            }
        }
    }
    let mut left_removed: Vec<FirewallRule> = Vec::new();
    for (rule, removed_count) in counts(removed) {
        let initial: usize = initial_counts.get(&rule).copied().unwrap_or(0);
        let final_count: usize = final_counts.get(&rule).copied().unwrap_or(0);
        if final_count < initial {
            for _ in 0..(initial - final_count).min(removed_count) {
                left_removed.push(rule.clone());
            }
        }
    }
    return (left_added, left_removed);
}

/// What:
///     `current_rules` reads every rule in the live policy as plain firewall rules.
/// Why:
///     Verification and taking back see the rules Windows holds now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentRules(policy: INetFwPolicy2): FirewallRule[]
/// ```
fn current_rules(policy: &INetFwPolicy2) -> Result<Vec<FirewallRule>, AccessError> {
    let objects = enumerate_objects(policy)?;
    let mut rules: Vec<FirewallRule> = Vec::new();
    for (_, read) in objects {
        rules.push(read);
    }
    return Ok(rules);
}

/// What:
///     `select_present_indices` matches each value to one distinct position in `all_rules`,
///     skipping values that are not present.
/// Why:
///     A selected rule removed by another program meanwhile needs no deletion and must not fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectPresentIndices(all: FirewallRule[], values: FirewallRule[]): number[]
/// ```
pub(crate) fn select_present_indices(
    all_rules: &[FirewallRule],
    values: &[FirewallRule],
) -> Vec<usize> {
    let mut available: HashMap<&FirewallRule, Vec<usize>> = HashMap::new();
    for (index, rule) in all_rules.iter().enumerate() {
        available.entry(rule).or_default().push(index);
    }
    let mut selected: Vec<usize> = Vec::new();
    for value in values {
        if let Some(positions) = available.get_mut(value)
            && let Some(index) = positions.pop()
        {
            selected.push(index);
        }
    }
    return selected;
}

/// What:
///     `counts` counts how many times each exact plain rule appears in a list.
/// Why:
///     Multiset counts compare rules regardless of Windows' enumeration order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function counts(rules: FirewallRule[]): Map<FirewallRule, number>
/// ```
fn counts(rules: &[FirewallRule]) -> HashMap<FirewallRule, usize> {
    let mut result: HashMap<FirewallRule, usize> = HashMap::new();
    for rule in rules {
        *result.entry(rule.clone()).or_insert(0) += 1;
    }
    return result;
}

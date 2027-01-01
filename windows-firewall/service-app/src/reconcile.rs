//! What:
//!     Comparing the exact Windows rules that must exist with the rules Windows holds,
//!     changing only the service's own rules and leaving every other rule alone.
//! Why:
//!     Someone else removing or changing one of the service's rules is put right,
//!     while rules of others and older `wfwc` rules without an answer id are never touched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FirewallPlan = { additions: FirewallRule[]; removals: FirewallRule[];
//!   desiredRules: WindowsRule[]; managedRuleNamesAfter: string[];
//!   olderRuleCount: number; answerRules: boolean; conflicts: RuleConflict[] };
//! export function planReconcile(...): FirewallPlan
//! ```

/// What:
///     `std::collections::{ BTreeMap, BTreeSet }` count rules and keep names in stable order.
/// Why:
///     Windows can hold duplicate rules and its enumeration order is not stable.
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
///     `wfwc_rule_core::{ PresentFile, Rule, RuleConflict, WindowsRule, compute_windows_rules }`
///     compute the desired exact Windows rules from stored answers and present files.
/// Why:
///     The plan starts from the rule core's exact desired rules and conflicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, Rule, RuleConflict, WindowsRule, computeWindowsRules } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Rule,
    RuleConflict,
    WindowsRule,
    compute_windows_rules,
};
/// What:
///     `wfwc_windows_access::{ FirewallRule, firewall_rule_from_windows_rule, is_wfwc_rule, windows_rule_from_firewall_rule }`
///     translate between the exact rule and the plain Windows rule and mark wfwc's group.
/// Why:
///     The plan returns plain rule changes Windows can apply and recognizes only wfwc rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, firewallRuleFromWindowsRule, isWfwcRule, windowsRuleFromFirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    firewall_rule_from_windows_rule,
    is_wfwc_rule,
    windows_rule_from_firewall_rule,
};

/// What:
///     `FirewallPlan` is the smallest set of Windows rule additions and removals
///     that turns the existing rules into the desired ones,
///     plus the wanted rules,
///     owned names and older-rule count after the plan.
/// Why:
///     The driver saves the wanted state before applying and prunes owned names after success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirewallPlan = {
///   additions: FirewallRule[]; removals: FirewallRule[];
///   desired_rules: WindowsRule[]; managed_rule_names_after: string[];
///   older_rule_count: number; answer_rules: boolean; conflicts: RuleConflict[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FirewallPlan {
    /// Plain rules to add to Windows.
    pub additions: Vec<FirewallRule>,
    /// Plain rules to remove from Windows.
    pub removals: Vec<FirewallRule>,
    /// Exact desired Windows rules for the stored answers.
    pub desired_rules: Vec<WindowsRule>,
    /// Rule names the service will still own after this plan succeeds.
    pub managed_rule_names_after: Vec<String>,
    /// How many older `wfwc` rules without an answer id were left alone.
    pub older_rule_count: u32,
    /// Whether this plan changes the answer rules and therefore the wanted state.
    pub answer_rules: bool,
    /// Limited allows that a wider block hides.
    pub conflicts: Vec<RuleConflict>,
}

/// What:
///     `plan_reconcile` computes the desired Windows rules and the smallest plan against `existing`,
///     changing only wfwc rules whose names belong to this service.
/// Why:
///     The service repairs its own rules and never touches another program's rule or an older `wfwc` rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planReconcile(rules: Rule[], present: PresentFile[], managedNames: string[],
///   existing: FirewallRule[], now: number, bootId: number): FirewallPlan
/// ```
pub fn plan_reconcile(
    rules: &[Rule],
    present: &[PresentFile],
    managed_names: &[String],
    existing: &[FirewallRule],
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> FirewallPlan {
    let desired = compute_windows_rules(rules, present, now_unix_seconds, current_boot_id);
    // `BTreeSet::new()` starts the unique desired names empty.
    let mut desired_names: BTreeSet<String> = BTreeSet::new();
    for rule in &desired.rules {
        desired_names.insert(rule.name.clone());
    }
    // `BTreeSet::new()` starts the owned-name set from the previous managed names and desired names.
    let mut owned_names: BTreeSet<String> = BTreeSet::new();
    for name in managed_names {
        owned_names.insert(name.clone());
    }
    for name in &desired_names {
        owned_names.insert(name.clone());
    }
    // `BTreeMap::new()` counts how many copies of each exact desired rule are still needed.
    let mut remaining: BTreeMap<WindowsRule, usize> = BTreeMap::new();
    for rule in &desired.rules {
        let count: &mut usize = remaining.entry(rule.clone()).or_insert(0);
        *count += 1;
    }
    // `Vec::new()` starts the removal list empty.
    let mut removals: Vec<FirewallRule> = Vec::new();
    let mut older_rule_count: u32 = 0;
    for rule in existing {
        if !is_wfwc_rule(rule) {
            continue;
        }
        if !owned_names.contains(&rule.name) {
            older_rule_count = older_rule_count.saturating_add(1);
            continue;
        }
        if !rule.description.is_empty() {
            removals.push(rule.clone());
            continue;
        }
        match windows_rule_from_firewall_rule(rule) {
            Ok(exact) => {
                let needed: bool = matches!(remaining.get(&exact), Some(count) if *count > 0);
                if needed {
                    if let Some(count) = remaining.get_mut(&exact) {
                        *count -= 1;
                    }
                } else {
                    removals.push(rule.clone());
                }
            }
            Err(_) => removals.push(rule.clone()),
        }
    }
    // `Vec::new()` starts the addition list empty.
    let mut additions: Vec<FirewallRule> = Vec::new();
    for (rule, count) in remaining {
        for _ in 0..count {
            additions.push(firewall_rule_from_windows_rule(&rule, ""));
        }
    }
    let managed_rule_names_after: Vec<String> = desired_names.into_iter().collect();
    return FirewallPlan {
        additions,
        removals,
        desired_rules: desired.rules,
        managed_rule_names_after,
        older_rule_count,
        answer_rules: true,
        conflicts: desired.conflicts,
    };
}

/// What:
///     `plan_other_change` builds a plan that adds and removes rules of another program on request.
/// Why:
///     Rules of others change only through a changing request and never through reconciliation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planOtherChange(additions: FirewallRule[], removals: FirewallRule[],
///   olderRuleCount: number): FirewallPlan
/// ```
pub fn plan_other_change(
    additions: Vec<FirewallRule>,
    removals: Vec<FirewallRule>,
    older_rule_count: u32,
) -> FirewallPlan {
    // `FirewallPlan { ... }` marks this plan as not changing the answer-rule wanted state.
    return FirewallPlan {
        additions,
        removals,
        desired_rules: Vec::new(),
        managed_rule_names_after: Vec::new(),
        older_rule_count,
        answer_rules: false,
        conflicts: Vec::new(),
    };
}

/// What:
///     `mod tests` declares the sidecar test file `reconcile_tests.rs` beside `reconcile.rs`,
///     where the reconciliation controls live.
/// Why:
///     The reconciliation checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `reconcile_tests.rs` beside `reconcile.rs`.
/// ```
#[cfg(test)]
#[path = "reconcile_tests.rs"]
mod tests;

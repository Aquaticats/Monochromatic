//! What:
//!     Choosing how each batch removal removes its rules:
//!     by one namesh call for every rule of an answer,
//!     by exact netsh lines when only some rules with a name go,
//!     or by exact per-rule COM deletion.
//! Why:
//!     Windows removes rules matching one name at once through netsh,
//!     while a name shared with another program's rule must never be used,
//!     and the faster of netsh lines and exact deletion depends on how many rules go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type RemovalPlan = { nameDeletes: NameDelete[]; netshExact: NetshExact[]; exactIndices: number[] };
//! export function selectRemovalIndices(existing: FirewallRule[], removals: FirewallRule[]): number[]
//! export function planRemoval(existing: FirewallRule[], selected: number[]): RemovalPlan
//! ```

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A removal with no matching existing rule is reported with the same message as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_rule::{ FirewallRule, is_wfwc_rule }` are the plain rule and its ownership test.
/// Why:
///     A name may be used only when every existing rule with it is wfwc's own.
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
///     `std::collections::{BTreeMap, HashMap, HashSet}` group rules by name and count values deterministically.
/// Why:
///     Planning groups existing rules by case-insensitive name and matches removals to existing rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map` and `Set`.
/// ```
use std::collections::{
    BTreeMap,
    HashMap,
    HashSet,
};

/// What:
///     `NETSH_STARTUP_MS` is the measured cost of starting netsh once,
///     in milliseconds.
/// Why:
///     Choosing netsh lines over exact deletion includes this startup cost when no other netsh call is already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NETSH_STARTUP_MS = 100;
/// ```
const NETSH_STARTUP_MS: u64 = 100;
/// What:
///     `NETSH_EXACT_LINE_MS` is the measured cost of one netsh exact delete line,
///     in milliseconds.
/// Why:
///     Exact deletion of many rules is compared against writing that many netsh lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NETSH_EXACT_LINE_MS = 30;
/// ```
const NETSH_EXACT_LINE_MS: u64 = 30;
/// What:
///     `EXACT_RULE_MS` is the measured cost of one exact per-rule COM deletion,
///     in milliseconds.
/// Why:
///     The planner picks netsh lines only when their estimated cost is lower.
///     On Windows Server 2025 with about 2000 rules present,
///     deleting one rule through COM rename and Remove took about 90 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXACT_RULE_MS = 90;
/// ```
const EXACT_RULE_MS: u64 = 90;

/// What:
///     `crate::firewall_removal_criteria::{ ExactCriteria, build_exact_line, exact_criteria, safe_for_netsh_quoted }`
///     build the netsh criteria fields and exact lines for one rule.
/// Why:
///     The planner decides which rules can use exact netsh lines without naming unsafe fields itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExactCriteria, buildExactLine, exactCriteria, safeForNetshQuoted } from './firewall_removal_criteria.ts';
/// ```
use crate::firewall_removal_criteria::{
    ExactCriteria,
    build_exact_line,
    exact_criteria,
    safe_for_netsh_quoted,
};

/// What:
///     `NameDelete` removes all existing rules of one case-insensitive name with one netsh name line.
///     `indices` are the positions in the existing rule list those rules came from.
/// Why:
///     Every existing rule with the name is wfwc's own and every one of them goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NameDelete = { name: string; indices: number[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct NameDelete {
    /// The display name shared by every rule removed by this name line.
    pub name: String,
    /// Positions in the existing rule list removed by this name line.
    pub indices: Vec<usize>,
}

/// What:
///     `NetshExact` removes the rules of one exact criteria line with netsh.
///     `line` is the whole netsh delete command without the `-f` wrapper.
/// Why:
///     When only some rules with a name go,
///     an exact line can remove each selected rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NetshExact = { line: string; indices: number[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct NetshExact {
    /// The netsh delete rule command for one exact criteria set.
    pub line: String,
    /// Positions in the existing rule list removed by this line.
    pub indices: Vec<usize>,
}

/// What:
///     `RemovalPlan` is every removal split into name deletions,
///     exact netsh lines and exact COM deletions.
/// Why:
///     The Windows layer executes the plan and verifies the rules afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalPlan = { nameDeletes: NameDelete[]; netshExact: NetshExact[]; exactIndices: number[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct RemovalPlan {
    /// Groups of rules removed by one netsh name line each.
    pub name_deletes: Vec<NameDelete>,
    /// Rules removed by exact netsh criteria lines.
    pub netsh_exact: Vec<NetshExact>,
    /// Positions in the existing rule list removed one at a time by exact COM deletion.
    pub exact_indices: Vec<usize>,
}

/// What:
///     `RemovalPlan::netsh_lines` returns every netsh delete command the plan needs in one script.
///     The sibling list of exact indices is not included.
/// Why:
///     One netsh script file runs every name and exact line in a single call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// netshLines(): string[]
/// ```
impl RemovalPlan {
    /// What:
    ///     `netsh_lines` builds the command lines for the name and exact netsh parts.
    /// Why:
    ///     The Windows layer writes them into one script file for one netsh call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// netshLines(): string[]
    /// ```
    pub(crate) fn netsh_lines(&self) -> Vec<String> {
        // `Vec::new()` starts an empty list of command lines.
        let mut lines: Vec<String> = Vec::new();
        for delete in &self.name_deletes {
            lines.push(format!(
                "advfirewall firewall delete rule name=\"{}\"",
                delete.name
            ));
        }
        for exact in &self.netsh_exact {
            lines.push(exact.line.clone());
        }
        return lines;
    }
}

/// What:
///     `select_removal_indices` matches every wanted removal to a distinct existing rule by exact plain rule equality.
///     `&[FirewallRule]` lends both lists without taking ownership.
/// Why:
///     Every removal must exist before any change starts,
///     and duplicate values each match their own position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectRemovalIndices(existing: FirewallRule[], removals: FirewallRule[]): number[]
/// ```
pub(crate) fn select_removal_indices(
    existing: &[FirewallRule],
    removals: &[FirewallRule],
) -> Result<Vec<usize>, AccessError> {
    // `HashMap::new()` maps each exact rule value to its still free existing positions.
    let mut available: HashMap<&FirewallRule, Vec<usize>> = HashMap::new();
    for (index, rule) in existing.iter().enumerate() {
        available.entry(rule).or_default().push(index);
    }
    // `Vec::new()` starts an empty list of selected existing positions.
    let mut selected: Vec<usize> = Vec::new();
    for removal in removals {
        let Some(positions) = available.get_mut(removal) else {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("no rule matches the removal {:?}", removal.name),
            ));
        };
        let Some(index) = positions.pop() else {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("no rule matches the removal {:?}", removal.name),
            ));
        };
        selected.push(index);
    }
    return Ok(selected);
}

/// What:
///     `plan_removal` groups the selected existing rules by case-insensitive name and picks each removal route.
/// Why:
///     All wfwc rules of one name that all go become one netsh name call,
///     partial groups choose netsh exact lines or exact deletion by cost,
///     and any name shared with another rule never reaches netsh by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planRemoval(existing: FirewallRule[], selected: number[]): RemovalPlan
/// ```
pub(crate) fn plan_removal(
    existing: &[FirewallRule],
    selected: &[usize],
) -> RemovalPlan {
    // `HashSet::new()` makes membership in the selected positions constant time.
    let selected_set: HashSet<usize> = selected.iter().copied().collect();
    // `BTreeMap::new()` groups positions by lowercase name in stable order.
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, rule) in existing.iter().enumerate() {
        groups
            .entry(rule.name.to_lowercase())
            .or_default()
            .push(index);
    }
    // `RemovalPlan::default()` starts empty parts.
    let mut plan: RemovalPlan = RemovalPlan::default();
    for group in groups.values() {
        // `Vec::new()` starts the selected positions of this name group.
        let mut chosen: Vec<usize> = Vec::new();
        for index in group {
            if selected_set.contains(index) {
                chosen.push(*index);
            }
        }
        if chosen.is_empty() {
            continue;
        }
        // `all` checks every existing rule with this name is wfwc's own.
        let all_own: bool = group
            .iter()
            .all(|index| return is_wfwc_rule(&existing[*index]));
        if !all_own {
            plan.exact_indices.extend(chosen);
            continue;
        }
        let first_name: &str = existing[group[0]].name.as_str();
        if !safe_for_netsh_quoted(first_name) {
            plan.exact_indices.extend(chosen);
            continue;
        }
        if chosen.len() == group.len() {
            plan.name_deletes.push(NameDelete {
                name: first_name.to_string(),
                indices: group.clone(),
            });
            continue;
        }
        plan_partial_group(existing, group, &chosen, &mut plan);
    }
    plan.exact_indices.sort_unstable();
    return plan;
}

/// What:
///     `plan_partial_group` plans a wfwc-only name group where only some of its rules go.
///     Criteria buckets fully selected may use netsh exact lines;
///     mixed buckets use exact deletion;
///     the faster route is chosen per candidate by the measured cost model.
/// Why:
///     A netsh line deletes every rule matching its exact criteria,
///     so it is safe only when all of that bucket is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planPartialGroup(existing, group, chosen, plan): void
/// ```
fn plan_partial_group(
    existing: &[FirewallRule],
    group: &[usize],
    chosen: &[usize],
    plan: &mut RemovalPlan,
) {
    // `HashSet::new()` checks if one of this group's positions is selected.
    let chosen_set: HashSet<usize> = chosen.iter().copied().collect();
    // `BTreeMap::new()` groups criteria keys in stable order.
    let mut buckets: BTreeMap<ExactCriteria, Vec<usize>> = BTreeMap::new();
    for index in group {
        match exact_criteria(&existing[*index]) {
            Some(criteria) => {
                buckets.entry(criteria).or_default().push(*index);
            }
            None => {
                if chosen_set.contains(index) {
                    plan.exact_indices.push(*index);
                }
            }
        }
    }
    // `Vec::new()` starts candidate exact netsh groups for this name group.
    let mut candidates: Vec<(ExactCriteria, Vec<usize>, usize)> = Vec::new();
    for (criteria, indices) in buckets {
        // `selected_bucket` counts selected rules in this criteria bucket.
        let mut selected_bucket: Vec<usize> = Vec::new();
        for index in &indices {
            if chosen_set.contains(index) {
                selected_bucket.push(*index);
            }
        }
        if selected_bucket.is_empty() {
            continue;
        }
        if selected_bucket.len() == indices.len() {
            candidates.push((criteria, indices, selected_bucket.len()));
        } else {
            plan.exact_indices.extend(selected_bucket);
        }
    }
    if candidates.is_empty() {
        return;
    }
    // `netsh_started` says the batch already makes a netsh call for a name group.
    let netsh_started: bool = !plan.name_deletes.is_empty() || !plan.netsh_exact.is_empty();
    let startup: u64 = if netsh_started { 0 } else { NETSH_STARTUP_MS };
    let line_count: u64 = candidates.len() as u64;
    let netsh_cost: u64 = startup + line_count * NETSH_EXACT_LINE_MS;
    let mut exact_cost: u64 = 0;
    for (_, _, rules_count) in &candidates {
        exact_cost += (*rules_count as u64) * EXACT_RULE_MS;
    }
    if netsh_cost < exact_cost {
        for (criteria, indices, _) in candidates {
            let name: &str = existing[indices[0]].name.as_str();
            let line: String = build_exact_line(name, &criteria);
            plan.netsh_exact.push(NetshExact {
                line,
                indices,
            });
        }
    } else {
        for (_, indices, _) in candidates {
            plan.exact_indices.extend(indices);
        }
    }
}

/// What:
///     `expected_after_removal` returns the rule list expected after removing the selected rules.
///     It removes one copy of each wanted removal from `combined`.
/// Why:
///     The check after removal compares the actual Windows rules with this exact multiset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedAfterRemoval(combined: FirewallRule[], removals: FirewallRule[]): FirewallRule[]
/// ```
pub(crate) fn expected_after_removal(
    combined: &[FirewallRule],
    removals: &[FirewallRule],
) -> Result<Vec<FirewallRule>, AccessError> {
    // `Vec::new()` starts the expected list built by keeping unremoved copies.
    let mut expected: Vec<FirewallRule> = combined.to_vec();
    for removal in removals {
        let Some(position) = expected.iter().position(|rule| return rule == removal) else {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("no rule matches the removal {:?}", removal.name),
            ));
        };
        expected.remove(position);
    }
    return Ok(expected);
}

/// What:
///     `excess_rules` returns the rules in `left` beyond the number of equal rules in `right`.
///     `&[FirewallRule]` lends both lists without taking ownership.
/// Why:
///     Multiset differences drive both verification and taking back a failed change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excessRules(left: FirewallRule[], right: FirewallRule[]): FirewallRule[]
/// ```
pub(crate) fn excess_rules(
    left: &[FirewallRule],
    right: &[FirewallRule],
) -> Vec<FirewallRule> {
    // `HashMap::new()` counts how many copies of each rule the right side holds.
    let mut counts: HashMap<&FirewallRule, usize> = HashMap::new();
    for rule in right {
        *counts.entry(rule).or_insert(0) += 1;
    }
    let mut excess: Vec<FirewallRule> = Vec::new();
    for rule in left {
        let counter = counts.entry(rule).or_insert(0);
        if *counter > 0 {
            *counter -= 1;
        } else {
            excess.push(rule.clone());
        }
    }
    return excess;
}

/// What:
///     `same_multiset` says whether two rule lists hold equal rules with equal multiplicity in any order.
/// Why:
///     Windows yields rules in its own order,
///     so only the counts of each exact rule can be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameMultiset(left: FirewallRule[], right: FirewallRule[]): boolean
/// ```
pub(crate) fn same_multiset(
    left: &[FirewallRule],
    right: &[FirewallRule],
) -> bool {
    return excess_rules(left, right).is_empty() && excess_rules(right, left).is_empty();
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the removal planning controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_removal_plan_tests.rs` beside `firewall_removal_plan.rs`.
/// ```
#[cfg(test)]
#[path = "firewall_removal_plan_tests.rs"]
mod tests;

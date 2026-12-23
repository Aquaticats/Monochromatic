//! What:
//!     Deciding for each older wfwc rule whether new answers cover it or it stays untouched.
//! Why:
//!     Old rules are removed only when new answers cover them;
//!     every other old rule stays and carries the reason the person can read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyCoverage(...): CoverageResult
//! ```

/// What:
///     `BTreeMap` is the standard library's sorted map (owned keys,
///     a value each)
///     and `BTreeSet` its sorted unique key set;
///     their siblings are `HashMap` and `HashSet`,
///     which are hashed and unordered.
/// Why:
///     Coverage counts kept rules by reason in a `BTreeMap<String, usize>`,
///     looks up availability
///     and program decisions by key,
///     and indexes desired rules in two `BTreeSet<WindowsRule>` values,
///     so sorted keys keep the printed reason counts in one stable order.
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
///     `RuleOrigin` says whether an older Windows rule came from a folder watch,
///     a manual rule,
///     an unreadable identity or another source.
/// Why:
///     `apply_coverage` reads each old rule's origin to decide whether the rule is foreign,
///     from a watch or from a manual decision,
///     and what may remove or keep it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleOrigin } from './takeover_origin.ts';
/// ```
use crate::takeover_origin::RuleOrigin;
/// What:
///     `WatchAvailability` says whether one older folder watch was `Supported` with an action,
///     or `Unsupported` with a reason.
/// Why:
///     Coverage looks up a watch rule's availability to decide whether the watch became an answer
///     or was kept,
///     and with what reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchAvailability } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::WatchAvailability;
/// What:
///     `ProgramDecision` is one program's grouped older-rule outcome:
///     an answer,
///     kept with a reason,
///     or nothing.
/// Why:
///     Coverage looks up a manual rule's program decision to see whether the program became an answer
///     that covers the rule or was kept with its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramDecision } from './takeover_programs.ts';
/// ```
use crate::takeover_programs::ProgramDecision;
/// What:
///     `KeptRuleReport` is one kept old rule in the plan report:
///     its reason,
///     description and stored properties.
/// Why:
///     `apply_coverage` pushes one for each old rule it leaves untouched
///     so the dry-run and apply report print every kept rule with its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptRuleReport } from './takeover_report.ts';
/// ```
use crate::takeover_report::KeptRuleReport;
/// What:
///     `StoredFirewallRule` is one Windows firewall rule as plain JSON fields.
/// Why:
///     The report carries each kept rule's exact properties so a later change removes its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from './takeover_stored_rule.ts';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;
/// What:
///     `Action` is allow or block;
///     `Direction` is incoming or outgoing;
///     `Networks` is the set of network profiles a rule covers;
///     `WindowsPath` is a normalized Windows path string;
///     and `WindowsRule` is one desired Windows firewall rule.
/// Why:
///     Coverage compares `rule.direction` and `rule.action` for incoming allows,
///     keys decisions by `WindowsPath`,
///     and indexes desired `WindowsRule` values by their fields and by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, WindowsPath, WindowsRule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
    WindowsPath,
    WindowsRule,
};
/// What:
///     `FirewallRule` is the plain record of one Windows firewall rule,
///     and `windows_rule_from_firewall_rule` translates it into a desired `WindowsRule`.
/// Why:
///     Coverage translates each old rule with `windows_rule_from_firewall_rule` to match it
///     against the desired rules by fields or by name,
///     and keeps unmatched `FirewallRule` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, windowsRuleFromFirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    windows_rule_from_firewall_rule,
};

/// What:
///     `RULE_SERVICE_REASON` says an older rule is tied to one Windows service.
/// Why:
///     The new version's rules are not service-scoped,
///     so taking the rule over would widen it.
pub const RULE_SERVICE_REASON: &str = "the rule is tied to a Windows service";
/// What:
///     `RULE_DISABLED_REASON` says an older rule is switched off in Windows Firewall.
/// Why:
///     The new version never creates switched-off rules and would change behavior.
pub const RULE_DISABLED_REASON: &str = "the rule is switched off";
/// What:
///     `RULE_NETWORKS_REASON` says an older rule applies only to some networks.
/// Why:
///     The new version's rules apply on every network profile.
pub const RULE_NETWORKS_REASON: &str = "the rule applies only to some networks";
/// What:
///     `RULE_IN_ONLY_REASON` says an older rule covers only traffic coming in.
/// Why:
///     The new version makes outgoing rules for folders and programs,
///     and no answer covers an incoming-only rule.
pub const RULE_IN_ONLY_REASON: &str = "the rule only covers traffic coming in";
/// What:
///     `RULE_UNEXPRESSIBLE_REASON` says the older rule has a property the new rule shape cannot express.
/// Why:
///     Replacing it with a simpler rule would guess at its meaning.
pub const RULE_UNEXPRESSIBLE_REASON: &str =
    "the rule has properties the new version cannot express";
/// What:
///     `RULE_NOT_PROGRAM_REASON` says the older rule names no program file.
/// Why:
///     A single-program answer needs the program path the old rule was for.
pub const RULE_NOT_PROGRAM_REASON: &str = "the rule is not for a single program";
/// What:
///     `RULE_NOT_COVERED_REASON` says no new answer covers this old rule's exact fields.
/// Why:
///     Removing an uncovered rule would lose what it currently does.
pub const RULE_NOT_COVERED_REASON: &str = "the new answers do not cover this rule";
/// What:
///     `RULE_DIFFERS_REASON` says the older rule no longer matches the decision it came from.
/// Why:
///     The folder or program answer keeps the original action,
///     not a later hand edit.
pub const RULE_DIFFERS_REASON: &str = "the rule no longer matches the decision it came from";
/// What:
///     `RULE_ORPHAN_WATCH_REASON` says an older rule names a folder not in the older watch list.
/// Why:
///     No folder answer exists for a folder the watch list does not describe.
pub const RULE_ORPHAN_WATCH_REASON: &str =
    "the rule belongs to a folder that is not in the older watch list";

/// What:
///     `CoverageResult` holds the old-rule counts and which old rules removal or keeping takes.
/// Why:
///     The plan reports counts and the apply step needs the exact rules in each group.
pub struct CoverageResult {
    /// How many older wfwc rules were found,
    /// excluding rules already matching new answers.
    pub old_rules: usize,
    /// Older rules covered by new answers,
    /// removed after new rules exist.
    pub old_rules_to_remove: Vec<FirewallRule>,
    /// Older rules left untouched.
    pub old_rules_kept: Vec<FirewallRule>,
    /// One report per kept rule with its name,
    /// program and reason.
    pub kept_reports: Vec<KeptRuleReport>,
    /// Count of kept rules under each reason.
    pub kept_by_reason: BTreeMap<String, usize>,
}

/// What:
///     `networks_all` says whether a firewall rule applies on all three network profiles.
/// Why:
///     The new answer rules always use all profiles.
fn networks_all(networks: &Networks) -> bool {
    return networks.domain && networks.private && networks.public;
}

/// What:
///     `rule_fields` copies a Windows rule with an empty name so rules compare by every other field.
/// Why:
///     An older rule has the older name but can still be covered by a new rule's exact fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleFields(rule: WindowsRule): WindowsRule
/// ```
fn rule_fields(rule: &WindowsRule) -> WindowsRule {
    let mut key: WindowsRule = rule.clone();
    key.name = String::new();
    return key;
}

/// What:
///     `coverage_indexes` builds the lookup sets for desired rule fields and named new rules.
/// Why:
///     One lookup per old rule replaces checking every wanted rule for every old rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coverageIndexes(desired: WindowsRule[]): { fields: Set; named: Set }
/// ```
fn coverage_indexes(desired: &[WindowsRule]) -> (BTreeSet<WindowsRule>, BTreeSet<WindowsRule>) {
    let mut fields: BTreeSet<WindowsRule> = BTreeSet::new();
    let mut named: BTreeSet<WindowsRule> = BTreeSet::new();
    for wanted in desired {
        fields.insert(rule_fields(wanted));
        named.insert(wanted.clone());
    }
    return (fields, named);
}

/// What:
///     `uncovered_reason` explains why one supported folder or program rule is not covered.
/// Why:
///     The person sees the property that stopped replacement instead of a generic failure.
fn uncovered_reason(
    rule: &FirewallRule,
    watch_action: Option<Action>,
) -> String {
    if !rule.service_name.trim().is_empty() {
        return RULE_SERVICE_REASON.to_string();
    }
    if !rule.enabled {
        return RULE_DISABLED_REASON.to_string();
    }
    if let Some(expected) = watch_action
        && rule.action != expected
    {
        return RULE_DIFFERS_REASON.to_string();
    }
    if !networks_all(&rule.networks) {
        return RULE_NETWORKS_REASON.to_string();
    }
    if rule.direction == Direction::Incoming && rule.action == Action::Allow {
        return RULE_IN_ONLY_REASON.to_string();
    }
    if windows_rule_from_firewall_rule(rule).is_err() {
        return RULE_UNEXPRESSIBLE_REASON.to_string();
    }
    if rule.direction == Direction::Incoming {
        return RULE_IN_ONLY_REASON.to_string();
    }
    if rule.application_name.trim().is_empty() {
        return RULE_NOT_PROGRAM_REASON.to_string();
    }
    return RULE_NOT_COVERED_REASON.to_string();
}

/// What:
///     `manual_kept_reason` explains why an older single-program rule stays unchanged.
/// Why:
///     A manual rule with no answer,
///     or one no new answer covers,
///     gets the reason the person reads.
fn manual_kept_reason(
    rule: &FirewallRule,
    decision: Option<&ProgramDecision>,
) -> String {
    if !rule.service_name.trim().is_empty() {
        return RULE_SERVICE_REASON.to_string();
    }
    if !rule.enabled {
        return RULE_DISABLED_REASON.to_string();
    }
    if let Some(ProgramDecision::Kept {
        reason,
    }) = decision
    {
        return reason.clone();
    }
    if rule.direction == Direction::Incoming && rule.action == Action::Allow {
        return RULE_IN_ONLY_REASON.to_string();
    }
    if !networks_all(&rule.networks) {
        return RULE_NETWORKS_REASON.to_string();
    }
    if windows_rule_from_firewall_rule(rule).is_err() {
        return RULE_UNEXPRESSIBLE_REASON.to_string();
    }
    if rule.direction == Direction::Incoming {
        return RULE_IN_ONLY_REASON.to_string();
    }
    if rule.application_name.trim().is_empty() {
        return RULE_NOT_PROGRAM_REASON.to_string();
    }
    return RULE_NOT_COVERED_REASON.to_string();
}

/// What:
///     `apply_coverage` sorts every older wfwc rule into removed or kept with its reason.
/// Why:
///     One pass gives the plan counts and the exact old rules the apply step changes.
pub fn apply_coverage(
    old_rules: &[FirewallRule],
    origins: &[RuleOrigin],
    availability: &BTreeMap<String, WatchAvailability>,
    decisions: &BTreeMap<WindowsPath, ProgramDecision>,
    desired: &[WindowsRule],
) -> CoverageResult {
    let mut result: CoverageResult = CoverageResult {
        old_rules: 0,
        old_rules_to_remove: Vec::new(),
        old_rules_kept: Vec::new(),
        kept_reports: Vec::new(),
        kept_by_reason: BTreeMap::new(),
    };
    let indexes = coverage_indexes(desired);
    let field_set: BTreeSet<WindowsRule> = indexes.0;
    let named_set: BTreeSet<WindowsRule> = indexes.1;
    for (index, rule) in old_rules.iter().enumerate() {
        let origin: &RuleOrigin = origins.get(index).unwrap_or(&RuleOrigin::Foreign);
        if *origin == RuleOrigin::Foreign {
            continue;
        }
        let found: Option<WindowsRule> = windows_rule_from_firewall_rule(rule).ok();
        if rule.description.is_empty()
            && let Some(converted) = &found
            && named_set.contains(converted)
        {
            continue;
        }
        result.old_rules += 1;
        let mut keep_reason: Option<String> = None;
        let covered: bool = match &found {
            Some(converted) => field_set.contains(&rule_fields(converted)),
            None => false,
        };
        match origin {
            RuleOrigin::Unreadable {
                reason,
            } => keep_reason = Some(reason.clone()),
            RuleOrigin::Watch {
                watch_id,
                ..
            } => match availability.get(watch_id) {
                None => keep_reason = Some(RULE_ORPHAN_WATCH_REASON.to_string()),
                Some(WatchAvailability::Unsupported {
                    reason,
                }) => keep_reason = Some(reason.clone()),
                Some(WatchAvailability::Supported {
                    action,
                }) => {
                    if !covered {
                        keep_reason = Some(uncovered_reason(rule, Some(*action)));
                    }
                }
            },
            RuleOrigin::Manual {
                ..
            } => {
                let program: WindowsPath = WindowsPath::new(rule.application_name.trim());
                let decision: Option<&ProgramDecision> = if rule.application_name.trim().is_empty()
                {
                    None
                } else {
                    decisions.get(&program)
                };
                if matches!(decision, Some(ProgramDecision::Answer { .. })) && covered {
                    keep_reason = None;
                } else {
                    keep_reason = Some(manual_kept_reason(rule, decision));
                }
            }
            RuleOrigin::Foreign => {}
        }
        if let Some(reason) = keep_reason {
            result.old_rules_kept.push(rule.clone());
            *result.kept_by_reason.entry(reason.clone()).or_default() += 1;
            result.kept_reports.push(KeptRuleReport {
                name: rule.name.clone(),
                // `disk_case_path` spells the kept rule's program path as Windows writes it on disk.
                program: wfwc_windows_access::disk_case_path(rule.application_name.as_str()),
                reason,
                rule: Some(StoredFirewallRule::from(rule)),
            });
        } else {
            result.old_rules_to_remove.push(rule.clone());
        }
    }
    return result;
}

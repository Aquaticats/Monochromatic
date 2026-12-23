//! Controls for reconciling wanted Windows rules without touching others.

/// What:
///     `super::*` brings `Reconcile` helpers and every name of `reconcile.rs` into this test file,
///     private names included.
/// Why:
///     The controls call the reconcile planner with answers and existing rules
///     and check the resulting plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as reconcile from './reconcile.ts';
/// ```
use super::*;
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `Signature` a signer state,
///     `Target` what an answer covers and `WindowsPath` a normalized Windows path.
/// Why:
///     The controls add and remove program answers with these values
///     and compare the resulting reconcile plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Signature, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Signature,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_windows_access::WFWC_GROUP` names the grouping old wfwc rules and other rules differ by.
/// Why:
///     The tests build one older wfwc rule and one foreign rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WFWC_GROUP } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::WFWC_GROUP;

/// Builds one present file with the same found and real path.
fn present_file(path: &str) -> PresentFile {
    return PresentFile {
        path: WindowsPath::new(path),
        real_path: WindowsPath::new(path),
        signer: Signature::Unchecked,
    };
}

/// Builds one plain firewall rule for a program with a chosen group and name.
fn firewall_rule(
    name: &str,
    grouping: &str,
    program: &str,
    action: Action,
) -> FirewallRule {
    let exact: WindowsRule = WindowsRule {
        name: name.to_string(),
        direction: wfwc_rule_core::Direction::Outgoing,
        program: Some(WindowsPath::new(program)),
        action,
        protocol: wfwc_rule_core::Protocol::Any,
        local_port: None,
        remote_port: None,
        address: None,
        networks: wfwc_rule_core::Networks::ALL,
    };
    let mut rule: FirewallRule = firewall_rule_from_windows_rule(&exact, "");
    rule.grouping = grouping.to_string();
    return rule;
}

/// Builds one incoming firewall rule for a program with a chosen name and group.
fn incoming_firewall_rule(
    name: &str,
    grouping: &str,
    program: &str,
    action: Action,
) -> FirewallRule {
    let mut rule: FirewallRule = firewall_rule(name, grouping, program, action);
    rule.direction = wfwc_rule_core::Direction::Incoming;
    return rule;
}

/// A desired rule missing from Windows is added,
/// and an obsolete owned rule is removed.
#[test]
fn missing_owned_rule_is_added_and_obsolete_one_removed() {
    let rule: Rule = Rule::new(
        "answer-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let wanted_name: String = wfwc_rule_core::windows_rule_name(&rule);
    let obsolete: FirewallRule = firewall_rule(
        "wfwc answer-old block old.exe",
        WFWC_GROUP,
        r"C:\Apps\old.exe",
        Action::Block,
    );
    let plan: FirewallPlan = plan_reconcile(
        &[rule],
        &[present_file(r"C:\Apps\ace.exe")],
        &[obsolete.name.clone(), wanted_name.clone()],
        std::slice::from_ref(&obsolete),
        100,
        1,
    );
    assert_eq!(plan.additions.len(), 2);
    assert!(
        plan.additions
            .iter()
            .all(|candidate| return candidate.name == wanted_name)
    );
    assert_eq!(plan.removals, vec![obsolete]);
    assert_eq!(plan.managed_rule_names_after, vec![wanted_name]);
    assert_eq!(plan.older_rule_count, 0);
}

/// A rule of another program and an older wfwc rule are left alone and the older one is counted.
#[test]
fn other_rules_and_older_wfwc_rules_are_left_alone() {
    let foreign: FirewallRule =
        firewall_rule("Java", "Other Vendor", r"C:\Java\java.exe", Action::Allow);
    let older: FirewallRule = firewall_rule(
        "wfwc old rule",
        WFWC_GROUP,
        r"C:\Old\old.exe",
        Action::Block,
    );
    let plan: FirewallPlan =
        plan_reconcile(&[], &[], &[], &[foreign.clone(), older.clone()], 100, 1);
    assert!(plan.additions.is_empty());
    assert!(plan.removals.is_empty());
    assert_eq!(plan.older_rule_count, 1);
}

/// A rule the service owns whose properties someone changed is removed and added again.
#[test]
fn changed_owned_rule_is_replaced() {
    let rule: Rule = Rule::new(
        "answer-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let wanted_name: String = wfwc_rule_core::windows_rule_name(&rule);
    let mut changed: FirewallRule = firewall_rule(
        wanted_name.as_str(),
        WFWC_GROUP,
        r"C:\Apps\ace.exe",
        Action::Block,
    );
    changed.enabled = false;
    let plan: FirewallPlan = plan_reconcile(
        &[rule],
        &[present_file(r"C:\Apps\ace.exe")],
        std::slice::from_ref(&wanted_name),
        &[changed.clone()],
        100,
        1,
    );
    assert_eq!(plan.removals, vec![changed]);
    assert_eq!(plan.additions.len(), 2);
    assert!(
        plan.additions
            .iter()
            .all(|candidate| return candidate.name == wanted_name)
    );
}

/// An existing correct owned rule needs no change.
#[test]
fn correct_owned_rule_needs_no_change() {
    let rule: Rule = Rule::new(
        "answer-1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let wanted_name: String = wfwc_rule_core::windows_rule_name(&rule);
    let existing: FirewallRule = firewall_rule(
        wanted_name.as_str(),
        WFWC_GROUP,
        r"C:\Apps\ace.exe",
        Action::Block,
    );
    let existing_incoming: FirewallRule = incoming_firewall_rule(
        wanted_name.as_str(),
        WFWC_GROUP,
        r"C:\Apps\ace.exe",
        Action::Block,
    );
    let plan: FirewallPlan = plan_reconcile(
        &[rule],
        &[present_file(r"C:\Apps\ace.exe")],
        &[wanted_name],
        &[existing, existing_incoming],
        100,
        1,
    );
    assert!(plan.additions.is_empty());
    assert!(plan.removals.is_empty());
}

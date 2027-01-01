//! Controls for choosing name,
//! exact netsh or exact COM removal for a batch.

/// What:
///     `use super::*;` pulls every name of `firewall_removal_plan.rs` into this test module,
///     the functions `plan_removal` and `select_removal_indices` and the `FirewallRule` type
///     and any private helper.
/// Why:
///     The controls below build plain rules and check how the plan chooses name,
///     netsh or exact deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as firewallRemovalPlan from './firewall_removal_plan.ts';
/// ```
use super::*;

/// Builds one plain outgoing block rule with the given name,
/// program and group.
fn rule(
    name: &str,
    program: &str,
    grouping: &str,
) -> FirewallRule {
    // What:     `FirewallRule { ... }` is a struct literal with every field named;
    //           `.to_string()` copies each borrowed text into an owned `String`,
    //           and `String::new()` and `Vec::new()` start the empty text and list fields.
    // Why:      Only the name, program and group matter to the plan;
    //           the other fields hold Windows' defaults so the rule is well formed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, program, grouping, description: '', ... };
    // ```
    return FirewallRule {
        name: name.to_string(),
        description: String::new(),
        grouping: grouping.to_string(),
        application_name: program.to_string(),
        service_name: String::new(),
        protocol: 256,
        local_ports: String::new(),
        remote_ports: String::new(),
        local_addresses: "*".to_string(),
        remote_addresses: "*".to_string(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: wfwc_rule_core::Direction::Outgoing,
        action: wfwc_rule_core::Action::Block,
        networks: wfwc_rule_core::Networks::ALL,
        enabled: true,
        edge_traversal: false,
        edge_traversal_options: 0,
        package_id: String::new(),
        user_owner: String::new(),
        user_authorized: String::new(),
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
    };
}

/// All rules of one wfwc name that all go are removed by one name line.
#[test]
fn all_own_rules_of_one_name_use_one_name_delete() {
    // What:     `vec![...]` builds a heap list of two rules;
    //           `.as_slice()` lends the list as a read-only slice to the planner,
    //           and `&[0, 1]` lends the selected indices.
    // Why:      Both rules share one name without letter-case, so the plan may delete by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = planRemoval(existing, [0, 1]);
    // ```
    let existing: Vec<FirewallRule> = vec![
        rule("WFWC 1 block Adobe", r"C:\Adobe\a.exe", "wfwc"),
        rule("wfwc 1 block adobe", r"C:\Adobe\b.exe", "wfwc"),
    ];
    let plan = plan_removal(existing.as_slice(), &[0, 1]);
    assert_eq!(plan.name_deletes.len(), 1);
    // `plan.name_deletes[0]` indexes the first name group;
    // `.indices` is its selected positions, compared against `vec![0, 1]`.
    assert_eq!(plan.name_deletes[0].indices, vec![0, 1]);
    // `.is_empty()` checks the other two plan routes are unused.
    assert!(plan.netsh_exact.is_empty());
    assert!(plan.exact_indices.is_empty());
    // `.netsh_deletes()` renders the name delete as the exact netsh line Windows accepts,
    // with both rules it removes.
    assert_eq!(
        plan.netsh_deletes(),
        vec![NetshExact {
            line: "advfirewall firewall delete rule name=\"WFWC 1 block Adobe\"".to_string(),
            indices: vec![0, 1],
        }]
    );
}

/// Every rule that goes is named by exactly one command or by the exact deletions,
/// so that counting after a portion of the commands counts no rule twice and forgets none.
#[test]
fn the_commands_and_exact_deletions_name_every_removed_rule_once() {
    let existing: Vec<FirewallRule> = vec![
        rule("wfwc 1 block Adobe", r"C:\Adobe\a.exe", "wfwc"),
        rule("wfwc 1 block Adobe", r"C:\Adobe\b.exe", "wfwc"),
        rule("wfwc 2 allow one", r"C:\One\one.exe", "wfwc"),
        rule("wfwc 3 allow shared", r"C:\Two\own.exe", "wfwc"),
        rule("wfwc 3 allow shared", r"C:\Two\foreign.exe", "someone-else"),
    ];
    let selected: Vec<usize> = vec![0, 1, 2, 3];
    let plan = plan_removal(existing.as_slice(), selected.as_slice());
    let mut named: Vec<usize> = plan.exact_indices.clone();
    for delete in plan.netsh_deletes() {
        named.extend(delete.indices);
    }
    named.sort_unstable();
    assert_eq!(named, selected);
}

/// A foreign rule sharing a name stops the name path and deletes only the selected wfwc rule exactly.
#[test]
fn foreign_rule_with_same_name_forces_exact_deletion() {
    let existing: Vec<FirewallRule> = vec![
        rule("wfwc 1 block Adobe", r"C:\Adobe\a.exe", "wfwc"),
        rule("wfwc 1 block Adobe", r"C:\Other\b.exe", "someone-else"),
    ];
    let plan = plan_removal(existing.as_slice(), &[0]);
    assert!(plan.name_deletes.is_empty());
    assert!(plan.netsh_exact.is_empty());
    // `plan.exact_indices` holds the positions that fall back to exact COM deletion,
    // here only the selected wfwc rule.
    assert_eq!(plan.exact_indices, vec![0]);
}

/// A partial wfwc group of distinct programs chooses netsh exact lines for three rules
/// and exact COM deletion for one rule.
#[test]
fn partial_group_uses_the_cheaper_route() {
    // What:     `(0..4)` is a range of four numbers;
    //           `.map(|index| { ... })` runs the closure on each and yields the rules,
    //           and `.collect()` gathers them into the `Vec<FirewallRule>` the type names.
    // Why:      Four distinct programs make a partial group where the cheaper route must be picked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = [0, 1, 2, 3].map((i) => rule('wfwc 1 block Adobe', `C:\\Adobe\\${i}.exe`, 'wfwc'));
    // ```
    let existing: Vec<FirewallRule> = (0..4)
        .map(|index| {
            return rule(
                "wfwc 1 block Adobe",
                format!(r"C:\Adobe\{index}.exe").as_str(),
                "wfwc",
            );
        })
        .collect();
    let three = plan_removal(existing.as_slice(), &[0, 1, 2]);
    assert!(three.name_deletes.is_empty());
    // Three exact netsh lines for three rules, and no exact COM deletion.
    assert_eq!(three.netsh_exact.len(), 3);
    assert!(three.exact_indices.is_empty());
    assert_eq!(
        three.netsh_exact[0].line,
        "advfirewall firewall delete rule name=\"wfwc 1 block Adobe\" dir=out profile=any program=\"C:\\Adobe\\0.exe\" localip=any remoteip=any protocol=any"
    );
    // One rule alone goes by exact COM deletion, with no netsh line.
    let one = plan_removal(existing.as_slice(), &[0]);
    assert!(one.netsh_exact.is_empty());
    assert_eq!(one.exact_indices, vec![0]);
}

/// Rules with the same netsh criteria delete together only when all of that bucket is selected.
#[test]
fn identical_criteria_bucket_must_be_fully_selected() {
    let existing: Vec<FirewallRule> = vec![
        rule("wfwc 1 block Adobe", r"C:\Adobe\a.exe", "wfwc"),
        rule("wfwc 1 block Adobe", r"C:\Adobe\a.exe", "wfwc"),
    ];
    let one = plan_removal(existing.as_slice(), &[0]);
    assert!(one.netsh_exact.is_empty());
    assert_eq!(one.exact_indices, vec![0]);
}

/// Selecting a removal matches duplicate values to distinct existing positions.
#[test]
fn select_removal_indices_matches_duplicates_separately() {
    let existing: Vec<FirewallRule> = vec![
        rule("wfwc 1 block a.exe", r"C:\a.exe", "wfwc"),
        rule("wfwc 1 block a.exe", r"C:\a.exe", "wfwc"),
    ];
    // `.expect("...")` unwraps the `Result` of the selection into its index list.
    let selected = select_removal_indices(existing.as_slice(), existing.as_slice())
        .expect("both duplicates are selected");
    assert_eq!(selected.len(), 2);
    // `assert_ne!` checks the two selected positions differ.
    assert_ne!(selected[0], selected[1]);
    // `.expect_err("...")` unwraps the `Err` value, here the refusal error.
    let missing =
        select_removal_indices(existing.as_slice(), &[rule("other", r"C:\b.exe", "wfwc")])
            .expect_err("a missing removal is refused");
    assert_eq!(missing.operation(), "applying firewall changes");
}

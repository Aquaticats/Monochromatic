//! Controls for choosing name,
//! exact netsh or exact COM removal for a batch.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// Builds one plain outgoing block rule with the given name,
/// program and group.
fn rule(
    name: &str,
    program: &str,
    grouping: &str,
) -> FirewallRule {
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
    let existing: Vec<FirewallRule> = vec![
        rule("WFWC 1 block Adobe", r"C:\Adobe\a.exe", "wfwc"),
        rule("wfwc 1 block adobe", r"C:\Adobe\b.exe", "wfwc"),
    ];
    let plan = plan_removal(existing.as_slice(), &[0, 1]);
    assert_eq!(plan.name_deletes.len(), 1);
    assert_eq!(plan.name_deletes[0].indices, vec![0, 1]);
    assert!(plan.netsh_exact.is_empty());
    assert!(plan.exact_indices.is_empty());
    assert_eq!(
        plan.netsh_lines(),
        vec!["advfirewall firewall delete rule name=\"WFWC 1 block Adobe\""]
    );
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
    assert_eq!(plan.exact_indices, vec![0]);
}

/// A partial wfwc group of distinct programs chooses netsh exact lines for three rules
/// and exact COM deletion for one rule.
#[test]
fn partial_group_uses_the_cheaper_route() {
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
    assert_eq!(three.netsh_exact.len(), 3);
    assert!(three.exact_indices.is_empty());
    assert_eq!(
        three.netsh_exact[0].line,
        "advfirewall firewall delete rule name=\"wfwc 1 block Adobe\" dir=out profile=any program=\"C:\\Adobe\\0.exe\" localip=any remoteip=any protocol=any"
    );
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
    let selected = select_removal_indices(existing.as_slice(), existing.as_slice())
        .expect("both duplicates are selected");
    assert_eq!(selected.len(), 2);
    assert_ne!(selected[0], selected[1]);
    let missing =
        select_removal_indices(existing.as_slice(), &[rule("other", r"C:\b.exe", "wfwc")])
            .expect_err("a missing removal is refused");
    assert_eq!(missing.operation(), "applying firewall changes");
}

/// Multiset differences,
/// equality and expected lists handle duplicate values correctly.
#[test]
fn multiset_helpers_handle_duplicates() {
    let first = rule("wfwc 1 block a.exe", r"C:\\a.exe", "wfwc");
    let second = rule("wfwc 1 block a.exe", r"C:\\a.exe", "wfwc");
    let other = rule("wfwc 1 block b.exe", r"C:\\b.exe", "wfwc");
    assert_eq!(
        excess_rules(
            &[first.clone(), second.clone()],
            std::slice::from_ref(&first)
        ),
        vec![second.clone()]
    );
    assert!(same_multiset(
        &[first.clone(), second.clone()],
        &[second.clone(), first.clone()]
    ));
    assert!(!same_multiset(
        std::slice::from_ref(&first),
        &[first.clone(), second.clone()]
    ));
    let expected = expected_after_removal(
        &[first.clone(), second.clone()],
        std::slice::from_ref(&first),
    )
    .expect("one duplicate is removed");
    assert_eq!(expected, vec![second]);
    let missing =
        expected_after_removal(&[first], &[other]).expect_err("a missing removal is refused");
    assert_eq!(missing.operation(), "applying firewall changes");
}

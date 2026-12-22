//! Controls for the error a failed firewall batch returns when taking back fails too.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// Builds a plain firewall rule with only the fields the tests read.
fn named_rule(name: &str) -> FirewallRule {
    return FirewallRule {
        name: name.to_string(),
        description: String::new(),
        grouping: "wfwc".to_string(),
        application_name: String::new(),
        service_name: String::new(),
        protocol: 6,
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

/// Without leftover rules the first error comes back unchanged.
#[test]
fn clean_rollback_keeps_first_error() {
    let first = AccessError::with_code(
        "INetFwRule::SetLocalPorts",
        -2147024809,
        "bad port".to_string(),
    );
    let result = rollback_failure(first.clone(), &[], &[]);
    assert_eq!(result.operation(), "INetFwRule::SetLocalPorts");
    assert_eq!(result.message(), "bad port");
    assert_eq!(result.code(), Some(-2147024809));
}

/// Leftover added and removed rules are both named in the returned message.
#[test]
fn leftovers_are_named_after_the_first_message() {
    let first = AccessError::with_code("INetFwRules::Add", -2147024891, "denied".to_string());
    let added = vec![named_rule("rule-added")];
    let removed = vec![named_rule("rule-removed")];
    let result = rollback_failure(first, added.as_slice(), removed.as_slice());
    assert_eq!(result.operation(), "INetFwRules::Add");
    assert_eq!(result.code(), Some(-2147024891));
    assert!(result.message().starts_with("denied; "));
    assert!(result.message().contains("rules left added: rule-added"));
    assert!(
        result
            .message()
            .contains("rules left removed: rule-removed")
    );
}

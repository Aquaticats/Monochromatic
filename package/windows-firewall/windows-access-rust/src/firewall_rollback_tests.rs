//! Controls for the error a failed firewall batch returns when taking back fails too.

/// What:
///     `use super::*;` pulls every name of `firewall_rollback.rs` into this test module,
///     the function `rollback_failure`,
///     the `AccessError` type and the `FirewallRule` type
///     and any private helper.
/// Why:
///     The controls below hand leftover rule lists to the rollback error builder and read its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as firewallRollback from './firewall_rollback.ts';
/// ```
use super::*;

/// Builds a plain firewall rule with only the fields the tests read.
fn named_rule(name: &str) -> FirewallRule {
    // `FirewallRule { ... }` names every field;
    // `.to_string()` copies the borrowed name into an owned `String`,
    // and `String::new()` and `Vec::new()` start the empty fields.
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
    // What:     `AccessError::with_code(operation, code, message)` builds an error value;
    //           `.to_string()` copies the borrowed message into owned text.
    // Why:      The test checks that a rollback with no leftovers changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = AccessError.withCode('INetFwRule::SetLocalPorts', -2147024809, 'bad port');
    // ```
    let first = AccessError::with_code(
        "INetFwRule::SetLocalPorts",
        -2147024809,
        "bad port".to_string(),
    );
    // `.clone()` makes an owned duplicate of the error;
    // `&[]` lends two empty slices for the added and removed leftovers.
    let result = rollback_failure(first.clone(), &[], &[]);
    assert_eq!(result.operation(), "INetFwRule::SetLocalPorts");
    assert_eq!(result.message(), "bad port");
    // `Some(-2147024809)` wraps the code in `Option` for the `Option<i32>` accessor.
    assert_eq!(result.code(), Some(-2147024809));
}

/// Leftover added and removed rules are both named in the returned message.
#[test]
fn leftovers_are_named_after_the_first_message() {
    let first = AccessError::with_code("INetFwRules::Add", -2147024891, "denied".to_string());
    let added = vec![named_rule("rule-added")];
    let removed = vec![named_rule("rule-removed")];
    // `.as_slice()` lends each list of rules as a slice.
    let result = rollback_failure(first, added.as_slice(), removed.as_slice());
    assert_eq!(result.operation(), "INetFwRules::Add");
    assert_eq!(result.code(), Some(-2147024891));
    // `.starts_with` checks the message opens with the first Windows message;
    // `.contains` checks each leftover clause appears anywhere in it.
    assert!(result.message().starts_with("denied; "));
    assert!(result.message().contains("rules left added: rule-added"));
    assert!(
        result
            .message()
            .contains("rules left removed: rule-removed")
    );
}

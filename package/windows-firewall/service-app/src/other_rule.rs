//! What:
//!     Translation between the message's serializable `OtherRule`
//!     and the Windows access crate's plain `FirewallRule`.
//! Why:
//!     A person changing or deleting someone else's rule states every property over the pipe,
//!     while the Windows code exchanges `FirewallRule` values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function firewallRuleFromOther(rule: OtherRule): FirewallRule
//! export function otherRuleFromFirewall(rule: FirewallRule): OtherRule
//! ```

/// What:
///     `wfwc_service_messages::OtherRule` is every property of another program's rule as message data.
/// Why:
///     The changing channel carries it with all properties the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;
/// What:
///     `wfwc_windows_access::FirewallRule` is every property of one rule as plain values.
/// Why:
///     The Windows firewall functions read and change rules through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `firewall_rule_from_other` builds the plain Windows rule from one message rule.
/// Why:
///     Deleting or changing another rule compares and applies the same property values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallRuleFromOther(rule: OtherRule): FirewallRule
/// ```
pub fn firewall_rule_from_other(rule: &OtherRule) -> FirewallRule {
    // `disk_case_path` spells the program path as Windows writes it on disk.
    let application_name: String =
        wfwc_windows_access::disk_case_path(rule.application_name.as_str());
    // `FirewallRule { ... }` copies every named message field into the Windows rule.
    return FirewallRule {
        name: rule.name.clone(),
        description: rule.description.clone(),
        grouping: rule.grouping.clone(),
        application_name,
        service_name: rule.service_name.clone(),
        protocol: rule.protocol,
        local_ports: rule.local_ports.clone(),
        remote_ports: rule.remote_ports.clone(),
        local_addresses: rule.local_addresses.clone(),
        remote_addresses: rule.remote_addresses.clone(),
        icmp_types_and_codes: rule.icmp_types_and_codes.clone(),
        interface_types: rule.interface_types.clone(),
        interfaces: rule.interfaces.clone(),
        direction: rule.direction,
        action: rule.action,
        networks: rule.networks,
        enabled: rule.enabled,
        edge_traversal: rule.edge_traversal,
        edge_traversal_options: rule.edge_traversal_options,
        package_id: rule.package_id.clone(),
        user_owner: rule.user_owner.clone(),
        user_authorized: rule.user_authorized.clone(),
        remote_users_authorized: rule.remote_users_authorized.clone(),
        remote_machines_authorized: rule.remote_machines_authorized.clone(),
        secure_flags: rule.secure_flags,
    };
}

/// What:
///     `other_rule_from_firewall` builds the serializable message rule from one Windows rule.
/// Why:
///     Undo remembers a deleted or changed other rule across a restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleFromFirewall(rule: FirewallRule): OtherRule
/// ```
pub fn other_rule_from_firewall(rule: &FirewallRule) -> OtherRule {
    // `disk_case_path` spells the program path as Windows writes it on disk.
    let application_name: String =
        wfwc_windows_access::disk_case_path(rule.application_name.as_str());
    // `OtherRule { ... }` copies every named Windows rule field into the message value.
    return OtherRule {
        name: rule.name.clone(),
        description: rule.description.clone(),
        grouping: rule.grouping.clone(),
        managed: false,
        application_name,
        service_name: rule.service_name.clone(),
        protocol: rule.protocol,
        local_ports: rule.local_ports.clone(),
        remote_ports: rule.remote_ports.clone(),
        local_addresses: rule.local_addresses.clone(),
        remote_addresses: rule.remote_addresses.clone(),
        icmp_types_and_codes: rule.icmp_types_and_codes.clone(),
        interface_types: rule.interface_types.clone(),
        interfaces: rule.interfaces.clone(),
        direction: rule.direction,
        action: rule.action,
        networks: rule.networks,
        enabled: rule.enabled,
        edge_traversal: rule.edge_traversal,
        edge_traversal_options: rule.edge_traversal_options,
        package_id: rule.package_id.clone(),
        user_owner: rule.user_owner.clone(),
        user_authorized: rule.user_authorized.clone(),
        remote_users_authorized: rule.remote_users_authorized.clone(),
        remote_machines_authorized: rule.remote_machines_authorized.clone(),
        secure_flags: rule.secure_flags,
    };
}

/// What:
///     `mod tests` declares the sidecar test file `other_rule_tests.rs` beside `other_rule.rs`,
///     where the translation controls live.
/// Why:
///     The translation checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `other_rule_tests.rs` beside `other_rule.rs`.
/// ```
#[cfg(test)]
#[path = "other_rule_tests.rs"]
mod tests;

//! What:
//!     A JSON-serializable copy of one plain Windows firewall rule for the takeover journal.
//! Why:
//!     Rollback after a kill needs the exact removed older rules,
//!     including properties the exact rule shape cannot express.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type StoredFirewallRule = { ...same fields as FirewallRule... };
//! ```

/// What:
///     `Serialize` turns a value into JSON and `Deserialize` builds it back from JSON;
///     both come from the derive attribute `#[derive(..., Serialize, Deserialize)]`.
/// Why:
///     `StoredFirewallRule` derives both so the journal stores each removed rule as plain JSON
///     and reads it back on rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `Action` is allow or block,
///     `Direction` is incoming or outgoing,
///     and `Networks` is the set of network profiles a rule covers.
/// Why:
///     `StoredFirewallRule` stores those three fields of an older rule in these shared rule-core types,
///     and both `From` conversions map them back and forth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
};
/// What:
///     `FirewallRule` is the plain record of one Windows firewall rule.
/// Why:
///     The `From` conversions translate between `StoredFirewallRule` and the `FirewallRule`
///     that the Windows firewall calls take and return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `StoredFirewallRule` mirrors every field of `FirewallRule` for JSON storage.
/// Why:
///     The journal restores removed older rules exactly when rolling back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredFirewallRule = { name: string; description: string; grouping: string;
///   application_name: string; service_name: string; protocol: number;
///   local_ports: string; remote_ports: string; local_addresses: string;
///   remote_addresses: string; icmp_types_and_codes: string; interface_types: string;
///   interfaces: string[]; direction: Direction; action: Action; networks: Networks;
///   enabled: boolean; edge_traversal: boolean; edge_traversal_options: number;
///   package_id: string; user_owner: string; user_authorized: string;
///   remote_users_authorized: string; remote_machines_authorized: string;
///   secure_flags: number };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StoredFirewallRule {
    /// The rule's display name.
    pub name: String,
    /// The description shown in Windows' firewall dialogs.
    pub description: String,
    /// The rule's group.
    pub grouping: String,
    /// The exact program file the rule names,
    /// or empty.
    pub application_name: String,
    /// The Windows service name the rule is limited to,
    /// or empty.
    pub service_name: String,
    /// The IP protocol number.
    pub protocol: i32,
    /// This PC's ports as Windows writes them,
    /// or empty.
    pub local_ports: String,
    /// The other side's ports as Windows writes them,
    /// or empty.
    pub remote_ports: String,
    /// This PC's addresses as Windows writes them.
    pub local_addresses: String,
    /// The other side's addresses as Windows writes them.
    pub remote_addresses: String,
    /// ICMP types and codes as Windows writes them,
    /// or empty.
    pub icmp_types_and_codes: String,
    /// The interface kinds as Windows writes them.
    pub interface_types: String,
    /// The named network adapters the rule is limited to.
    pub interfaces: Vec<String>,
    /// Whether the rule covers traffic leaving or arriving at this PC.
    pub direction: Direction,
    /// Whether the rule allows or blocks matching traffic.
    pub action: Action,
    /// The network profiles the rule applies to.
    pub networks: Networks,
    /// Whether Windows enforces the rule.
    pub enabled: bool,
    /// Whether unsolicited traffic may cross a router to reach this program.
    pub edge_traversal: bool,
    /// The finer edge traversal setting Windows stores.
    pub edge_traversal_options: i32,
    /// The Store app package the rule is limited to,
    /// or empty.
    pub package_id: String,
    /// The account that owns the rule,
    /// or empty.
    pub user_owner: String,
    /// Accounts the rule applies to,
    /// or empty.
    pub user_authorized: String,
    /// Remote users the rule applies to,
    /// or empty.
    pub remote_users_authorized: String,
    /// Remote machines the rule applies to,
    /// or empty.
    pub remote_machines_authorized: String,
    /// The connection security level the rule requires,
    /// or zero.
    pub secure_flags: i32,
}

/// What:
///     `From<&FirewallRule>` copies a Windows firewall rule into its journal form.
/// Why:
///     Removed old rules are saved as plain JSON fields before the rules change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromFirewallRule(rule: FirewallRule): StoredFirewallRule
/// ```
impl From<&FirewallRule> for StoredFirewallRule {
    /// What:
    ///     `from` copies every field of one old firewall rule.
    /// Why:
    ///     Rollback restores the rule with the exact fields it had before removal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from(rule: FirewallRule): StoredFirewallRule
    /// ```
    fn from(rule: &FirewallRule) -> Self {
        return Self {
            name: rule.name.clone(),
            description: rule.description.clone(),
            grouping: rule.grouping.clone(),
            application_name: rule.application_name.clone(),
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
}

/// What:
///     `From<&StoredFirewallRule>` rebuilds the Windows firewall rule for rollback.
/// Why:
///     Removed old rules return to Windows unchanged when a takeover rolls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromStoredFirewallRule(rule: StoredFirewallRule): FirewallRule
/// ```
impl From<&StoredFirewallRule> for FirewallRule {
    /// What:
    ///     `from` copies every stored field back into one firewall rule.
    /// Why:
    ///     The rule added back on rollback matches the rule removed earlier.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from(rule: StoredFirewallRule): FirewallRule
    /// ```
    fn from(rule: &StoredFirewallRule) -> Self {
        return Self {
            name: rule.name.clone(),
            description: rule.description.clone(),
            grouping: rule.grouping.clone(),
            application_name: rule.application_name.clone(),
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
}

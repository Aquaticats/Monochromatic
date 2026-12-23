//! What:
//!     The plain serializable shape of one rule made by Windows or another program.
//! Why:
//!     The message types file is long already,
//!     and changing or deleting such a rule needs every property the person saw.

/// What:
///     `serde::{ Deserialize, Serialize }` turn the rule value into JSON and build it back.
/// Why:
///     A rule crosses a named pipe as JSON text.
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
///     `wfwc_rule_core::Direction` says whether traffic leaves or arrives at this PC.
/// Why:
///     One field of another program's rule is its direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Direction;

/// What:
///     `OtherRule` is every property of one Windows Firewall rule made by Windows or another program,
///     as plain serializable values.
///     Its sibling is the rule's display name alone,
///     which cannot prove the same rule is still there.
/// Why:
///     Changing or deleting someone else's rule must state every property the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRule = { name: string; description: string; grouping: string; managed: boolean;
///   application_name: string; service_name: string; protocol: number;
///   local_ports: string; remote_ports: string; local_addresses: string;
///   remote_addresses: string; icmp_types_and_codes: string; interface_types: string;
///   interfaces: string[]; direction: Direction; action: Action; networks: Networks;
///   enabled: boolean; edge_traversal: boolean; edge_traversal_options: number;
///   package_id: string; user_owner: string; user_authorized: string;
///   remote_users_authorized: string; remote_machines_authorized: string;
///   secure_flags: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OtherRule {
    /// The rule's display name.
    pub name: String,
    /// The description shown in Windows' firewall dialogs.
    pub description: String,
    /// The rule's group.
    pub grouping: String,
    /// What:
    ///     Whether whoever manages this PC set this rule in the policy store.
    /// Why:
    ///     A policy rule cannot be deleted or changed here,
    ///     and allowing changes nothing while it blocks.
    #[serde(default)]
    pub managed: bool,
    /// The exact program file,
    /// or empty for a port-only rule.
    pub application_name: String,
    /// The Windows service name the rule is limited to,
    /// or empty.
    pub service_name: String,
    /// The IP protocol number.
    pub protocol: i32,
    /// This PC's ports as Windows writes them.
    pub local_ports: String,
    /// The other side's ports as Windows writes them.
    pub remote_ports: String,
    /// This PC's addresses as Windows writes them.
    pub local_addresses: String,
    /// The other side's addresses as Windows writes them.
    pub remote_addresses: String,
    /// ICMP types and codes as Windows writes them.
    pub icmp_types_and_codes: String,
    /// The interface kinds as Windows writes them.
    pub interface_types: String,
    /// The named network adapters the rule is limited to.
    pub interfaces: Vec<String>,
    /// Whether traffic leaves or arrives at this PC.
    pub direction: Direction,
    /// Whether the rule allows or blocks.
    pub action: wfwc_rule_core::Action,
    /// The network profiles the rule applies to.
    pub networks: wfwc_rule_core::Networks,
    /// Whether Windows enforces the rule.
    pub enabled: bool,
    /// Whether unsolicited traffic may cross a router.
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
    /// as a security descriptor.
    pub user_authorized: String,
    /// Remote users the rule applies to.
    pub remote_users_authorized: String,
    /// Remote machines the rule applies to.
    pub remote_machines_authorized: String,
    /// The connection security level the rule requires.
    pub secure_flags: i32,
}

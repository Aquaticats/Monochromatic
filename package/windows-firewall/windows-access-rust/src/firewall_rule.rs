//! What:
//!     The plain firewall rule Windows holds and the two-way translation with the rule core's exact `WindowsRule`.
//! Why:
//!     Windows Firewall properties include ones an exact `WindowsRule` cannot express,
//!     and a rule with one of those must never be called equal to a `WindowsRule`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FirewallRule = { name: string; description: string; grouping: string; applicationName: string; ... };
//! export function firewallRuleFromWindowsRule(rule: WindowsRule, name: string, description: string): FirewallRule
//! export function windowsRuleFromFirewallRule(rule: FirewallRule): WindowsRule
//! export function firewallRuleMatchesWindowsRule(rule: FirewallRule, wanted: WindowsRule): boolean
//! export function isWfwcRule(rule: FirewallRule): boolean
//! ```

/// What:
///     `crate::firewall_address::canonical_address` turns one address token into the
///     spelling both writing and reading Windows rules use.
/// Why:
///     Windows rewrites IPv4 hosts,
///     IPv6 hosts and LocalSubnet case when a rule is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { canonicalAddress } from './firewall_address.ts';
/// ```
use crate::firewall_address::canonical_address;
/// What:
///     `crate::firewall_protocol::{ protocol_from_number, protocol_number }`
///     map between the rule core's protocol enum and Windows' numeric protocol.
/// Why:
///     Windows stores a protocol number while the exact Windows rule uses the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { protocolFromNumber, protocolNumber } from './firewall_protocol.ts';
/// ```
use crate::firewall_protocol::{
    protocol_from_number,
    protocol_number,
};
/// What:
///     `std::fmt::{ Display, Formatter }` write `RuleNotExpressible` as text.
/// Why:
///     A caller can show which firewall rule property has no `WindowsRule` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class overrides `toString()`.
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks, Protocol, WindowsPath, WindowsRule }`
///     are the rule core's exact Windows rule pieces.
/// Why:
///     Translation converts between those exact rules and the plain firewall rule Windows stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, Protocol, WindowsPath, WindowsRule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
    Protocol,
    WindowsPath,
    WindowsRule,
};

/// What:
///     `WFWC_GROUP` is the `Grouping` value wfwc puts on every rule it creates.
/// Why:
///     One string compare separates wfwc's own rules from every other rule on the PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WFWC_GROUP = "wfwc";
/// ```
pub const WFWC_GROUP: &str = "wfwc";
/// What:
///     `PROTOCOL_ANY` is Windows Firewall's protocol number for any protocol.
///     Its siblings `PROTOCOL_TCP` and `PROTOCOL_UDP` name the two protocols a port can use.
/// Why:
///     `INetFwRule.Protocol` stores numbers,
///     not an enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROTOCOL_ANY = 256;
/// ```
pub const PROTOCOL_ANY: i32 = 256;
/// What:
///     `PROTOCOL_TCP` is Windows Firewall's number for TCP.
/// Why:
///     A TCP rule stores 6 in `INetFwRule.Protocol`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROTOCOL_TCP = 6;
/// ```
pub const PROTOCOL_TCP: i32 = 6;
/// What:
///     `PROTOCOL_UDP` is Windows Firewall's number for UDP.
/// Why:
///     A UDP rule stores 17 in `INetFwRule.Protocol`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROTOCOL_UDP = 17;
/// ```
pub const PROTOCOL_UDP: i32 = 17;
/// What:
///     `PROFILE_DOMAIN_BIT` is the Windows bit for the domain network profile.
///     Its siblings `PROFILE_PRIVATE_BIT` and `PROFILE_PUBLIC_BIT` name the other two profiles.
/// Why:
///     A rule's `Profiles` property is a bit mask of these bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROFILE_DOMAIN_BIT = 1;
/// ```
const PROFILE_DOMAIN_BIT: i32 = 1;
/// What:
///     `PROFILE_PRIVATE_BIT` is the Windows bit for the private network profile.
/// Why:
///     A visitors rule applies only to this profile and the local subnet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROFILE_PRIVATE_BIT = 2;
/// ```
const PROFILE_PRIVATE_BIT: i32 = 2;
/// What:
///     `PROFILE_PUBLIC_BIT` is the Windows bit for the public network profile.
/// Why:
///     Program and folder rules apply on this profile too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROFILE_PUBLIC_BIT = 4;
/// ```
const PROFILE_PUBLIC_BIT: i32 = 4;
/// What:
///     `PROFILE_ALL_BITS` is Windows Firewall's documented all-profiles sentinel `0x7FFFFFFF`.
/// Why:
///     Writing the sentinel keeps a rule on every profile if Windows adds a fourth profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROFILE_ALL_BITS = 0x7fffffff;
/// ```
const PROFILE_ALL_BITS: i32 = 0x7FFF_FFFF;
/// What:
///     `DEFAULT_LOCAL_ADDRESSES` is `*`,
///     which Windows returns for a rule with no local address limit.
/// Why:
///     A fresh rule holds this text,
///     and translation treats it as no limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOCAL_ADDRESSES = "*";
/// ```
const DEFAULT_LOCAL_ADDRESSES: &str = "*";
/// What:
///     `DEFAULT_REMOTE_ADDRESSES` is `*`,
///     which Windows returns for a rule with no remote address limit.
/// Why:
///     A fresh rule holds this text,
///     and translation treats it as no limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_REMOTE_ADDRESSES = "*";
/// ```
const DEFAULT_REMOTE_ADDRESSES: &str = "*";
/// What:
///     `DEFAULT_INTERFACE_TYPES` is `All`,
///     which Windows returns for a rule with no interface-kind limit.
/// Why:
///     A fresh rule holds this text,
///     and translation treats it as no limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_INTERFACE_TYPES = "All";
/// ```
const DEFAULT_INTERFACE_TYPES: &str = "All";

/// What:
///     `FirewallRule` is every property of one Windows Firewall rule,
///     in plain values,
///     with no COM object inside.
///     Its sibling is `WindowsRule`,
///     which holds only the exact fields wfwc decides.
/// Why:
///     Reading all properties lets a deleted rule be put back exactly as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirewallRule = {
///   name: string; description: string; grouping: string;
///   applicationName: string; serviceName: string; protocol: number;
///   localPorts: string; remotePorts: string; localAddresses: string; remoteAddresses: string;
///   icmpTypesAndCodes: string; interfaceTypes: string; interfaces: string[];
///   direction: Direction; action: Action; networks: Networks; enabled: boolean;
///   edgeTraversal: boolean; edgeTraversalOptions: number;
///   packageId: string; userOwner: string; userAuthorized: string;
///   remoteUsersAuthorized: string; remoteMachinesAuthorized: string; secureFlags: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FirewallRule {
    /// The rule's display name.
    pub name: String,
    /// The description shown in Windows' firewall dialogs.
    pub description: String,
    /// The rule's group;
    /// `WFWC_GROUP` marks rules wfwc made.
    pub grouping: String,
    /// The exact program file the rule names,
    /// or empty for a port-only rule.
    pub application_name: String,
    /// The Windows service name the rule is limited to,
    /// or empty.
    pub service_name: String,
    /// The IP protocol number,
    /// such as `PROTOCOL_TCP` or `PROTOCOL_ANY`.
    pub protocol: i32,
    /// This PC's ports as Windows writes them,
    /// such as `25565` or `80,443`.
    pub local_ports: String,
    /// The other side's ports as Windows writes them,
    /// or empty.
    pub remote_ports: String,
    /// This PC's addresses as Windows writes them,
    /// normally `*`.
    pub local_addresses: String,
    /// The other side's addresses as Windows writes them,
    /// normally `*`.
    pub remote_addresses: String,
    /// ICMP types and codes as Windows writes them,
    /// or empty.
    pub icmp_types_and_codes: String,
    /// The interface kinds as Windows writes them,
    /// normally `All`.
    pub interface_types: String,
    /// The named network adapters the rule is limited to,
    /// empty for all adapters.
    pub interfaces: Vec<String>,
    /// Whether the rule covers traffic leaving or arriving at this PC.
    pub direction: Direction,
    /// Whether the rule allows or blocks matching traffic.
    pub action: Action,
    /// The network profiles the rule applies to.
    pub networks: Networks,
    /// Whether Windows enforces the rule.
    pub enabled: bool,
    /// Whether unsolicited traffic may cross a router to reach this rule's program.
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
    /// as a security descriptor,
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
///     `RuleNotExpressible` names one firewall rule property that has no field in `WindowsRule`.
///     Its sibling is a bare string,
///     which would not say the property has no `WindowsRule` field.
/// Why:
///     A rule with such a property must be refused as unequal instead of compared loosely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RuleNotExpressible extends Error { readonly property: string; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleNotExpressible {
    /// The name of the properties Windows holds that `WindowsRule` cannot express.
    property: &'static str,
}

/// The accessor and text of `RuleNotExpressible`.
impl RuleNotExpressible {
    /// What:
    ///     `new` builds the refusal for one unexpressible property name.
    /// Why:
    ///     Sibling modules refuse a property without reaching into the private field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RuleNotExpressible(property: string)
    /// ```
    pub(crate) fn new(property: &'static str) -> Self {
        return Self {
            property,
        };
    }

    /// What:
    ///     `property` lends the name of the property that cannot be expressed.
    /// Why:
    ///     Tests and callers can tell which part of a rule stopped the translation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// property(): string
    /// ```
    pub fn property(&self) -> &'static str {
        return self.property;
    }
}

/// What:
///     `impl Display for RuleNotExpressible` writes why a rule cannot be compared as a `WindowsRule`.
/// Why:
///     A person reading the failure sees which property is outside wfwc's exact rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string { return `WindowsRule cannot express ${this.property}`; }
/// ```
impl Display for RuleNotExpressible {
    /// What:
    ///     `fmt` writes the property name into the caller's formatter.
    /// Why:
    ///     It avoids allocating a temporary string for each display.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fmt(f: Formatter): Result
    /// ```
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(f, "WindowsRule cannot express {}", self.property);
    }
}

/// What:
///     `impl std::error::Error for RuleNotExpressible` marks the refusal as a standard error.
/// Why:
///     Callers can use `?` beside other standard errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // extends Error already satisfies the standard shape.
/// ```
impl std::error::Error for RuleNotExpressible {}

/// What:
///     `is_wfwc_rule` says whether a firewall rule carries wfwc's group tag.
///     `bool` gives the answer directly;
///     its sibling `Option<bool>` would need a reason for absence.
/// Why:
///     Reading all rules must tell wfwc's own rules from every other rule on the PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWfwcRule(rule: FirewallRule): boolean { return rule.grouping === "wfwc"; }
/// ```
pub fn is_wfwc_rule(rule: &FirewallRule) -> bool {
    return rule.grouping == WFWC_GROUP;
}

/// What:
///     `networks_profile_mask` turns the rule core's network set into Windows' profile bit mask.
///     `i32` matches `INetFwRule.Profiles`;
///     its siblings `u32` and `u64` would not match the COM property width.
/// Why:
///     Writing a rule sets `Profiles` from the network set the rule core decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function networksProfileMask(networks: Networks): number
/// ```
pub fn networks_profile_mask(networks: Networks) -> i32 {
    if networks.domain && networks.private && networks.public {
        return PROFILE_ALL_BITS;
    }
    // `let mut` starts a zero mask and ORs in each selected profile bit.
    let mut mask: i32 = 0;
    if networks.domain {
        mask |= PROFILE_DOMAIN_BIT;
    }
    if networks.private {
        mask |= PROFILE_PRIVATE_BIT;
    }
    if networks.public {
        mask |= PROFILE_PUBLIC_BIT;
    }
    return mask;
}

/// What:
///     `networks_from_profile_mask` turns Windows' profile bit mask back into the rule core's network set,
///     refusing bits `Networks` cannot name.
/// Why:
///     A rule limited to an unknown profile cannot be compared with a `WindowsRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function networksFromProfileMask(mask: number): Networks
/// ```
pub fn networks_from_profile_mask(mask: i32) -> Result<Networks, RuleNotExpressible> {
    if mask == PROFILE_ALL_BITS {
        return Ok(Networks {
            domain: true,
            private: true,
            public: true,
        });
    }
    let known: i32 = PROFILE_DOMAIN_BIT | PROFILE_PRIVATE_BIT | PROFILE_PUBLIC_BIT;
    if mask & !known != 0 {
        return Err(RuleNotExpressible {
            property: "profiles",
        });
    }
    return Ok(Networks {
        domain: mask & PROFILE_DOMAIN_BIT != 0,
        private: mask & PROFILE_PRIVATE_BIT != 0,
        public: mask & PROFILE_PUBLIC_BIT != 0,
    });
}

/// What:
///     `single_port` reads an empty port text as no limit,
///     or one decimal port number from 0 to 65535,
///     refusing lists and ranges.
///     `Option<u16>` is a port or no limit;
///     its sibling `u16` would need a sentinel port.
/// Why:
///     `WindowsRule` holds one port number,
///     while Windows stores comma lists and ranges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singlePort(text: string, property: string): number | undefined
/// ```
fn single_port(
    text: &str,
    property: &'static str,
) -> Result<Option<u16>, RuleNotExpressible> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    // `parse` accepts only digits for `u16`; lists, ranges and names fail and are refused.
    return match trimmed.parse::<u16>() {
        Ok(port) => Ok(Some(port)),
        Err(_) => Err(RuleNotExpressible {
            property,
        }),
    };
}

/// What:
///     `single_address` reads Windows' address text as no limit (`*` or empty) or one address token,
///     refusing comma lists.
///     `Option<String>` owns the one address;
///     its sibling `&str` could not borrow from a trimmed temporary.
/// Why:
///     `WindowsRule.address` holds one other-side address or none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleAddress(text: string): string | undefined
/// ```
fn single_address(text: &str) -> Result<Option<String>, RuleNotExpressible> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() || trimmed == DEFAULT_REMOTE_ADDRESSES {
        return Ok(None);
    }
    if trimmed.contains(',') || trimmed.chars().any(char::is_whitespace) {
        return Err(RuleNotExpressible {
            property: "remote_addresses",
        });
    }
    return Ok(Some(canonical_address(trimmed)));
}

/// What:
///     `firewall_rule_from_windows_rule` builds the plain firewall rule for one exact `WindowsRule`,
///     ready to add to Windows,
///     with every property Windows must hold for wfwc's rule.
///     Its name is the answer name the exact Windows rule carries.
/// Why:
///     The Windows side adds only exact rules the rule core decided,
///     and translation fills every property Windows requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallRuleFromWindowsRule(rule: WindowsRule, description: string): FirewallRule
/// ```
pub fn firewall_rule_from_windows_rule(
    rule: &WindowsRule,
    description: &str,
) -> FirewallRule {
    // A port chooses its text; no port leaves the field empty as a fresh rule has it.
    let local_ports: String = match rule.local_port {
        Some(port) => port.to_string(),
        None => String::new(),
    };
    let remote_ports: String = match rule.remote_port {
        Some(port) => port.to_string(),
        None => String::new(),
    };
    let application_name: String = match &rule.program {
        Some(path) => path.as_str().to_string(),
        None => String::new(),
    };
    let remote_addresses: String = match &rule.address {
        Some(address) => canonical_address(address.as_str()),
        None => DEFAULT_REMOTE_ADDRESSES.to_string(),
    };
    return FirewallRule {
        name: rule.name.clone(),
        description: description.to_string(),
        grouping: WFWC_GROUP.to_string(),
        application_name,
        service_name: String::new(),
        protocol: protocol_number(rule.protocol),
        local_ports,
        remote_ports,
        local_addresses: DEFAULT_LOCAL_ADDRESSES.to_string(),
        remote_addresses,
        icmp_types_and_codes: String::new(),
        interface_types: DEFAULT_INTERFACE_TYPES.to_string(),
        interfaces: Vec::new(),
        direction: rule.direction,
        action: rule.action,
        networks: rule.networks,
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

/// What:
///     `windows_rule_from_firewall_rule` turns one firewall rule into the rule core's exact `WindowsRule`,
///     refusing any property `WindowsRule` cannot express.
/// Why:
///     Comparing an existing rule with a desired `WindowsRule` must not silently ignore a limit Windows holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsRuleFromFirewallRule(rule: FirewallRule): WindowsRule
/// ```
pub fn windows_rule_from_firewall_rule(
    rule: &FirewallRule
) -> Result<WindowsRule, RuleNotExpressible> {
    if !rule.enabled {
        return Err(RuleNotExpressible {
            property: "enabled",
        });
    }
    if !rule.service_name.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "service_name",
        });
    }
    let protocol: Protocol = protocol_from_number(rule.protocol)?;
    let local_port: Option<u16> = single_port(rule.local_ports.as_str(), "local_ports")?;
    let remote_port: Option<u16> = single_port(rule.remote_ports.as_str(), "remote_ports")?;
    if !rule.local_addresses.trim().is_empty()
        && rule.local_addresses.trim() != DEFAULT_LOCAL_ADDRESSES
    {
        return Err(RuleNotExpressible {
            property: "local_addresses",
        });
    }
    let address: Option<String> = single_address(rule.remote_addresses.as_str())?;
    if !rule.icmp_types_and_codes.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "icmp_types_and_codes",
        });
    }
    if !rule.interface_types.trim().is_empty()
        && rule.interface_types.trim() != DEFAULT_INTERFACE_TYPES
    {
        return Err(RuleNotExpressible {
            property: "interface_types",
        });
    }
    if !rule.interfaces.is_empty() {
        return Err(RuleNotExpressible {
            property: "interfaces",
        });
    }
    if rule.edge_traversal || rule.edge_traversal_options != 0 {
        return Err(RuleNotExpressible {
            property: "edge_traversal",
        });
    }
    if !rule.package_id.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "package_id",
        });
    }
    if !rule.user_owner.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "user_owner",
        });
    }
    if !rule.user_authorized.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "user_authorized",
        });
    }
    if !rule.remote_users_authorized.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "remote_users_authorized",
        });
    }
    if !rule.remote_machines_authorized.trim().is_empty() {
        return Err(RuleNotExpressible {
            property: "remote_machines_authorized",
        });
    }
    if rule.secure_flags != 0 {
        return Err(RuleNotExpressible {
            property: "secure_flags",
        });
    }
    let networks: Networks = networks_from_profile_mask(networks_profile_mask(rule.networks))?;
    let program: Option<WindowsPath> = if rule.application_name.is_empty() {
        None
    } else {
        Some(WindowsPath::new(rule.application_name.as_str()))
    };
    return Ok(WindowsRule {
        name: rule.name.clone(),
        direction: rule.direction,
        program,
        action: rule.action,
        protocol,
        local_port,
        remote_port,
        address,
        networks,
    });
}

/// What:
///     `firewall_rule_matches_windows_rule` compares one firewall rule with a desired `WindowsRule`,
///     and refuses with `RuleNotExpressible` when the firewall rule holds a property `WindowsRule` lacks.
/// Why:
///     A rule limited to an adapter or a port range must never be called equal to a plain desired rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallRuleMatchesWindowsRule(rule: FirewallRule, wanted: WindowsRule): boolean
/// ```
pub fn firewall_rule_matches_windows_rule(
    rule: &FirewallRule,
    wanted: &WindowsRule,
) -> Result<bool, RuleNotExpressible> {
    let found: WindowsRule = windows_rule_from_firewall_rule(rule)?;
    return Ok(found == *wanted);
}

/// What:
///     `mod tests` declares `src/firewall_rule_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls round-trip exact rules,
///     map profile bits and check that every property `WindowsRule` cannot express is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_rule_tests.rs` beside `firewall_rule.rs`.
/// ```
#[cfg(test)]
#[path = "firewall_rule_tests.rs"]
mod tests;

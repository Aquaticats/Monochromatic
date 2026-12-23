//! What:
//!     Parsing one Windows Firewall rule value from the registry's pipe-separated text
//!     into the existing `FirewallRule` value and display name.
//! Why:
//!     Policy rules of whoever manages the PC live only in that registry key on the probed Windows,
//!     so their names and limits must be read from the text without COM.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function displayNameFromRegistryData(uniqueName: string, data: string): string
//! export function blockingRuleFromRegistryData(uniqueName: string, data: string, managed: boolean): BlockingRule
//! ```

/// What:
///     `crate::blocking_rule_for_refusal::BlockingRule` wraps the parsed rule with its registry id and policy flag.
/// Why:
///     A policy rule parsed from registry text becomes the same value as a COM rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule } from './blocking_rule_for_refusal.ts';
/// ```
use crate::blocking_rule_for_refusal::BlockingRule;
/// What:
///     `crate::firewall_rule::{ FirewallRule, PROTOCOL_ANY }` are the existing rule reading and Windows' any-protocol number.
/// Why:
///     This parser fills the same fields the COM rule reader fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, PROTOCOL_ANY } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    FirewallRule,
    PROTOCOL_ANY,
};
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks }` are the rule action,
///     direction and profile set.
/// Why:
///     The registry fields Action,
///     Dir and Profile become these rule-core values.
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
///     `ALL_NETWORKS` is the profile set Windows uses when a rule names no profile or `Any`.
/// Why:
///     A missing Profile field means the rule applies on every network kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_NETWORKS = { domain: true, private: true, public: true };
/// ```
const ALL_NETWORKS: Networks = Networks {
    domain: true,
    private: true,
    public: true,
};

/// What:
///     `field_value` reads one `Key=Value` field's value from a pipe-separated rule value.
/// Why:
///     `Name` and each limit need one value from the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldValue(data: string, wanted: string): string | undefined
/// ```
fn field_value(
    data: &str,
    wanted: &str,
) -> Option<String> {
    for part in data.split('|') {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        if key.eq_ignore_ascii_case(wanted) {
            return Some(value.trim().to_string());
        }
    }
    return None;
}

/// What:
///     `display_name_from_registry_data` reads the `Name` field and falls back to the registry value name.
/// Why:
///     The event's `FilterOrigin` names the registry value and a person reads the display name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displayNameFromRegistryData(uniqueName: string, data: string): string
/// ```
pub fn display_name_from_registry_data(
    unique_name: &str,
    data: &str,
) -> String {
    if let Some(name) = field_value(data, "Name")
        && !name.is_empty()
    {
        return name;
    }
    return unique_name.to_string();
}

/// What:
///     `append_text_list` joins two non-empty registry list values with a comma.
/// Why:
///     IPv4 and IPv6 address parts and repeated fields become one list for the matcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendTextList(current: string, addition: string): string
/// ```
fn append_text_list(
    current: &str,
    addition: &str,
) -> String {
    if addition.is_empty() {
        return current.to_string();
    }
    if current.is_empty() {
        return addition.to_string();
    }
    return format!("{current},{addition}");
}

/// What:
///     `apply_profile_token` adds one `Profile` token into a network set and reports whether it was understood.
/// Why:
///     Windows writes one Profile part per profile or `Any`,
///     and an unknown token must mark the rule uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyProfileToken(profile: string, networks: Networks): boolean
/// ```
fn apply_profile_token(
    profile: &str,
    networks: &mut Networks,
) -> bool {
    if profile.eq_ignore_ascii_case("Any") || profile.eq_ignore_ascii_case("All") {
        networks.domain = true;
        networks.private = true;
        networks.public = true;
        return true;
    }
    if profile.eq_ignore_ascii_case("Domain") {
        networks.domain = true;
        return true;
    }
    if profile.eq_ignore_ascii_case("Private") {
        networks.private = true;
        return true;
    }
    if profile.eq_ignore_ascii_case("Public") {
        networks.public = true;
        return true;
    }
    return false;
}

/// What:
///     `blocking_rule_from_registry_data` parses one policy rule value into a `BlockingRule`.
/// Why:
///     Policy rules are absent from the probed COM collection,
///     so their names and limits come from this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingRuleFromRegistryData(uniqueName: string, data: string, managed: boolean): BlockingRule
/// ```
pub fn blocking_rule_from_registry_data(
    unique_name: &str,
    data: &str,
    managed: bool,
) -> BlockingRule {
    // `ALL_NETWORKS` starts the profile set; the first Profile part clears it before adding its tokens.
    let mut networks: Networks = ALL_NETWORKS;
    let mut profile_seen: bool = false;
    let mut local_addresses: String = String::new();
    let mut remote_addresses: String = String::new();
    let mut local_ports: String = String::new();
    let mut remote_ports: String = String::new();
    let mut icmp_types: String = String::new();
    let mut unknown_restriction: bool = false;
    let mut protocol: i32 = PROTOCOL_ANY;
    let mut action: Action = Action::Block;
    let mut direction: Direction = Direction::Outgoing;
    let mut enabled: bool = true;
    let mut application_name: String = String::new();
    let mut service_name: String = String::new();
    let mut interface_types: String = "All".to_string();
    let mut package_id: String = String::new();
    let mut user_owner: String = String::new();
    let mut user_authorized: String = String::new();
    for part in data.split('|') {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        let trimmed_key: &str = key.trim();
        let trimmed_value: &str = value.trim();
        if trimmed_key.eq_ignore_ascii_case("Name")
            || trimmed_key.eq_ignore_ascii_case("Desc")
            || trimmed_key.eq_ignore_ascii_case("EmbedCtxt")
            || trimmed_key.eq_ignore_ascii_case("Edge")
            || trimmed_key.eq_ignore_ascii_case("RuleId")
            || trimmed_key.eq_ignore_ascii_case("Defer")
            || trimmed_key.eq_ignore_ascii_case("Platform")
            || trimmed_key.eq_ignore_ascii_case("Platform2")
        {
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Action") {
            action = if trimmed_value.eq_ignore_ascii_case("Allow") {
                Action::Allow
            } else {
                Action::Block
            };
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Active") {
            enabled = !trimmed_value.eq_ignore_ascii_case("FALSE");
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Dir") {
            direction = if trimmed_value.eq_ignore_ascii_case("In") {
                Direction::Incoming
            } else {
                Direction::Outgoing
            };
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Protocol") {
            let Some(number) = trimmed_value.parse::<i32>().ok() else {
                unknown_restriction = true;
                continue;
            };
            protocol = number;
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("LPort") {
            local_ports = append_text_list(local_ports.as_str(), trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("RPort") {
            remote_ports = append_text_list(remote_ports.as_str(), trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("LA4") || trimmed_key.eq_ignore_ascii_case("LA6") {
            local_addresses = append_text_list(local_addresses.as_str(), trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("RA4")
            || trimmed_key.eq_ignore_ascii_case("RA6")
            || trimmed_key.eq_ignore_ascii_case("RA42")
            || trimmed_key.eq_ignore_ascii_case("RA62")
        {
            remote_addresses = append_text_list(remote_addresses.as_str(), trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("ICMP4") || trimmed_key.eq_ignore_ascii_case("ICMP6") {
            icmp_types = append_text_list(icmp_types.as_str(), trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("App") {
            application_name = trimmed_value.to_string();
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Svc") {
            service_name = trimmed_value.to_string();
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("IFType") {
            if !trimmed_value.eq_ignore_ascii_case("Any")
                && !trimmed_value.eq_ignore_ascii_case("All")
            {
                interface_types = trimmed_value.to_string();
            }
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("PFN") {
            package_id = trimmed_value.to_string();
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("LUOwn") {
            user_owner = trimmed_value.to_string();
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("LUAuth") {
            user_authorized = trimmed_value.to_string();
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Profile") {
            if !profile_seen {
                networks.domain = false;
                networks.private = false;
                networks.public = false;
                profile_seen = true;
            }
            if !apply_profile_token(trimmed_value, &mut networks) {
                unknown_restriction = true;
            }
            continue;
        }
        unknown_restriction = true;
    }
    if local_addresses.is_empty() {
        local_addresses = "*".to_string();
    }
    if remote_addresses.is_empty() {
        remote_addresses = "*".to_string();
    }
    let firewall_rule: FirewallRule = FirewallRule {
        name: display_name_from_registry_data(unique_name, data),
        description: field_value(data, "Desc").unwrap_or_default(),
        grouping: String::new(),
        application_name,
        service_name,
        protocol,
        local_ports,
        remote_ports,
        local_addresses,
        remote_addresses,
        icmp_types_and_codes: icmp_types,
        interface_types,
        interfaces: Vec::new(),
        direction,
        action,
        networks,
        enabled,
        edge_traversal: false,
        edge_traversal_options: 0,
        package_id,
        user_owner,
        user_authorized,
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
    };
    return BlockingRule {
        firewall_rule,
        unique_name: Some(unique_name.to_string()),
        managed,
        unknown_restriction,
    };
}

/// What:
///     `same_policy_rule` says whether a rule read from the local firewall collection
///     is the policy rule the registry describes.
/// Why:
///     Some Windows builds list a policy rule in both stores,
///     so callers need to match the pair and mark the rule as policy-managed once.
///
#[cfg(any(windows, test))]
pub(crate) fn same_policy_rule(
    registry: &FirewallRule,
    com: &FirewallRule,
) -> bool {
    return registry.name == com.name
        && registry
            .application_name
            .eq_ignore_ascii_case(com.application_name.as_str())
        && registry.direction == com.direction
        && registry.action == com.action
        && registry.protocol == com.protocol
        && registry.local_ports == com.local_ports
        && registry.remote_ports == com.remote_ports
        && registry.networks == com.networks
        && registry.enabled == com.enabled;
}

/// What:
///     `mod tests` declares the sidecar test file beside this module.
/// Why:
///     The registry text parser needs no Windows and its branches are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_registry_rule_tests.ts` beside `firewall_registry_rule.ts`.
/// ```
#[cfg(test)]
#[path = "firewall_registry_rule_tests.rs"]
mod tests;

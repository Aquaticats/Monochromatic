//! What:
//!     Parsing one Windows Firewall rule value from the registry's pipe-separated text
//!     into the matcher's rule value and display name.
//! Why:
//!     Policy rules of whoever manages the PC live in that registry key and are absent from COM,
//!     so their names and limits must be read from the text without Windows calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function displayNameFromRegistryData(uniqueName: string, data: string): string
//! export function blockingRuleFromRegistryData(uniqueName: string, data: string, managed: boolean): BlockingRule
//! ```

/// What:
///     `crate::blocking_rule_for_refusal::BlockingRule` is the rule value the matcher reads.
/// Why:
///     A policy rule parsed from the registry becomes the same value as a COM rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule } from './blocking_rule_for_refusal.ts';
/// ```
use crate::blocking_rule_for_refusal::BlockingRule;
/// What:
///     `crate::firewall_rule::PROTOCOL_ANY` is Windows' protocol number for any protocol.
/// Why:
///     A rule value without Protocol applies to every protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_ANY } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::PROTOCOL_ANY;
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks }` are the rule action,
///     direction and profile set.
/// Why:
///     The registry fields Action, Dir and Profile become these rule-core values.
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
///     `Option<String>` is the value or nothing when the key is absent;
///     its sibling `String` could not say the field was absent.
/// Why:
///     `Name`, `App`, ports and profiles each need one value from the same text.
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
            // `Some(value.trim().to_string())` copies the field text into an owned present value.
            return Some(value.trim().to_string());
        }
    }
    return None;
}

/// What:
///     `display_name_from_registry_data` reads the display name a registry rule value holds,
///     falling back to the registry value name.
///     `String` owns the returned name;
///     its sibling `&str` could not borrow from the trimmed temporary.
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
///     `parse_action` turns the registry `Action` text into the rule-core action.
///     `Action` is allow or block;
///     its sibling `bool` would lose which word Windows wrote.
/// Why:
///     Only block rules stop connections and allow rules must not be blamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAction(text: string): Action
/// ```
fn parse_action(text: &str) -> Action {
    if text.eq_ignore_ascii_case("Allow") {
        return Action::Allow;
    }
    return Action::Block;
}

/// What:
///     `parse_direction` turns the registry `Dir` text into the rule-core direction.
///     `Direction` is outgoing or incoming;
///     its sibling `bool` would lose the two names Windows uses.
/// Why:
///     A rule for visitors must not be matched against outgoing traffic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDirection(text: string): Direction
/// ```
fn parse_direction(text: &str) -> Direction {
    if text.eq_ignore_ascii_case("In") {
        return Direction::Incoming;
    }
    return Direction::Outgoing;
}

/// What:
///     `parse_profile` adds one registry `Profile` token into a network set.
///     `bool` says whether the token was understood;
///     its sibling `Option<Networks>` would not mutate one shared set.
/// Why:
///     Windows writes one `Profile=` part per profile or `Any`,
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
///     `append_text_list` adds one registry list value to an accumulated comma-separated text.
/// Why:
///     IPv4 and IPv6 address parts of one rule become one address list for the matcher.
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
    // `format!` joins the two non-empty lists with the comma Windows lists use.
    return format!("{current},{addition}");
}

/// What:
///     `blocking_rule_from_registry_data` parses one registry rule value into the matcher's rule value.
///     `BlockingRule` is the parsed rule;
///     its sibling `Option<BlockingRule>` would make an unreadable value look absent.
/// Why:
///     Policy rules are read from the registry and matched for names and limits.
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
    // `ALL_NETWORKS` starts the profile set; a Profile part replaces it.
    let mut networks: Networks = ALL_NETWORKS;
    // `bool` records whether a Profile part was seen.
    let mut profile_seen: bool = false;
    // `String` accumulates the local and remote address parts.
    let mut local_addresses: String = String::new();
    let mut remote_addresses: String = String::new();
    // `String` accumulates protocol-specific port parts.
    let mut local_ports: String = String::new();
    let mut remote_ports: String = String::new();
    // `bool` records whether a registry field outside the checked ones limits the rule.
    let mut unknown_restriction: bool = false;
    // `i32` holds the rule's protocol number and starts at Windows' any protocol.
    let mut protocol: i32 = PROTOCOL_ANY;
    let mut action: Action = Action::Block;
    let mut direction: Direction = Direction::Outgoing;
    let mut enabled: bool = true;
    let mut application_name: String = String::new();
    let mut service_name: String = String::new();
    let mut icmp_types: String = String::new();
    let mut interface_types: String = "All".to_string();
    let mut package_id: String = String::new();
    let mut user_owner: String = String::new();
    let mut user_authorized: String = String::new();
    for part in data.split('|') {
        let Some((key, value)) = part.split_once('=') else {
            // A leading version token such as `v2.33` has no equals sign and is not a restriction.
            continue;
        };
        let trimmed_key: &str = key.trim();
        let trimmed_value: &str = value.trim();
        // What: `match` compares each registry key without letter case and records its field.
        // Why: Windows writes the keys in an order this parser must not depend on.
        if trimmed_key.eq_ignore_ascii_case("Name")
            || trimmed_key.eq_ignore_ascii_case("Desc")
            || trimmed_key.eq_ignore_ascii_case("EmbedCtxt")
            || trimmed_key.eq_ignore_ascii_case("Edge")
            || trimmed_key.eq_ignore_ascii_case("RuleId")
        {
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Action") {
            action = parse_action(trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Active") {
            enabled = !trimmed_value.eq_ignore_ascii_case("FALSE");
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Dir") {
            direction = parse_direction(trimmed_value);
            continue;
        }
        if trimmed_key.eq_ignore_ascii_case("Protocol") {
            // `Some(number)` keeps a parsed protocol number; `.ok()` turns failure into `None`.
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
        if trimmed_key.eq_ignore_ascii_case("RA4") || trimmed_key.eq_ignore_ascii_case("RA6") {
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
            if !trimmed_value.eq_ignore_ascii_case("Any") && !trimmed_value.eq_ignore_ascii_case("All") {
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
    // `BlockingRule { ... }` builds the matcher value with the fields the registry text supplied.
    return BlockingRule {
        name: display_name_from_registry_data(unique_name, data),
        unique_name: Some(unique_name.to_string()),
        managed,
        is_wfwc: false,
        enabled,
        action,
        direction,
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
        package_id,
        user_owner,
        user_authorized,
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
        networks,
        unknown_restriction,
    };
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

//! Deciding whether the firewall lets one kind of traffic through,
//! and why.
//!
//! The order Windows applies:
//! a block rule that matches wins over any allow rule;
//! with no matching rule the profile's default for that direction decides.

/// What:
///     `use crate::backend::ProfilePolicy;` imports `ProfilePolicy` from the sibling module `crate::backend::ProfilePolicy` inside this crate.
/// Why:
///     This file needs `ProfilePolicy` for its job:
///     Deciding whether the firewall lets one kind of traffic through,
///     and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProfilePolicy } from './backend';
/// ```
use crate::backend::ProfilePolicy;
/// What:
///     `use crate::model::{ Action, Direction, PROTOCOL_ANY, Profiles, Rule, };` imports `Action`,
///     `Direction`,
///     `PROTOCOL_ANY`,
///     `Profiles`,
///     `Rule` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `PROTOCOL_ANY`,
///     `Profiles`,
///     `Rule` for its job:
///     Deciding whether the firewall lets one kind of traffic through,
///     and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, PROTOCOL_ANY, Profiles, Rule } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    PROTOCOL_ANY,
    Profiles,
    Rule,
};

/// The port Windows calls `RPC-EPMap`.
const RPC_ENDPOINT_MAPPER: u16 = 135;

/// The traffic being asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Traffic {
    /// Coming in or going out.
    pub direction: Direction,
    /// Program on this computer,
    /// when known.
    pub program: Option<String>,
    /// Port on this computer when coming in,
    /// on the other one when going out.
    pub port: Option<u16>,
    /// IP protocol number,
    /// or `PROTOCOL_ANY`.
    pub protocol: i32,
    /// Windows services in the program's process.
    pub services: Vec<String>,
}

/// The answer for one profile.
#[derive(Debug, Clone)]
pub struct Verdict {
    /// Allowed or blocked.
    pub action: Action,
    /// Rules that match and decide it.
    /// Empty when the default decided.
    pub because: Vec<Rule>,
    /// Matching rules that only allow part of the traffic,
    /// such as from some addresses.
    pub limited: bool,
}

/// Whether a port list such as `22,5000-5010` or `*` contains the port.
///
/// Named ranges such as `RPC` stand for ports chosen at run time and match no number.
pub fn ports_contain(
    list: &str,
    port: u16,
) -> bool {
    if list.is_empty() || list == "*" {
        return true;
    }
    for part in list.split(',') {
        // The one named range with a fixed number.
        if part.trim().eq_ignore_ascii_case("RPC-EPMap") && port == RPC_ENDPOINT_MAPPER {
            return true;
        }
        let mut ends = part.trim().splitn(2, '-');
        let Some(low) = ends.next().and_then(|t| return t.parse::<u16>().ok()) else {
            continue;
        };
        let high = ends
            .next()
            .and_then(|t| return t.parse::<u16>().ok())
            .unwrap_or(low);
        if (low..=high).contains(&port) {
            return true;
        }
    }
    return false;
}

/// Whether the rule applies to this traffic on this profile.
pub fn matches(
    rule: &Rule,
    traffic: &Traffic,
    profile: Profiles,
) -> bool {
    if !rule.enabled || rule.direction != traffic.direction || !rule.profiles.contains(profile) {
        return false;
    }
    // Store app rules never apply to an ordinary program or bare port.
    if !rule.detail.package_id.is_empty() {
        return false;
    }
    // A rule limited to certain accounts, such as a sandbox's, says nothing about everyone else.
    if !rule.detail.user_authorized.is_empty() {
        return false;
    }
    // A service rule applies only when that service is in the process; `*` stands for any service.
    if let Some(service) = &rule.service {
        let hosted = traffic
            .services
            .iter()
            .any(|s| return service == "*" || s.eq_ignore_ascii_case(service));
        if !hosted {
            return false;
        }
    }
    if let Some(wanted) = &rule.program {
        let same = traffic
            .program
            .as_ref()
            .is_some_and(|p| return expanded(wanted).eq_ignore_ascii_case(p));
        if !same {
            return false;
        }
    }
    if rule.detail.protocol != PROTOCOL_ANY
        && traffic.protocol != PROTOCOL_ANY
        && rule.detail.protocol != traffic.protocol
    {
        return false;
    }
    let ports = match traffic.direction {
        Direction::In => &rule.detail.local_ports,
        Direction::Out => &rule.detail.remote_ports,
    };
    match traffic.port {
        Some(port) => return ports_contain(ports, port),
        None => return ports.is_empty() || ports == "*",
    }
}

/// A rule's program path with `%SystemRoot%` style variables filled in.
fn expanded(path: &str) -> String {
    let mut out = String::new();
    for (index, part) in path.split('%').enumerate() {
        if index % 2 == 0 {
            out.push_str(part);
        } else if let Ok(value) = std::env::var(part) {
            out.push_str(&value);
        } else {
            out.push('%');
            out.push_str(part);
            out.push('%');
        }
    }
    return out;
}

/// True when the rule restricts who the other side may be.
fn restricted(rule: &Rule) -> bool {
    let addresses = &rule.detail.remote_addresses;
    return !(addresses.is_empty() || addresses == "*")
        || !rule.detail.remote_users_authorized.is_empty()
        || !rule.detail.remote_machines_authorized.is_empty();
}

/// What happens to the traffic on one profile.
pub fn judge(
    rules: &[Rule],
    policy: &ProfilePolicy,
    traffic: &Traffic,
) -> Verdict {
    if !policy.enabled {
        return Verdict {
            action: Action::Allow,
            because: Vec::new(),
            limited: false,
        };
    }
    let matching: Vec<&Rule> = rules
        .iter()
        .filter(|r| return matches(r, traffic, policy.profile))
        .collect();
    for action in [Action::Block, Action::Allow] {
        let deciding: Vec<Rule> = matching
            .iter()
            .filter(|r| return r.action == action)
            .map(|r| return (*r).clone())
            .collect();
        if !deciding.is_empty() {
            let limited = action == Action::Allow && deciding.iter().all(restricted);
            return Verdict {
                action,
                because: deciding,
                limited,
            };
        }
    }
    let action = match traffic.direction {
        Direction::In => policy.default_inbound,
        Direction::Out => policy.default_outbound,
    };
    return Verdict {
        action,
        because: Vec::new(),
        limited: false,
    };
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `reach.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "reach_tests.rs"]
mod tests;

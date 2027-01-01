//! What:
//!     Building the exact netsh criteria fields and delete lines for one plain firewall rule.
//! Why:
//!     Only fields netsh can filter,
//!     with safe quoted values,
//!     may identify a rule in an exact netsh line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ExactCriteria = { ... };
//! export function exactCriteria(rule: FirewallRule): ExactCriteria | undefined
//! export function buildExactLine(name: string, criteria: ExactCriteria): string
//! export function safeForNetshQuoted(text: string): boolean
//! ```

/// What:
///     `crate::firewall_address::canonical_address` normalizes one remote address token.
/// Why:
///     A netsh exact line carries a plain address only when Windows accepts that spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { canonicalAddress } from './firewall_address.ts';
/// ```
use crate::firewall_address::canonical_address;
/// What:
///     `crate::firewall_rule::FirewallRule` is the plain rule whose fields the line names.
/// Why:
///     The criteria fields come from one plain firewall rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `wfwc_rule_core::Networks` is the network set of one rule.
/// Why:
///     A netsh exact line names the profiles the rule applies to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Networks } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Networks;

/// What:
///     `exact_criteria` holds the netsh-visible fields that identify one exact delete line.
///     `None` means this rule cannot be identified safely by netsh criteria and must use exact COM deletion.
/// Why:
///     A netsh line with fewer fields can delete an unselected rule sharing the name,
///     so every field netsh can filter must be present and safe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExactCriteria = { dir: string; profile: string; program: string; service?: string; localIp: string; remoteIp: string; localPort?: string; remotePort?: string; protocol: string };
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct ExactCriteria {
    /// `in` or `out`.
    pub(crate) dir: String,
    /// `any`,
    /// or a comma list of profile names.
    pub(crate) profile: String,
    /// The quoted program path value.
    pub(crate) program: String,
    /// The service short name when the rule names one.
    pub(crate) service: Option<String>,
    /// `any` or one plain local address token.
    pub(crate) local_ip: String,
    /// `any`,
    /// `localsubnet` or one plain remote address token.
    pub(crate) remote_ip: String,
    /// `any` or one port token for TCP and UDP rules.
    pub(crate) local_port: Option<String>,
    /// `any` or one port token for TCP and UDP rules.
    pub(crate) remote_port: Option<String>,
    /// `any`,
    /// `tcp`,
    /// `udp` or a protocol number.
    pub(crate) protocol: String,
}

/// What:
///     `exact_criteria` builds the netsh-visible fields of one rule when netsh can identify it safely.
/// Why:
///     Fields netsh cannot filter,
///     or values with quotes or newlines,
///     fall back to exact COM deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exactCriteria(rule: FirewallRule): ExactCriteria | undefined
/// ```
pub(crate) fn exact_criteria(rule: &FirewallRule) -> Option<ExactCriteria> {
    let program: &str = rule.application_name.trim();
    if program.is_empty() || !safe_for_netsh_quoted(program) {
        return None;
    }
    let dir: String = match rule.direction {
        wfwc_rule_core::Direction::Incoming => "in".to_string(),
        wfwc_rule_core::Direction::Outgoing => "out".to_string(),
    };
    let profile: String = profile_text(rule.networks)?;
    let local_ip: String = plain_ip_filter(rule.local_addresses.as_str(), false)?;
    let remote_ip: String = plain_ip_filter(rule.remote_addresses.as_str(), true)?;
    let protocol: String = protocol_text(rule.protocol)?;
    let (local_port, remote_port): (Option<String>, Option<String>) = if protocol == "any" {
        if !rule.local_ports.trim().is_empty() || !rule.remote_ports.trim().is_empty() {
            return None;
        }
        (None, None)
    } else {
        let local: String = port_text(rule.local_ports.as_str())?;
        let remote: String = port_text(rule.remote_ports.as_str())?;
        (Some(local), Some(remote))
    };
    let service: Option<String> = if rule.service_name.trim().is_empty() {
        None
    } else {
        let value: &str = rule.service_name.trim();
        if !value.chars().all(|character| {
            return character.is_ascii_alphanumeric() || character == '-' || character == '_';
        }) {
            return None;
        }
        Some(value.to_string())
    };
    return Some(ExactCriteria {
        dir,
        profile,
        program: program.to_string(),
        service,
        local_ip,
        remote_ip,
        local_port,
        remote_port,
        protocol,
    });
}

/// What:
///     `build_exact_line` writes the netsh delete rule command for one name and criteria set.
/// Why:
///     netsh reads this command from a script file and deletes every rule matching all its filters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildExactLine(name: string, criteria: ExactCriteria): string
/// ```
pub(crate) fn build_exact_line(
    name: &str,
    criteria: &ExactCriteria,
) -> String {
    // `Vec::new()` starts the command's argument tokens after the fixed prefix.
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("name=\"{name}\""));
    parts.push(format!("dir={}", criteria.dir));
    parts.push(format!("profile={}", criteria.profile));
    parts.push(format!("program=\"{}\"", criteria.program));
    if let Some(service) = &criteria.service {
        parts.push(format!("service={service}"));
    }
    parts.push(format!("localip={}", criteria.local_ip));
    parts.push(format!("remoteip={}", criteria.remote_ip));
    if let Some(local_port) = &criteria.local_port {
        parts.push(format!("localport={local_port}"));
    }
    if let Some(remote_port) = &criteria.remote_port {
        parts.push(format!("remoteport={remote_port}"));
    }
    parts.push(format!("protocol={}", criteria.protocol));
    return format!("advfirewall firewall delete rule {}", parts.join(" "));
}

/// What:
///     `profile_text` maps a rule's network set to a netsh profile filter.
/// Why:
///     netsh filters rules by domain,
///     private and public profiles,
///     or any.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileText(networks: Networks): string | undefined
/// ```
fn profile_text(networks: Networks) -> Option<String> {
    if networks.domain && networks.private && networks.public {
        return Some("any".to_string());
    }
    // `Vec::new()` starts the list of profile words present.
    let mut words: Vec<&str> = Vec::new();
    if networks.domain {
        words.push("domain");
    }
    if networks.private {
        words.push("private");
    }
    if networks.public {
        words.push("public");
    }
    if words.is_empty() {
        return None;
    }
    return Some(words.join(","));
}

/// What:
///     `plain_ip_filter` maps one local or remote address field to a netsh filter token,
///     returning `None` for lists,
///     ranges or CIDR forms the line cannot safely name.
/// Why:
///     Advanced address syntax would need netsh subnet spelling and could delete other rules if wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainIpFilter(text: string, remote: boolean): string | undefined
/// ```
fn plain_ip_filter(
    text: &str,
    remote: bool,
) -> Option<String> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return Some("any".to_string());
    }
    if remote && trimmed.eq_ignore_ascii_case("LocalSubnet") {
        return Some("localsubnet".to_string());
    }
    let canonical: String = canonical_address(trimmed);
    if canonical.parse::<std::net::IpAddr>().is_ok() {
        return Some(canonical);
    }
    return None;
}

/// What:
///     `protocol_text` maps a protocol number to the token netsh takes.
/// Why:
///     netsh accepts any,
///     tcp,
///     udp or a number from 0 to 255.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolText(protocol: number): string | undefined
/// ```
fn protocol_text(protocol: i32) -> Option<String> {
    return match protocol {
        256 => Some("any".to_string()),
        6 => Some("tcp".to_string()),
        17 => Some("udp".to_string()),
        value if (0..=255).contains(&value) => Some(value.to_string()),
        _ => None,
    };
}

/// What:
///     `port_text` maps one local or remote port field to a netsh port filter token.
/// Why:
///     An empty port field means any port,
///     and a port list or range keeps its digits and punctuation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portText(text: string): string | undefined
/// ```
fn port_text(text: &str) -> Option<String> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return Some("any".to_string());
    }
    if !trimmed
        .chars()
        .all(|character| return character.is_ascii_digit() || character == ',' || character == '-')
    {
        return None;
    }
    return Some(trimmed.to_string());
}

/// What:
///     `safe_for_netsh_quoted` says whether text fits inside double quotes in a netsh script line.
/// Why:
///     A quote or line break would end the value or the script line early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function safeForNetshQuoted(text: string): boolean
/// ```
pub(crate) fn safe_for_netsh_quoted(text: &str) -> bool {
    return !text.contains('"') && !text.contains('\r') && !text.contains('\n');
}

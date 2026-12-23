//! What:
//!     Comparing one Windows Firewall rule with one refused connection,
//!     including its port,
//!     address,
//!     network and service limits.
//! Why:
//!     A rule that names a program does not stop a connection on another port,
//!     so deciding which rule stopped a refusal needs this comparison,
//!     and every branch is pure and tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ruleStopsTraffic(rule: BlockingRule, traffic: RefusedTraffic): boolean
//! ```

/// What:
///     `crate::blocking_rule_for_refusal::{BlockingRule, RefusedTraffic}` are one rule and one refusal.
/// Why:
///     Every comparison reads the rule's limits and the refusal's connection values from these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule, RefusedTraffic } from './blocking_rule_for_refusal.ts';
/// ```
use crate::blocking_rule_for_refusal::{
    BlockingRule,
    RefusedTraffic,
};
/// What:
///     `crate::firewall_rule::{ PROTOCOL_ANY, PROTOCOL_TCP, PROTOCOL_UDP }` are Windows' protocol numbers.
/// Why:
///     A rule's protocol number is compared with the refused protocol through these constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_ANY, PROTOCOL_TCP, PROTOCOL_UDP } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    PROTOCOL_ANY,
    PROTOCOL_TCP,
    PROTOCOL_UDP,
};
/// What:
///     `crate::refused_connection::ConnectionProtocol` is the refused connection's TCP,
///     UDP or other number.
/// Why:
///     A UDP rule must not explain a TCP refusal even when program and port agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol } from './refused_connection.ts';
/// ```
use crate::refused_connection::ConnectionProtocol;
/// What:
///     `std::net::{ IpAddr, Ipv4Addr }` parse and compare IPv4 and IPv6 addresses.
/// Why:
///     Address limits in a rule may be single hosts,
///     networks or ranges in either address family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIP } from 'node:net';
/// ```
use std::net::{
    IpAddr,
    Ipv4Addr,
};
/// What:
///     `wfwc_rule_core::{ Action, Networks, WindowsPath }` are the rule's action,
///     network profiles and case-insensitive path.
/// Why:
///     A block rule matches only its own path and applies only on profiles in its network set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Networks, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Networks,
    WindowsPath,
};

/// What:
///     `stops_traffic` says whether one rule definitely stops one refused connection.
///     `bool` treats an unreadable limit as a non-match,
///     which asks the person when nothing else matches,
///     instead of hiding their question.
/// Why:
///     A limit this code cannot check must not keep the question away on a blocking default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopsTraffic(rule: BlockingRule, traffic: RefusedTraffic): boolean
/// ```
pub fn stops_traffic(
    known: &BlockingRule,
    traffic: &RefusedTraffic,
) -> bool {
    let rule = &known.firewall_rule;
    if !rule.enabled || rule.action != Action::Block || rule.direction != traffic.direction {
        return false;
    }
    if has_unchecked_limit(known) {
        return false;
    }
    return program_matches(rule.application_name.as_str(), traffic.program.as_str())
        && protocol_matches(rule.protocol, traffic.protocol)
        && ports_match(
            rule.local_ports.as_str(),
            rule.remote_ports.as_str(),
            traffic.local_port,
            traffic.remote_port,
        )
        && addresses_match(
            rule.local_addresses.as_str(),
            rule.remote_addresses.as_str(),
            traffic.local_address.as_str(),
            traffic.remote_address.as_str(),
        )
        && networks_match(rule.networks, traffic.active_networks);
}

/// What:
///     `protocol_number` gives the IP protocol number of a refused connection.
/// Why:
///     Windows stores rule protocols as numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolNumber(protocol: ConnectionProtocol): number
/// ```
fn protocol_number(protocol: ConnectionProtocol) -> i32 {
    return match protocol {
        ConnectionProtocol::Tcp => PROTOCOL_TCP,
        ConnectionProtocol::Udp => PROTOCOL_UDP,
        ConnectionProtocol::Other(number) => i32::from(number),
    };
}

/// What:
///     `program_matches` checks an empty program limit as every program
///     and otherwise compares paths without letter case.
/// Why:
///     A rule for another program must not explain this refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programMatches(limit: string, program: string): boolean
/// ```
fn program_matches(
    limit: &str,
    program: &str,
) -> bool {
    if limit.trim().is_empty() {
        return true;
    }
    return WindowsPath::new(limit) == WindowsPath::new(program);
}

/// What:
///     `protocol_matches` checks the any-protocol value or the exact protocol number.
/// Why:
///     A rule's protocol number must match the refusal's protocol family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolMatches(ruleProtocol: number, refused: ConnectionProtocol): boolean
/// ```
fn protocol_matches(
    rule_protocol: i32,
    refused: ConnectionProtocol,
) -> bool {
    return rule_protocol == PROTOCOL_ANY || rule_protocol == protocol_number(refused);
}

/// What:
///     `port_token_matches` checks one port,
///     a port range or `*`.
///     `bool` treats an unreadable token as no match.
/// Why:
///     Windows writes comma-separated ports and ranges,
///     and a strange token must ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portTokenMatches(token: string, port: number): boolean
/// ```
fn port_token_matches(
    token: &str,
    port: u16,
) -> bool {
    let trimmed: &str = token.trim();
    if trimmed == "*" {
        return true;
    }
    if let Some((left, right)) = trimmed.split_once('-') {
        let start: Option<u16> = left.trim().parse::<u16>().ok();
        let end: Option<u16> = right.trim().parse::<u16>().ok();
        let (Some(start_port), Some(end_port)) = (start, end) else {
            return false;
        };
        return start_port <= port && port <= end_port;
    }
    let Some(number) = trimmed.parse::<u16>().ok() else {
        return false;
    };
    return number == port;
}

/// What:
///     `port_list_matches` checks a comma-separated Windows port list against one port.
/// Why:
///     Local and remote limits in a rule use the same list text format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portListMatches(spec: string, port: number): boolean
/// ```
fn port_list_matches(
    spec: &str,
    port: u16,
) -> bool {
    let trimmed: &str = spec.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return true;
    }
    for token in trimmed.split(',') {
        if port_token_matches(token, port) {
            return true;
        }
    }
    return false;
}

/// What:
///     `ports_match` checks both this PC's port limit and the other side's port limit.
/// Why:
///     Windows stores those two ports in separate fields in both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portsMatch(localLimit: string, remoteLimit: string, localPort: number, remotePort: number): boolean
/// ```
fn ports_match(
    local_limit: &str,
    remote_limit: &str,
    local_port: u16,
    remote_port: u16,
) -> bool {
    return port_list_matches(local_limit, local_port)
        && port_list_matches(remote_limit, remote_port);
}

/// What:
///     `ipv4_mask_prefix` counts leading one bits of a dotted IPv4 netmask.
/// Why:
///     Windows writes an IPv4 network limit with a dotted netmask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ipv4MaskPrefix(mask: Ipv4Addr): number | undefined
/// ```
fn ipv4_mask_prefix(mask: Ipv4Addr) -> Option<u8> {
    let bits: u32 = u32::from(mask);
    let mut prefix: u8 = 0;
    while prefix < 32 && (bits & (0x8000_0000u32 >> prefix)) != 0 {
        prefix += 1;
    }
    let remaining: u32 = 0xFFFF_FFFFu32.checked_shr(u32::from(prefix)).unwrap_or(0);
    if bits & remaining != 0 {
        return None;
    }
    return Some(prefix);
}

/// What:
///     `ip_in_cidr` tests one address against one base and prefix length in its own family.
/// Why:
///     Rule address limits may name networks such as `10.0.0.0/8`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ipInCidr(address: IpAddr, base: IpAddr, prefix: number): boolean | undefined
/// ```
fn ip_in_cidr(
    address: IpAddr,
    base: IpAddr,
    prefix: u8,
) -> Option<bool> {
    return match (address, base) {
        (IpAddr::V4(host), IpAddr::V4(network)) => {
            if prefix > 32 {
                return None;
            }
            let mask: u32 = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - u32::from(prefix))
            };
            return Some((u32::from(host) & mask) == (u32::from(network) & mask));
        }
        (IpAddr::V6(host), IpAddr::V6(network)) => {
            if prefix > 128 {
                return None;
            }
            let host_bits: u128 = u128::from(host);
            let network_bits: u128 = u128::from(network);
            let mask: u128 = if prefix == 0 {
                0
            } else {
                u128::MAX << (128 - u32::from(prefix))
            };
            return Some((host_bits & mask) == (network_bits & mask));
        }
        _ => Some(false),
    };
}

/// What:
///     `cidr_match` parses one `address/prefix` or `address/netmask` token and tests one address.
/// Why:
///     Windows stores both CIDR prefixes and dotted netmasks in address lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cidrMatch(address: IpAddr, token: string): boolean
/// ```
fn cidr_match(
    address: IpAddr,
    token: &str,
) -> bool {
    let Some((base_text, mask_text)) = token.split_once('/') else {
        return false;
    };
    let Some(base) = base_text.trim().parse::<IpAddr>().ok() else {
        return false;
    };
    let prefix: Option<u8> = if let Ok(number) = mask_text.trim().parse::<u8>() {
        Some(number)
    } else {
        let Some(netmask) = mask_text.trim().parse::<Ipv4Addr>().ok() else {
            return false;
        };
        ipv4_mask_prefix(netmask)
    };
    let Some(prefix_length) = prefix else {
        return false;
    };
    return ip_in_cidr(address, base, prefix_length).unwrap_or(false);
}

/// What:
///     `range_match` parses one `first-last` address range and tests one address.
/// Why:
///     Windows address limits may write ranges such as `10.0.0.1-10.0.0.9`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rangeMatch(address: IpAddr, token: string): boolean
/// ```
fn range_match(
    address: IpAddr,
    token: &str,
) -> bool {
    let Some((left_text, right_text)) = token.split_once('-') else {
        return false;
    };
    let Some(left) = left_text.trim().parse::<IpAddr>().ok() else {
        return false;
    };
    let Some(right) = right_text.trim().parse::<IpAddr>().ok() else {
        return false;
    };
    return match (address, left, right) {
        (IpAddr::V4(host), IpAddr::V4(start), IpAddr::V4(end)) => {
            let value: u32 = u32::from(host);
            value >= u32::from(start) && value <= u32::from(end)
        }
        (IpAddr::V6(host), IpAddr::V6(start), IpAddr::V6(end)) => {
            let value: u128 = u128::from(host);
            value >= u128::from(start) && value <= u128::from(end)
        }
        _ => false,
    };
}

/// What:
///     `address_token_matches` checks one host,
///     network,
///     range or `*`;
///     a keyword it cannot check returns false.
/// Why:
///     A rule limited to another address must not keep the question away,
///     and a keyword such as `LocalSubnet` must ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressTokenMatches(token: string, address: string): boolean
/// ```
fn address_token_matches(
    token: &str,
    address: &str,
) -> bool {
    let trimmed: &str = token.trim();
    if trimmed == "*" {
        return true;
    }
    if trimmed.eq_ignore_ascii_case("LocalSubnet") {
        return false;
    }
    if trimmed.contains('/') {
        let Some(parsed) = address.parse::<IpAddr>().ok() else {
            return false;
        };
        return cidr_match(parsed, trimmed);
    }
    if trimmed.contains('-') {
        let Some(parsed) = address.parse::<IpAddr>().ok() else {
            return false;
        };
        return range_match(parsed, trimmed);
    }
    let Some(wanted) = trimmed.parse::<IpAddr>().ok() else {
        return false;
    };
    let Some(actual) = address.parse::<IpAddr>().ok() else {
        return false;
    };
    return wanted == actual;
}

/// What:
///     `address_list_matches` checks a comma-separated Windows address list against one address.
/// Why:
///     Local and remote address limits may name several hosts or networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressListMatches(spec: string, address: string): boolean
/// ```
fn address_list_matches(
    spec: &str,
    address: &str,
) -> bool {
    let trimmed: &str = spec.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return true;
    }
    for token in trimmed.split(',') {
        if address_token_matches(token, address) {
            return true;
        }
    }
    return false;
}

/// What:
///     `addresses_match` checks both this PC's address limit and the other side's limit.
/// Why:
///     Windows stores local and remote address limits in separate fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressesMatch(localLimit: string, remoteLimit: string, localAddress: string, remoteAddress: string): boolean
/// ```
fn addresses_match(
    local_limit: &str,
    remote_limit: &str,
    local_address: &str,
    remote_address: &str,
) -> bool {
    return address_list_matches(local_limit, local_address)
        && address_list_matches(remote_limit, remote_address);
}

/// What:
///     `networks_match` checks that the rule covers every network kind active now.
/// Why:
///     A rule limited to another kind must not explain this connection,
///     and with several kinds active the connection's kind is unknown,
///     so only covering all active kinds counts as a match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function networksMatch(ruleNetworks: Networks, active: Networks): boolean
/// ```
fn networks_match(
    rule_networks: Networks,
    active: Networks,
) -> bool {
    if !active.domain && !active.private && !active.public {
        return false;
    }
    if active.domain && !rule_networks.domain {
        return false;
    }
    if active.private && !rule_networks.private {
        return false;
    }
    if active.public && !rule_networks.public {
        return false;
    }
    return true;
}

/// What:
///     `has_unchecked_limit` says whether a rule limits something the refusal does not name,
///     such as a service,
///     adapter,
///     package,
///     account,
///     ICMP type or connection security.
/// Why:
///     When it cannot be told whether such a rule fits,
///     a question is safer than silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasUncheckedLimit(known: BlockingRule): boolean
/// ```
fn has_unchecked_limit(known: &BlockingRule) -> bool {
    if known.unknown_restriction {
        return true;
    }
    let rule = &known.firewall_rule;
    let interface_types: &str = rule.interface_types.trim();
    let interface_limited: bool = !interface_types.is_empty()
        && !interface_types.eq_ignore_ascii_case("All")
        && interface_types != "*";
    return !rule.service_name.trim().is_empty()
        || interface_limited
        || !rule.interfaces.is_empty()
        || !rule.package_id.trim().is_empty()
        || !rule.user_owner.trim().is_empty()
        || !rule.user_authorized.trim().is_empty()
        || !rule.remote_users_authorized.trim().is_empty()
        || !rule.remote_machines_authorized.trim().is_empty()
        || !rule.icmp_types_and_codes.trim().is_empty()
        || rule.secure_flags != 0;
}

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
//! export function ruleMatchesTraffic(rule: BlockingRule, traffic: RefusedTraffic): RuleMatch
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
///     `crate::firewall_rule::PROTOCOL_ANY` is Windows' protocol number for any protocol.
/// Why:
///     A rule whose protocol is any applies to every refused protocol number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_ANY } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::PROTOCOL_ANY;
/// What:
///     `crate::refused_connection::ConnectionProtocol` is the refused connection's TCP, UDP or other number.
/// Why:
///     The rule's protocol number is compared with the refused protocol through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol } from './refused_connection.ts';
/// ```
use crate::refused_connection::ConnectionProtocol;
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
///     `RuleMatch` says whether one rule matches one refused connection:
///     it matches,
///     it does not,
///     or a limit in it cannot be checked from the refusal.
///     Its sibling is a bare bool,
///     which would hide the case where a question is safer than a silent "no".
/// Why:
///     An unchecked service or interface limit must ask rather than claim the rule let the connection fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleMatch = 'matches' | 'doesNotMatch' | 'cannotTell';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuleMatch {
    /// The rule stops this connection.
    Matches,
    /// The rule cannot stop this connection because one of its limits differs.
    DoesNotMatch,
    /// A limit in the rule cannot be checked from the refused connection.
    CannotTell,
}

/// What:
///     `FieldMatch` is one field's comparison result before fields are combined.
///     Its sibling is `RuleMatch`,
///     which is what the caller finally needs.
/// Why:
///     A field's mismatch rules out the whole rule,
///     while a field that cannot be checked only makes the whole rule uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FieldMatch = 'matches' | 'doesNotMatch' | 'cannotTell';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FieldMatch {
    /// The field covers the connection value.
    Matches,
    /// The field definitely excludes the connection value.
    DoesNotMatch,
    /// The field uses a value this code cannot evaluate.
    CannotTell,
}

/// What:
///     `combined_fields` turns field results into one field result:
///     any definite mismatch loses and any uncertain field stays uncertain.
///     Its sibling is `RuleMatch`,
///     which is the whole rule answer.
/// Why:
///     Combining in this order makes a definite port mismatch win over an unchecked service limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function combinedFields(fields: FieldMatch[]): FieldMatch
/// ```
fn combined_fields(fields: &[FieldMatch]) -> FieldMatch {
    // `bool` tracks whether some field needs a question.
    let mut uncertain: bool = false;
    for field in fields {
        // `match` reads each field result and returns early on a definite mismatch.
        match field {
            FieldMatch::DoesNotMatch => return FieldMatch::DoesNotMatch,
            FieldMatch::CannotTell => uncertain = true,
            FieldMatch::Matches => {}
        }
    }
    if uncertain {
        return FieldMatch::CannotTell;
    }
    return FieldMatch::Matches;
}

/// What:
///     `combined` turns field results into one rule result:
///     any definite mismatch loses,
///     any uncertain field asks,
///     and only all matches say the rule stops the connection.
///     Its sibling is `FieldMatch`,
///     which only describes one field.
/// Why:
///     Callers of the rule comparison receive the three-outcome rule answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function combined(fields: FieldMatch[]): RuleMatch
/// ```
fn combined(fields: &[FieldMatch]) -> RuleMatch {
    // `match` maps the combined field result to the rule result.
    return match combined_fields(fields) {
        FieldMatch::Matches => RuleMatch::Matches,
        FieldMatch::DoesNotMatch => RuleMatch::DoesNotMatch,
        FieldMatch::CannotTell => RuleMatch::CannotTell,
    };
}

/// What:
///     `protocol_number` gives the IP protocol number of a refused connection.
///     `i32` matches the firewall rule's protocol number;
///     its sibling `u8` would need conversion at every comparison.
/// Why:
///     Windows stores rule protocols as numbers and TCP and UDP are 6 and 17.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolNumber(protocol: ConnectionProtocol): number
/// ```
fn protocol_number(protocol: ConnectionProtocol) -> i32 {
    // What: `match` turns the enum into its number; the unknown branch keeps Windows' number.
    // Why: A rule's protocol number must be compared with whatever Windows reported.
    return match protocol {
        ConnectionProtocol::Tcp => 6,
        ConnectionProtocol::Udp => 17,
        ConnectionProtocol::Other(number) => i32::from(number),
    };
}

/// What:
///     `program_matches` checks a rule's program path against the refused program.
///     `FieldMatch` has three outcomes;
///     its sibling `bool` would not say the rule has no program limit.
/// Why:
///     An empty program in a rule means every program,
///     while another path excludes this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programMatches(rule: BlockingRule, traffic: RefusedTraffic): FieldMatch
/// ```
fn program_matches(
    rule: &BlockingRule,
    traffic: &RefusedTraffic,
) -> FieldMatch {
    if rule.application_name.trim().is_empty() {
        return FieldMatch::Matches;
    }
    // `WindowsPath` compares two Windows paths part by part without letter case.
    let rule_path: WindowsPath = WindowsPath::new(rule.application_name.as_str());
    let traffic_path: WindowsPath = WindowsPath::new(traffic.program.as_str());
    if rule_path == traffic_path {
        return FieldMatch::Matches;
    }
    return FieldMatch::DoesNotMatch;
}

/// What:
///     `protocol_matches` checks a rule's protocol number against the refused protocol.
///     `FieldMatch` is the per-field result;
///     its sibling `bool` would not keep the any-protocol case distinct.
/// Why:
///     A UDP rule must not explain a TCP refusal even when program and port agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolMatches(ruleProtocol: number, refused: ConnectionProtocol): FieldMatch
/// ```
fn protocol_matches(
    rule_protocol: i32,
    refused: ConnectionProtocol,
) -> FieldMatch {
    if rule_protocol == PROTOCOL_ANY || rule_protocol == protocol_number(refused) {
        return FieldMatch::Matches;
    }
    return FieldMatch::DoesNotMatch;
}

/// What:
///     `port_token_matches` checks one port token (`80`, `443-445` or `*`) against a port number.
///     `FieldMatch` distinguishes a mismatch from a token this code cannot parse;
///     its sibling `bool` would turn a strange token into a silent mismatch.
/// Why:
///     Windows writes single ports and ranges in a comma-separated list and an unreadable token must ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portTokenMatches(token: string, port: number): FieldMatch
/// ```
fn port_token_matches(
    token: &str,
    port: u16,
) -> FieldMatch {
    let trimmed: &str = token.trim();
    if trimmed == "*" {
        return FieldMatch::Matches;
    }
    if let Some((left, right)) = trimmed.split_once('-') {
        // `parse::<u16>()` reads a port number; `.ok()` turns a parse error into `None`.
        let start: Option<u16> = left.trim().parse::<u16>().ok();
        let end: Option<u16> = right.trim().parse::<u16>().ok();
        // What: `(Some(start_port), Some(end_port))` tests that both parse and names both values.
        // Why: A bad range must ask instead of being read as a mismatch.
        let (Some(start_port), Some(end_port)) = (start, end) else {
            return FieldMatch::CannotTell;
        };
        if start_port <= port && port <= end_port {
            return FieldMatch::Matches;
        }
        return FieldMatch::DoesNotMatch;
    }
    // `Some(number)` is the present variant of `Option` when the token parses as a port.
    let Some(number) = trimmed.parse::<u16>().ok() else {
        return FieldMatch::CannotTell;
    };
    if number == port {
        return FieldMatch::Matches;
    }
    return FieldMatch::DoesNotMatch;
}

/// What:
///     `port_list_matches` checks a Windows comma-separated port list against one port number.
///     `FieldMatch` carries the three outcomes;
///     its sibling `bool` would hide an unparseable token.
/// Why:
///     A rule's LocalPorts or RemotePorts field may list many ports and ranges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portListMatches(spec: string, port: number): FieldMatch
/// ```
fn port_list_matches(
    spec: &str,
    port: u16,
) -> FieldMatch {
    let trimmed: &str = spec.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return FieldMatch::Matches;
    }
    // `bool` records whether some token needs a question.
    let mut uncertain: bool = false;
    // `.split(',')` walks each comma-separated port token.
    for token in trimmed.split(',') {
        // `match` reads each token result and returns on a match.
        match port_token_matches(token, port) {
            FieldMatch::Matches => return FieldMatch::Matches,
            FieldMatch::CannotTell => uncertain = true,
            FieldMatch::DoesNotMatch => {}
        }
    }
    if uncertain {
        return FieldMatch::CannotTell;
    }
    return FieldMatch::DoesNotMatch;
}

/// What:
///     `ports_match` checks a rule's local and remote port limits against the refusal's two ports.
///     `FieldMatch` is the combined field outcome;
///     its sibling `bool` would drop the uncertain case.
/// Why:
///     Outgoing rules limit the other side's port and the local port in separate fields,
///     and incoming rules swap those sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portsMatch(rule: BlockingRule, traffic: RefusedTraffic): FieldMatch
/// ```
fn ports_match(
    rule: &BlockingRule,
    traffic: &RefusedTraffic,
) -> FieldMatch {
    let local_limit: &str = rule.local_ports.as_str();
    let remote_limit: &str = rule.remote_ports.as_str();
    // What: Both sides name this PC's port as local and the other side's port as remote,
    //       in both directions; `traffic.local_port` and `traffic.remote_port` hold those two.
    // Why: Checking the same pair in both directions needs no direction branch here.
    let local_result: FieldMatch = port_list_matches(local_limit, traffic.local_port);
    let remote_result: FieldMatch = port_list_matches(remote_limit, traffic.remote_port);
    return combined_fields(&[local_result, remote_result]);
}

/// What:
///     `ipv4_mask_prefix` counts the leading one bits of a dotted IPv4 netmask.
///     `Option<u8>` is the prefix length or `None`;
///     its sibling `bool` would not carry the length.
/// Why:
///     Windows writes an IPv4 network limit with a dotted netmask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ipv4MaskPrefix(mask: Ipv4Addr): number | undefined
/// ```
fn ipv4_mask_prefix(mask: Ipv4Addr) -> Option<u8> {
    let bits: u32 = u32::from(mask);
    // `u8` counts leading one bits.
    let mut prefix: u8 = 0;
    while prefix < 32 && (bits & (0x8000_0000u32 >> prefix)) != 0 {
        prefix += 1;
    }
    let remaining: u32 = 0xFFFF_FFFFu32
        .checked_shr(u32::from(prefix))
        .unwrap_or(0);
    if bits & remaining != 0 {
        return None;
    }
    // `Some(prefix)` wraps the prefix length as a present `Option`.
    return Some(prefix);
}

/// What:
///     `ip_in_cidr` says whether an address lies in one address and prefix length.
///     `Option<bool>` is the answer or `None` for an unusable prefix;
///     its sibling `bool` would call an invalid prefix a mismatch.
/// Why:
///     Rule address limits may name a network such as `10.0.0.0/8`.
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
    // `match` pairs the same address family and rejects a mixed pair as not in the network.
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
            // `Some(...)` returns the masked comparison as a present `Option`.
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
            // `Some(...)` returns the masked comparison for the IPv6 pair.
            return Some((host_bits & mask) == (network_bits & mask));
        }
        _ => Some(false),
    };
}

/// What:
///     `cidr_match` parses one `address/prefix` or `address/netmask` token and tests one address.
///     `FieldMatch` carries the three outcomes;
///     its sibling `bool` would hide an unreadable network token.
/// Why:
///     Windows stores both CIDR prefixes and dotted IPv4 netmasks in remote address lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cidrMatch(address: IpAddr, token: string): FieldMatch
/// ```
fn cidr_match(
    address: IpAddr,
    token: &str,
) -> FieldMatch {
    let Some((base_text, mask_text)) = token.split_once('/') else {
        return FieldMatch::CannotTell;
    };
    // `Some(base)` requires a parsed IP address; `None` means the token is unreadable.
    let Some(base) = base_text.trim().parse::<IpAddr>().ok() else {
        return FieldMatch::CannotTell;
    };
    // What: `prefix` holds a numeric prefix length when the mask is a number.
    // Why: Windows writes either `/24` or `/255.255.255.0`.
    let prefix_result: Option<u8> = if let Some(number) = mask_text.trim().parse::<u8>().ok() {
        Some(number)
    } else {
        // `Some(netmask)` requires a dotted IPv4 netmask before counting its one bits.
        let Some(netmask) = mask_text.trim().parse::<Ipv4Addr>().ok() else {
            return FieldMatch::CannotTell;
        };
        ipv4_mask_prefix(netmask)
    };
    let Some(prefix) = prefix_result else {
        return FieldMatch::CannotTell;
    };
    // `match` reads the membership answer; `None` means the prefix did not fit the address family.
    match ip_in_cidr(address, base, prefix) {
        Some(true) => return FieldMatch::Matches,
        Some(false) => return FieldMatch::DoesNotMatch,
        None => return FieldMatch::CannotTell,
    }
}

/// What:
///     `range_match` parses one `first-last` address range and tests one address.
///     `FieldMatch` is the parsed comparison outcome;
///     its sibling `bool` would silently reject a malformed range.
/// Why:
///     Windows address limits may write ranges such as `10.0.0.1-10.0.0.9`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rangeMatch(address: IpAddr, token: string): FieldMatch
/// ```
fn range_match(
    address: IpAddr,
    token: &str,
) -> FieldMatch {
    let Some((left_text, right_text)) = token.split_once('-') else {
        return FieldMatch::CannotTell;
    };
    let Some(left) = left_text.trim().parse::<IpAddr>().ok() else {
        return FieldMatch::CannotTell;
    };
    let Some(right) = right_text.trim().parse::<IpAddr>().ok() else {
        return FieldMatch::CannotTell;
    };
    // What: `match` pairs the address with both range ends in the same family.
    // Why: A mixed-family range is unusable and must ask.
    return match (address, left, right) {
        (IpAddr::V4(host), IpAddr::V4(start), IpAddr::V4(end)) => {
            let value: u32 = u32::from(host);
            if value >= u32::from(start) && value <= u32::from(end) {
                return FieldMatch::Matches;
            }
            return FieldMatch::DoesNotMatch;
        }
        (IpAddr::V6(host), IpAddr::V6(start), IpAddr::V6(end)) => {
            let value: u128 = u128::from(host);
            let start_value: u128 = u128::from(start);
            let end_value: u128 = u128::from(end);
            if value >= start_value && value <= end_value {
                return FieldMatch::Matches;
            }
            return FieldMatch::DoesNotMatch;
        }
        _ => FieldMatch::CannotTell,
    };
}

/// What:
///     `address_token_matches` checks one address token (host,
///     network,
///     range,
///     `*` or a Windows keyword) against one connection address.
///     `FieldMatch` keeps "cannot check" separate from "does not match";
///     its sibling `bool` would send a keyword like `LocalSubnet` to the wrong branch.
/// Why:
///     A rule limited to another address must not keep the question away,
///     while a keyword this code cannot evaluate must ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressTokenMatches(token: string, address: string): FieldMatch
/// ```
fn address_token_matches(
    token: &str,
    address: &str,
) -> FieldMatch {
    let trimmed: &str = token.trim();
    if trimmed == "*" {
        return FieldMatch::Matches;
    }
    if trimmed.eq_ignore_ascii_case("LocalSubnet") {
        return FieldMatch::CannotTell;
    }
    if trimmed.contains('/') {
        // `Some(parsed)` requires a valid connection address to test against a network token.
        let Some(parsed) = address.parse::<IpAddr>().ok() else {
            return FieldMatch::CannotTell;
        };
        return cidr_match(parsed, trimmed);
    }
    if trimmed.contains('-') {
        let Some(parsed) = address.parse::<IpAddr>().ok() else {
            return FieldMatch::CannotTell;
        };
        return range_match(parsed, trimmed);
    }
    let Some(wanted) = trimmed.parse::<IpAddr>().ok() else {
        return FieldMatch::CannotTell;
    };
    let Some(parsed) = address.parse::<IpAddr>().ok() else {
        return FieldMatch::CannotTell;
    };
    if wanted == parsed {
        return FieldMatch::Matches;
    }
    return FieldMatch::DoesNotMatch;
}

/// What:
///     `address_list_matches` checks a Windows comma-separated address list against one address.
///     `FieldMatch` is the combined list result;
///     its sibling `bool` would hide an unevaluated keyword.
/// Why:
///     Both local and remote address limits may name several hosts or networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressListMatches(spec: string, address: string): FieldMatch
/// ```
fn address_list_matches(
    spec: &str,
    address: &str,
) -> FieldMatch {
    let trimmed: &str = spec.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return FieldMatch::Matches;
    }
    // `bool` records whether some address token needs a question.
    let mut uncertain: bool = false;
    for token in trimmed.split(',') {
        // `match` reads each token's result and returns on a definite match.
        match address_token_matches(token, address) {
            FieldMatch::Matches => return FieldMatch::Matches,
            FieldMatch::CannotTell => uncertain = true,
            FieldMatch::DoesNotMatch => {}
        }
    }
    if uncertain {
        return FieldMatch::CannotTell;
    }
    return FieldMatch::DoesNotMatch;
}

/// What:
///     `addresses_match` checks a rule's local and remote address limits against the refusal.
///     `FieldMatch` is the combined address result;
///     its sibling `bool` would turn an unknown keyword into a mismatch.
/// Why:
///     Local and remote address limits are separate fields and both must hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressesMatch(rule: BlockingRule, traffic: RefusedTraffic): FieldMatch
/// ```
fn addresses_match(
    rule: &BlockingRule,
    traffic: &RefusedTraffic,
) -> FieldMatch {
    let local_result: FieldMatch =
        address_list_matches(rule.local_addresses.as_str(), traffic.local_address.as_str());
    let remote_result: FieldMatch =
        address_list_matches(rule.remote_addresses.as_str(), traffic.remote_address.as_str());
    return combined_fields(&[local_result, remote_result]);
}

/// What:
///     `networks_match` checks a rule's network kinds against the active network kinds.
///     `FieldMatch` separates a rule that covers no active network from one covering only some;
///     its sibling `bool` would ask or answer wrongly for one of those cases.
/// Why:
///     A rule limited to one kind of network must not be blamed for a connection on another kind,
///     and when several kinds are active the connection's kind is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function networksMatch(rule: BlockingRule, active: Networks): FieldMatch
/// ```
fn networks_match(
    rule_networks: Networks,
    active: Networks,
) -> FieldMatch {
    let pairs: [(bool, bool); 3] = [
        (rule_networks.domain, active.domain),
        (rule_networks.private, active.private),
        (rule_networks.public, active.public),
    ];
    // `bool` counts how many active network kinds the rule covers.
    let mut covered: usize = 0;
    // `usize` counts active network kinds; its sibling `u32` would need conversions in comparisons.
    let mut active_count: usize = 0;
    for (rule_has, active_has) in pairs {
        if active_has {
            active_count += 1;
            if rule_has {
                covered += 1;
            }
        }
    }
    if active_count == 0 {
        return FieldMatch::CannotTell;
    }
    if covered == 0 {
        return FieldMatch::DoesNotMatch;
    }
    if covered < active_count {
        return FieldMatch::CannotTell;
    }
    return FieldMatch::Matches;
}

/// What:
///     `has_unchecked_limit` says whether a rule limits something the refusal does not name,
///     such as a Windows service,
///     an adapter,
///     a package,
///     an account or a connection security level.
///     `bool` gives the direct answer;
///     its sibling `Option<bool>` has no third answer here.
/// Why:
///     When it cannot be told whether such a rule fits, a question is better than silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasUncheckedLimit(rule: BlockingRule): boolean
/// ```
fn has_unchecked_limit(rule: &BlockingRule) -> bool {
    if !rule.service_name.trim().is_empty() {
        return true;
    }
    if !rule.interface_types.trim().is_empty()
        && !rule.interface_types.trim().eq_ignore_ascii_case("All")
    {
        return true;
    }
    if !rule.interfaces.is_empty()
        || !rule.package_id.trim().is_empty()
        || !rule.user_owner.trim().is_empty()
        || !rule.user_authorized.trim().is_empty()
        || !rule.remote_users_authorized.trim().is_empty()
        || !rule.remote_machines_authorized.trim().is_empty()
        || !rule.icmp_types_and_codes.trim().is_empty()
        || rule.secure_flags != 0
        || rule.unknown_restriction
    {
        return true;
    }
    return false;
}

/// What:
///     `rule_matches_traffic` decides whether one rule stops one refused connection.
///     `RuleMatch` holds the three outcomes;
///     its sibling `bool` could not say a rule's limit cannot be checked.
/// Why:
///     Refusals are matched against the cached rules by their program,
///     protocol,
///     ports,
///     addresses and network kinds through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleMatchesTraffic(rule: BlockingRule, traffic: RefusedTraffic): RuleMatch
/// ```
pub fn rule_matches_traffic(
    rule: &BlockingRule,
    traffic: &RefusedTraffic,
) -> RuleMatch {
    if !rule.enabled || rule.action != Action::Block || rule.direction != traffic.direction {
        return RuleMatch::DoesNotMatch;
    }
    let program_result: FieldMatch = program_matches(rule, traffic);
    if program_result == FieldMatch::DoesNotMatch {
        return RuleMatch::DoesNotMatch;
    }
    let fields: [FieldMatch; 5] = [
        program_result,
        protocol_matches(rule.protocol, traffic.protocol),
        ports_match(rule, traffic),
        addresses_match(rule, traffic),
        networks_match(rule.networks, traffic.active_networks),
    ];
    let combined_fields: RuleMatch = combined(&fields);
    if combined_fields == RuleMatch::DoesNotMatch {
        return RuleMatch::DoesNotMatch;
    }
    if has_unchecked_limit(rule) {
        return RuleMatch::CannotTell;
    }
    return combined_fields;
}

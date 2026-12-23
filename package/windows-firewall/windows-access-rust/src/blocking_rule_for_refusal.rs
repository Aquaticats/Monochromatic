//! What:
//!     Deciding from Windows' refusal event and the known Windows Firewall rules
//!     whether a rule of Windows,
//!     another program or whoever manages the PC stopped one refused connection,
//!     or whether nothing allows it.
//! Why:
//!     The pop-up must ask only when nothing allows the program,
//!     and a rule limited to another port,
//!     address,
//!     network or service must not keep that question away,
//!     so this decision is pure and tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function blockCauseForRefusal(traffic: RefusedTraffic, rules: BlockingRule[]): BlockCause
//! export function blockCauseForRefusalWithNames(traffic: RefusedTraffic, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause
//! ```

/// What:
///     `crate::blocking_rule_matches::stops_traffic` compares a rule with one refused connection.
/// Why:
///     Both the event's named rule and the fallback search use this one comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stopsTraffic } from './blocking_rule_matches.ts';
/// ```
use crate::blocking_rule_matches::stops_traffic;
/// What:
///     `crate::firewall_rule::{ FirewallRule, is_wfwc_rule }` are the plain Windows rule and its wfwc tag test.
/// Why:
///     The service already reads `FirewallRule` values through COM,
///     so the matcher reuses that one rule reading instead of a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, isWfwcRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    FirewallRule,
    is_wfwc_rule,
};
/// What:
///     `crate::refused_connection::ConnectionProtocol` is the refusal's protocol.
/// Why:
///     RefusedTraffic carries the protocol value the event parser produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol } from './refused_connection.ts';
/// ```
use crate::refused_connection::ConnectionProtocol;
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks }` are the rule action,
///     direction and network profile set.
/// Why:
///     A block rule and a refused connection both carry these rule-core values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Direction,
    Networks,
};

/// What:
///     `RefusedTraffic` is one refused connection as the matching decision sees it:
///     program,
///     both addresses and ports,
///     protocol,
///     the event's filter origin text,
///     the active network kinds and whether Windows lets unknown programs out.
/// Why:
///     Matching rules and deciding whether to ask both need these connection facts together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedTraffic = {
///   program: string; direction: Direction; localAddress: string; localPort: number;
///   remoteAddress: string; remotePort: number; protocol: ConnectionProtocol;
///   filterOrigin: string | null; activeNetworks: Networks; outboundAllowsWithoutRule: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefusedTraffic {
    /// The refused program path as Windows reported it.
    pub program: String,
    /// Whether the refused traffic left or arrived at this PC.
    pub direction: Direction,
    /// This PC's address on the refused connection.
    pub local_address: String,
    /// This PC's port on the refused connection.
    pub local_port: u16,
    /// The other computer's address on the refused connection.
    pub remote_address: String,
    /// The other computer's port on the refused connection.
    pub remote_port: u16,
    /// The transport protocol Windows reported for the refused connection.
    pub protocol: ConnectionProtocol,
    /// The `FilterOrigin` field of the event when the Windows version writes one.
    pub filter_origin: Option<String>,
    /// The network kinds this PC is on now.
    pub active_networks: Networks,
    /// Whether Windows allows outgoing traffic that no rule speaks about.
    pub outbound_allows_without_rule: bool,
}

/// What:
///     `BlockingRule` wraps one Windows firewall rule with its registry id,
///     whether policy owns it,
///     and whether a registry field outside the checked limits restricts it.
/// Why:
///     The matcher reads the existing `FirewallRule` fields directly,
///     and these few extra facts come from the registry read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockingRule = { firewallRule: FirewallRule; uniqueName: string | null; managed: boolean; unknownRestriction: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockingRule {
    /// The existing Windows rule reading this matcher compares.
    pub firewall_rule: FirewallRule,
    /// The rule's registry value name used by the event's `FilterOrigin`,
    /// or `None` for a COM rule whose registry name is mapped separately.
    pub unique_name: Option<String>,
    /// Whether whoever manages this PC set the rule in the policy store.
    pub managed: bool,
    /// Whether a registry property outside the checked limits restricts the rule.
    pub unknown_restriction: bool,
}

/// What:
///     `BlockingRuleName` maps one registry rule id to the display name and policy flag.
/// Why:
///     The event's `FilterOrigin` names a local rule by its registry id,
///     so the registry map turns that id into the display name the COM rule carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockingRuleName = { uniqueName: string; displayName: string; managed: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockingRuleName {
    /// The rule's registry value name the event writes as `FilterOrigin`.
    pub unique_name: String,
    /// The display name shown to a person.
    pub display_name: String,
    /// Whether whoever manages this PC set the rule in the policy store.
    pub managed: bool,
}

/// What:
///     `BlockCause` says why Windows refused a connection:
///     a named or unnamed rule of Windows or another program stopped it,
///     or nothing allows it.
/// Why:
///     The service asks a question only for a refusal nothing allows,
///     and lists a rule-blocked program under a rule heading instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockCause = { kind: 'rule'; name: string; managed: boolean } | { kind: 'nothingAllows' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BlockCause {
    /// A rule of Windows,
    /// another program or whoever manages the PC stopped the connection.
    Rule {
        /// The rule's display name,
        /// or empty when Windows gave a rule origin this PC cannot name.
        name: String,
        /// Whether whoever manages this PC set the rule in the policy store.
        managed: bool,
    },
    /// Windows refused the connection because no rule allows it.
    NothingAllows,
}

/// What:
///     `is_default_block_filter_origin` recognizes the names Windows writes in `FilterOrigin`
///     for its own default block filters rather than for a firewall rule.
/// Why:
///     `Default Outbound` means nothing allows the connection,
///     while a rule id in the same field means a rule stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDefaultBlockFilterOrigin(origin: string): boolean
/// ```
pub fn is_default_block_filter_origin(origin: &str) -> bool {
    let lowered: String = origin.trim().to_lowercase();
    let known_filters: [&str; 10] = [
        "default outbound",
        "default inbound",
        "query user default",
        "stealth",
        "wsh default",
        "boot time default",
        "appcontainer loopback",
        "quarantine default",
        "uwp default",
        "unknown",
    ];
    if known_filters.contains(&lowered.as_str()) {
        return true;
    }
    return lowered.starts_with("default ");
}

/// What:
///     `settle_cause` turns a would-be "nothing allows" answer into an unnamed rule cause
///     when Windows lets unknown programs out by default.
/// Why:
///     On a PC where Windows lets programs out,
///     a refusal on the way out always comes from a rule and allowing the program cannot fix it.
///     Visitors are kept out by default on every PC,
///     so nothing changes for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleCause(cause: BlockCause, traffic: RefusedTraffic): BlockCause
/// ```
fn settle_cause(
    cause: BlockCause,
    traffic: &RefusedTraffic,
) -> BlockCause {
    match cause {
        BlockCause::NothingAllows
            if traffic.outbound_allows_without_rule && traffic.direction == Direction::Outgoing =>
        {
            return BlockCause::Rule {
                name: String::new(),
                managed: false,
            };
        }
        other => return other,
    }
}

/// What:
///     `rule_origin_matches` says whether a rule is the one a `FilterOrigin` text names.
/// Why:
///     The event writes a rule's registry id,
///     which is the display name directly or the registry name mapped to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleOriginMatches(rule: BlockingRule, names: BlockingRuleName[], origin: string): boolean
/// ```
fn rule_origin_matches(
    rule: &BlockingRule,
    names: &[BlockingRuleName],
    origin: &str,
) -> bool {
    if let Some(unique) = &rule.unique_name
        && unique.eq_ignore_ascii_case(origin)
    {
        return true;
    }
    if rule.firewall_rule.name.eq_ignore_ascii_case(origin) {
        return true;
    }
    for entry in names {
        if entry.unique_name.eq_ignore_ascii_case(origin)
            && entry
                .display_name
                .eq_ignore_ascii_case(rule.firewall_rule.name.as_str())
        {
            return true;
        }
    }
    return false;
}

/// What:
///     `cause_from_origin` checks the rule the event's `FilterOrigin` names.
/// Why:
///     On newer Windows the event names the rule,
///     so only that rule's limits are checked instead of all cached rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function causeFromOrigin(origin: string, traffic: RefusedTraffic, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause | undefined
/// ```
fn cause_from_origin(
    origin: &str,
    traffic: &RefusedTraffic,
    rules: &[BlockingRule],
    names: &[BlockingRuleName],
) -> Option<BlockCause> {
    for rule in rules {
        if is_wfwc_rule(&rule.firewall_rule) {
            continue;
        }
        if !rule_origin_matches(rule, names, origin) {
            continue;
        }
        if stops_traffic(rule, traffic) {
            return Some(BlockCause::Rule {
                name: rule.firewall_rule.name.clone(),
                managed: rule.managed,
            });
        }
    }
    return None;
}

/// What:
///     `cause_from_rules` searches cached rules when the event did not name a matching rule.
/// Why:
///     Older Windows writes no `FilterOrigin`,
///     and a named rule whose limits differ did not stop this connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function causeFromRules(traffic: RefusedTraffic, rules: BlockingRule[]): BlockCause
/// ```
fn cause_from_rules(
    traffic: &RefusedTraffic,
    rules: &[BlockingRule],
) -> BlockCause {
    for rule in rules {
        if is_wfwc_rule(&rule.firewall_rule) {
            continue;
        }
        if stops_traffic(rule, traffic) {
            return BlockCause::Rule {
                name: rule.firewall_rule.name.clone(),
                managed: rule.managed,
            };
        }
    }
    return BlockCause::NothingAllows;
}

/// What:
///     `block_cause_for_refusal_with_names` decides why Windows refused one connection,
///     using the event's origin,
///     the known rule names and the cached rules.
/// Why:
///     Every refusal recording and pop-up countdown check calls this one decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCauseForRefusalWithNames(traffic: RefusedTraffic, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause
/// ```
pub fn block_cause_for_refusal_with_names(
    traffic: &RefusedTraffic,
    rules: &[BlockingRule],
    names: &[BlockingRuleName],
) -> BlockCause {
    let origin: Option<&str> = traffic
        .filter_origin
        .as_deref()
        .map(str::trim)
        .filter(|text| return !text.is_empty());
    if let Some(origin_text) = origin {
        if is_default_block_filter_origin(origin_text) {
            return settle_cause(BlockCause::NothingAllows, traffic);
        }
        if let Some(cause) = cause_from_origin(origin_text, traffic, rules, names) {
            return settle_cause(cause, traffic);
        }
    }
    let cause: BlockCause = cause_from_rules(traffic, rules);
    return settle_cause(cause, traffic);
}

/// What:
///     `block_cause_for_refusal` is the same decision when no registry name map is available.
/// Why:
///     Linux tests and callers with only COM rules use this shorter entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCauseForRefusal(traffic: RefusedTraffic, rules: BlockingRule[]): BlockCause
/// ```
pub fn block_cause_for_refusal(
    traffic: &RefusedTraffic,
    rules: &[BlockingRule],
) -> BlockCause {
    return block_cause_for_refusal_with_names(traffic, rules, &[]);
}

/// What:
///     `mod tests` declares the sidecar test file beside this module.
/// Why:
///     The matching controls need no Windows and live beside the code on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `blocking_rule_for_refusal_tests.ts` beside `blocking_rule_for_refusal.ts`.
/// ```
#[cfg(test)]
#[path = "blocking_rule_for_refusal_tests.rs"]
mod tests;

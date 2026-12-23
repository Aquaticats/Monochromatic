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
///     `crate::blocking_rule_matches::rule_matches_traffic` compares a rule's program,
///     protocol,
///     ports,
///     addresses and networks with one refused connection.
/// Why:
///     Both the event's named rule and the fallback search use this one comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleMatchesTraffic } from './blocking_rule_matches.ts';
/// ```
use crate::blocking_rule_matches::rule_matches_traffic;
/// What:
///     `crate::blocking_rule_matches::RuleMatch` is matches,
///     does not match or cannot tell.
/// Why:
///     This module re-exports it beside the cause values that use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleMatch } from './blocking_rule_matches.ts';
/// ```
pub use crate::blocking_rule_matches::RuleMatch;
/// What:
///     `crate::firewall_rule::{ FirewallRule, is_wfwc_rule }` are the plain Windows rule and its wfwc tag test.
/// Why:
///     The service reads rules as `FirewallRule` and turns them into the matcher's rule value.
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
    Action,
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
///     Its sibling is `RefusedConnection`,
///     which also carries event time and no rule-matching context.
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
    /// `String` owns the path; its sibling `&str` could not outlive the event row.
    pub program: String,
    /// Whether the refused traffic left or arrived at this PC.
    pub direction: Direction,
    /// This PC's address on the refused connection.
    /// `String` holds text in IPv4 or IPv6 form; its sibling `IpAddr` cannot hold an unreadable event value.
    pub local_address: String,
    /// This PC's port on the refused connection.
    /// `u16` holds a port; its sibling `u32` would allow values outside the port range.
    pub local_port: u16,
    /// The other computer's address on the refused connection.
    pub remote_address: String,
    /// The other computer's port on the refused connection.
    pub remote_port: u16,
    /// The transport protocol Windows reported for the refused connection.
    pub protocol: ConnectionProtocol,
    /// The `FilterOrigin` field of the event when the Windows version writes one.
    pub filter_origin: Option<String>,
    /// The network kinds this PC is on now,
    /// so a rule limited to one kind can be compared with them.
    pub active_networks: Networks,
    /// Whether Windows allows outgoing traffic that no rule speaks about.
    pub outbound_allows_without_rule: bool,
}

/// What:
///     `BlockingRule` is one Windows Firewall rule in the fields needed to decide whether it blocked a connection,
///     with its display name,
///     registry name and whether policy owns it.
///     Its sibling is `FirewallRule`,
///     which has the same properties plus ones written back by COM.
/// Why:
///     The matcher can also receive a policy rule parsed from the registry,
///     whose full COM object does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockingRule = {
///   name: string; uniqueName: string | null; managed: boolean; isWfwc: boolean;
///   enabled: boolean; action: Action; direction: Direction;
///   applicationName: string; serviceName: string; protocol: number;
///   localPorts: string; remotePorts: string; localAddresses: string; remoteAddresses: string;
///   icmpTypesAndCodes: string; interfaceTypes: string; interfaces: string[];
///   packageId: string; userOwner: string; userAuthorized: string;
///   remoteUsersAuthorized: string; remoteMachinesAuthorized: string;
///   secureFlags: number; networks: Networks; unknownRestriction: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockingRule {
    /// The rule's display name shown to a person.
    pub name: String,
    /// The rule's registry value name used by the event's `FilterOrigin`,
    /// or `None` when only the display name is known.
    pub unique_name: Option<String>,
    /// Whether whoever manages this PC set the rule in the policy store.
    pub managed: bool,
    /// Whether wfwc itself made the rule.
    pub is_wfwc: bool,
    /// Whether Windows enforces the rule.
    pub enabled: bool,
    /// Whether the rule allows or blocks.
    pub action: Action,
    /// Whether traffic leaves or arrives at this PC.
    pub direction: Direction,
    /// The program file the rule names,
    /// or empty for every program.
    pub application_name: String,
    /// The Windows service name the rule is limited to,
    /// or empty.
    pub service_name: String,
    /// The IP protocol number,
    /// with `PROTOCOL_ANY` for every protocol.
    pub protocol: i32,
    /// This PC's ports as Windows writes them.
    pub local_ports: String,
    /// The other side's ports as Windows writes them.
    pub remote_ports: String,
    /// This PC's addresses as Windows writes them.
    pub local_addresses: String,
    /// The other side's addresses as Windows writes them.
    pub remote_addresses: String,
    /// ICMP types and codes as Windows writes them,
    /// or empty.
    pub icmp_types_and_codes: String,
    /// The interface kinds as Windows writes them,
    /// normally `All`.
    pub interface_types: String,
    /// Named network adapters the rule is limited to,
    /// empty for all adapters.
    pub interfaces: Vec<String>,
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
    /// The network profiles the rule applies to.
    pub networks: Networks,
    /// Whether a registry property outside the checked fields limits the rule.
    pub unknown_restriction: bool,
}

/// What:
///     `BlockingRuleName` maps one registry rule id to the display name and policy flag
///     for rules whose full properties this process did not read.
///     Its sibling is `BlockingRule`,
///     which also carries limits for matching.
/// Why:
///     The event's `FilterOrigin` names the registry id of a policy rule,
///     so its name is known even though the rule is not in the local COM store.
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
///     Its sibling is a bare rule name,
///     which would not say the difference between "no rule yet" and "a rule makes asking useless".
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
///     The `From<&FirewallRule>` implementation copies one COM rule into the fields the matcher reads.
/// Why:
///     The service already reads `FirewallRule` values and needs their matching form without Windows calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingRuleFromFirewallRule(rule: FirewallRule): BlockingRule
/// ```
impl From<&FirewallRule> for BlockingRule {
    /// What:
    ///     `from` builds the matcher value from one plain Windows rule.
    /// Why:
    ///     Callers convert cached rules once and then match many refusals against them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from(rule: FirewallRule): BlockingRule
    /// ```
    fn from(rule: &FirewallRule) -> Self {
        // `BlockingRule { ... }` copies the fields the matcher reads and marks COM rules as local.
        return Self {
            name: rule.name.clone(),
            unique_name: None,
            managed: false,
            is_wfwc: is_wfwc_rule(rule),
            enabled: rule.enabled,
            action: rule.action,
            direction: rule.direction,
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
            package_id: rule.package_id.clone(),
            user_owner: rule.user_owner.clone(),
            user_authorized: rule.user_authorized.clone(),
            remote_users_authorized: rule.remote_users_authorized.clone(),
            remote_machines_authorized: rule.remote_machines_authorized.clone(),
            secure_flags: rule.secure_flags,
            networks: rule.networks,
            unknown_restriction: false,
        };
    }
}

/// What:
///     `is_default_block_filter_origin` recognizes the names Windows writes in `FilterOrigin`
///     for its own default block filters rather than for a firewall rule.
///     `bool` is enough here;
///     its sibling `Option<&str>` would also need a caller to say why it is not a rule.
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
    if lowered.starts_with("default ") {
        return true;
    }
    return false;
}

/// What:
///     `settle_cause` turns a would-be "nothing allows" answer into an unnamed rule cause
///     when Windows lets unknown programs out by default.
///     `BlockCause` is the same enum before and after;
///     its sibling `bool` would only say whether a rule was found.
/// Why:
///     On a PC where Windows lets programs out,
///     a refusal always comes from a rule and allowing the program cannot fix it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleCause(cause: BlockCause, traffic: RefusedTraffic): BlockCause
/// ```
fn settle_cause(
    cause: BlockCause,
    traffic: &RefusedTraffic,
) -> BlockCause {
    // `match` checks the one cause that changes under the outbound default.
    match cause {
        BlockCause::NothingAllows if traffic.outbound_allows_without_rule => {
            return BlockCause::Rule {
                name: String::new(),
                managed: false,
            };
        }
        other => return other,
    }
}

/// What:
///     `rule_by_origin` finds the cached rule a non-empty `FilterOrigin` names,
///     comparing the registry id and the display name without letter case.
///     `Option<&BlockingRule>` is the first matching rule or nothing;
///     its sibling `bool` would lose the rule to compare.
/// Why:
///     The event names a rule by its registry id,
///     which is its unique name or its display name when a person made it by that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleByOrigin(origin: string, rules: BlockingRule[]): BlockingRule | undefined
/// ```
fn rule_by_origin<'rules>(
    origin: &str,
    rules: &'rules [BlockingRule],
) -> Option<&'rules BlockingRule> {
    for rule in rules {
        if rule.is_wfwc {
            continue;
        }
        if let Some(unique) = &rule.unique_name
            && unique.eq_ignore_ascii_case(origin)
        {
            return Some(rule);
        }
        if rule.name.eq_ignore_ascii_case(origin) {
            return Some(rule);
        }
    }
    return None;
}

/// What:
///     `name_by_origin` finds the display name and policy flag for a `FilterOrigin` id in the name map.
///     `Option<BlockingRuleName>` is the mapped entry or nothing;
///     its sibling `Option<&str>` would lose whether policy owns the rule.
/// Why:
///     Policy rules are not in the COM store,
///     so the registry name map is how their id becomes a display name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameByOrigin(origin: string, names: BlockingRuleName[]): BlockingRuleName | undefined
/// ```
fn name_by_origin(
    origin: &str,
    names: &[BlockingRuleName],
) -> Option<BlockingRuleName> {
    for entry in names {
        if entry.unique_name.eq_ignore_ascii_case(origin)
            || entry.display_name.eq_ignore_ascii_case(origin)
        {
            return Some(entry.clone());
        }
    }
    return None;
}

/// What:
///     `cause_from_origin` decides from the event's `FilterOrigin` text when it is present.
///     `Option<BlockCause>` is the decided cause or `None` when the text needs the fallback rule search;
///     its sibling `BlockCause` alone could not say "not decided here".
/// Why:
///     Newer Windows names the exact rule or the default block filter in the event,
///     and this avoids reading or searching every rule for each refusal.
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
    if is_default_block_filter_origin(origin) {
        return Some(BlockCause::NothingAllows);
    }
    if let Some(rule) = rule_by_origin(origin, rules) {
        // `match` reads the rule's limits against this connection.
        match rule_matches_traffic(rule, traffic) {
            RuleMatch::Matches => {
                return Some(BlockCause::Rule {
                    name: rule.name.clone(),
                    managed: rule.managed,
                });
            }
            RuleMatch::CannotTell => return Some(BlockCause::NothingAllows),
            RuleMatch::DoesNotMatch => {}
        }
    }
    if let Some(entry) = name_by_origin(origin, names) {
        return Some(BlockCause::Rule {
            name: entry.display_name,
            managed: entry.managed,
        });
    }
    if rule_by_origin(origin, rules).is_none() {
        return Some(BlockCause::Rule {
            name: origin.to_string(),
            managed: false,
        });
    }
    return None;
}

/// What:
///     `cause_from_rules` searches the cached rules when the event did not name a usable rule.
///     `BlockCause` is the found rule,
///     a question when a limit cannot be checked,
///     or nothing allows.
///     Its sibling `Option<BlockCause>` would hide that this search always decides.
/// Why:
///     Older Windows writes no `FilterOrigin`,
///     and the rules themselves then decide which rule fits this connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function causeFromRules(traffic: RefusedTraffic, rules: BlockingRule[]): BlockCause
/// ```
fn cause_from_rules(
    traffic: &RefusedTraffic,
    rules: &[BlockingRule],
) -> BlockCause {
    // `bool` records whether some plausible rule had a limit this code cannot check.
    let mut uncertain: bool = false;
    for rule in rules {
        if rule.is_wfwc {
            continue;
        }
        // `match` reads each rule's comparison against this connection.
        match rule_matches_traffic(rule, traffic) {
            RuleMatch::Matches => {
                return BlockCause::Rule {
                    name: rule.name.clone(),
                    managed: rule.managed,
                };
            }
            RuleMatch::CannotTell => uncertain = true,
            RuleMatch::DoesNotMatch => {}
        }
    }
    if uncertain {
        return BlockCause::NothingAllows;
    }
    return BlockCause::NothingAllows;
}

/// What:
///     `block_cause_for_refusal_with_names` decides why Windows refused one connection,
///     using the event's origin,
///     the known rule names and the cached rules.
///     `BlockCause` is the one answer;
///     its sibling `Option<BlockCause>` would leave callers to guess an unknown case.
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
    if let Some(origin_text) = origin
        && let Some(cause) = cause_from_origin(origin_text, traffic, rules, names)
    {
        return settle_cause(cause, traffic);
    }
    let cause: BlockCause = cause_from_rules(traffic, rules);
    return settle_cause(cause, traffic);
}

/// What:
///     `block_cause_for_refusal` is the same decision when no registry name map is available.
///     `BlockCause` is the one answer;
///     its sibling with names could name a policy rule from its registry entry.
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

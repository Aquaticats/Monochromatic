//! Controls for deciding whether a rule of Windows or another program stopped one refusal.

/// What:
///     `super::*` brings the matching types and functions of this module into the test module.
/// Why:
///     The controls call the public matcher directly without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as matching from './blocking_rule_for_refusal.ts';
/// ```
use super::*;
/// What:
///     `crate::firewall_rule::FirewallRule` is one rule read from Windows.
/// Why:
///     The controls start from the same rule value the service reads from COM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `crate::refused_connection::ConnectionProtocol` is TCP, UDP or another protocol number.
/// Why:
///     A refusal and a rule's protocol number compare through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol } from './refused_connection.ts';
/// ```
use crate::refused_connection::ConnectionProtocol;
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks }` are the rule action, direction and profile set.
/// Why:
///     The controls build block rules that apply on chosen networks and directions.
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

/// Builds one enabled outgoing block rule for a program with no limits.
fn basic_rule(program: &str) -> BlockingRule {
    let rule: FirewallRule = FirewallRule {
        name: "Test block".to_string(),
        description: String::new(),
        grouping: String::new(),
        application_name: program.to_string(),
        service_name: String::new(),
        protocol: 256,
        local_ports: String::new(),
        remote_ports: String::new(),
        local_addresses: "*".to_string(),
        remote_addresses: "*".to_string(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: Direction::Outgoing,
        action: Action::Block,
        networks: Networks {
            domain: true,
            private: true,
            public: true,
        },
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
    return BlockingRule::from(&rule);
}

/// Builds one refusal of win2.exe to an IPv4 address and port.
fn traffic(
    port: u16,
    address: &str,
) -> RefusedTraffic {
    return RefusedTraffic {
        program: r"C:\trial-allow\win2.exe".to_string(),
        direction: Direction::Outgoing,
        local_address: "10.0.2.15".to_string(),
        local_port: 50000,
        remote_address: address.to_string(),
        remote_port: port,
        protocol: ConnectionProtocol::Tcp,
        filter_origin: None,
        active_networks: Networks {
            domain: true,
            private: true,
            public: true,
        },
        outbound_allows_without_rule: false,
    };
}

/// The rule's failure to match another port keeps the refusal as "nothing allows".
#[test]
fn rule_limited_to_another_port_does_not_match() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.remote_ports = "443".to_string();
    let refusal: RefusedTraffic = traffic(80, "1.1.1.1");
    assert_eq!(rule_matches_traffic(&rule, &refusal), RuleMatch::DoesNotMatch);
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::NothingAllows
    );
}

/// The rule limited to the refused port matches and is named.
#[test]
fn rule_limited_to_the_refused_port_matches() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.remote_ports = "80,443-445".to_string();
    let refusal: RefusedTraffic = traffic(443, "1.1.1.1");
    assert_eq!(rule_matches_traffic(&rule, &refusal), RuleMatch::Matches);
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::Rule {
            name: "Test block".to_string(),
            managed: false,
        }
    );
}

/// A rule limited to another remote address does not match.
#[test]
fn rule_limited_to_another_address_does_not_match() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.remote_addresses = "8.8.8.8".to_string();
    assert_eq!(
        rule_matches_traffic(&rule, &traffic(443, "1.1.1.1")),
        RuleMatch::DoesNotMatch
    );
    rule.remote_addresses = "1.1.1.0/255.255.255.0".to_string();
    assert_eq!(
        rule_matches_traffic(&rule, &traffic(443, "1.1.1.1")),
        RuleMatch::Matches
    );
    rule.remote_addresses = "1.1.1.1-1.1.1.9".to_string();
    assert_eq!(
        rule_matches_traffic(&rule, &traffic(443, "1.1.1.5")),
        RuleMatch::Matches
    );
}

/// A rule limited to a network kind that is not the active one does not match,
/// while one with some active and some inactive networks cannot be told.
#[test]
fn rule_limited_to_a_network_kind_matches_only_when_the_connection_network_is_known() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.networks = Networks {
        domain: false,
        private: true,
        public: false,
    };
    let mut refusal: RefusedTraffic = traffic(443, "1.1.1.1");
    refusal.active_networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    assert_eq!(rule_matches_traffic(&rule, &refusal), RuleMatch::DoesNotMatch);
    refusal.active_networks = Networks {
        domain: false,
        private: true,
        public: true,
    };
    assert_eq!(rule_matches_traffic(&rule, &refusal), RuleMatch::CannotTell);
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::NothingAllows
    );
}

/// A rule tied to one Windows service cannot be checked and asks instead.
#[test]
fn rule_tied_to_a_service_asks_instead_of_naming_it() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.service_name = "Dnscache".to_string();
    let refusal: RefusedTraffic = traffic(443, "1.1.1.1");
    assert_eq!(rule_matches_traffic(&rule, &refusal), RuleMatch::CannotTell);
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::NothingAllows
    );
}

/// The event's rule origin names the rule directly and maps to its display name and policy source.
#[test]
fn filter_origin_names_a_local_and_a_managed_rule() {
    let mut local: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    local.name = "trial-win-block".to_string();
    local.unique_name = Some("{47768149-1fd2-4bee-a46f-bffb564aca29}".to_string());
    let mut refused: RefusedTraffic = traffic(443, "1.1.1.1");
    refused.filter_origin = Some("{47768149-1fd2-4bee-a46f-bffb564aca29}".to_string());
    assert_eq!(
        block_cause_for_refusal(&refused, &[local]),
        BlockCause::Rule {
            name: "trial-win-block".to_string(),
            managed: false,
        }
    );
    let managed: BlockingRuleName = BlockingRuleName {
        unique_name: "policy-block-gpo".to_string(),
        display_name: "Policy block".to_string(),
        managed: true,
    };
    refused.filter_origin = Some("policy-block-gpo".to_string());
    assert_eq!(
        block_cause_for_refusal_with_names(&refused, &[], &[managed]),
        BlockCause::Rule {
            name: "Policy block".to_string(),
            managed: true,
        }
    );
}

/// The default outbound marker means nothing allows the connection.
#[test]
fn default_outbound_origin_asks_about_the_program() {
    let mut refused: RefusedTraffic = traffic(443, "1.1.1.1");
    refused.filter_origin = Some("Default Outbound".to_string());
    let rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    assert_eq!(
        block_cause_for_refusal(&refused, &[rule]),
        BlockCause::NothingAllows
    );
}

/// An origin rule whose port does not fit the connection does not count as blocking it.
#[test]
fn origin_rule_for_another_port_does_not_suppress_the_question() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.name = "only-443".to_string();
    rule.unique_name = Some("only-443".to_string());
    rule.remote_ports = "443".to_string();
    let mut refused: RefusedTraffic = traffic(80, "1.1.1.1");
    refused.filter_origin = Some("only-443".to_string());
    assert_eq!(
        block_cause_for_refusal(&refused, &[rule]),
        BlockCause::NothingAllows
    );
}

/// When Windows lets programs out by default the refusal must come from a rule,
/// so a missing rule is still a rule cause with no name.
#[test]
fn allow_by_default_unknown_refusal_is_a_named_or_unnamed_rule() {
    let mut refused: RefusedTraffic = traffic(443, "1.1.1.1");
    refused.outbound_allows_without_rule = true;
    assert_eq!(
        block_cause_for_refusal(&refused, &[]),
        BlockCause::Rule {
            name: String::new(),
            managed: false,
        }
    );
}

/// An incoming rule on the same protocol and local port matches an incoming refusal.
#[test]
fn incoming_rule_matches_its_local_port() {
    let mut rule: BlockingRule = basic_rule("");
    rule.direction = Direction::Incoming;
    rule.protocol = 6;
    rule.local_ports = "445".to_string();
    let refusal: RefusedTraffic = RefusedTraffic {
        direction: Direction::Incoming,
        local_address: "10.0.2.15".to_string(),
        local_port: 445,
        remote_address: "10.0.2.20".to_string(),
        remote_port: 50000,
        ..traffic(443, "1.1.1.1")
    };
    assert_eq!(rule_matches_traffic(&rule, &refusal), RuleMatch::Matches);
}

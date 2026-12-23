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
///     `crate::blocking_rule_matches::stops_traffic` checks one rule against one connection.
/// Why:
///     The controls assert the rule comparison directly beside the cause decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stopsTraffic } from './blocking_rule_matches.ts';
/// ```
use crate::blocking_rule_matches::stops_traffic;
/// What:
///     `crate::firewall_rule::FirewallRule` is one rule read from Windows or parsed from registry text.
/// Why:
///     The controls start from the same rule value the service reads from COM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `crate::refused_connection::ConnectionProtocol` is TCP,
///     UDP or another protocol number.
/// Why:
///     A refusal and a rule's protocol number compare through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol } from './refused_connection.ts';
/// ```
use crate::refused_connection::ConnectionProtocol;
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks }` are the rule action,
///     direction and profile set.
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
    return BlockingRule {
        firewall_rule: rule,
        unique_name: None,
        managed: false,
        unknown_restriction: false,
    };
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
    rule.firewall_rule.remote_ports = "443".to_string();
    let refusal: RefusedTraffic = traffic(80, "1.1.1.1");
    assert!(!stops_traffic(&rule, &refusal));
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::NothingAllows
    );
}

/// The rule limited to the refused port matches and is named.
#[test]
fn rule_limited_to_the_refused_port_matches() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.firewall_rule.remote_ports = "80,443-445".to_string();
    let refusal: RefusedTraffic = traffic(443, "1.1.1.1");
    assert!(stops_traffic(&rule, &refusal));
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::Rule {
            name: "Test block".to_string(),
            managed: false,
        }
    );
}

/// A rule limited to another remote address does not match,
/// while a network and a range do.
#[test]
fn rule_limited_to_another_address_does_not_match() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.firewall_rule.remote_addresses = "8.8.8.8".to_string();
    assert!(!stops_traffic(&rule, &traffic(443, "1.1.1.1")));
    rule.firewall_rule.remote_addresses = "1.1.1.0/255.255.255.0".to_string();
    assert!(stops_traffic(&rule, &traffic(443, "1.1.1.1")));
    rule.firewall_rule.remote_addresses = "1.1.1.1-1.1.1.9".to_string();
    assert!(stops_traffic(&rule, &traffic(443, "1.1.1.5")));
}

/// A rule limited to a network kind matches only when it covers every active kind.
#[test]
fn rule_limited_to_a_network_kind_matches_only_when_the_connection_network_is_known() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.firewall_rule.networks = Networks {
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
    assert!(!stops_traffic(&rule, &refusal));
    refusal.active_networks = Networks {
        domain: false,
        private: true,
        public: true,
    };
    assert!(!stops_traffic(&rule, &refusal));
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::NothingAllows
    );
}

/// A rule tied to one Windows service cannot be checked and asks instead.
#[test]
fn rule_tied_to_a_service_asks_instead_of_naming_it() {
    let mut rule: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    rule.firewall_rule.service_name = "Dnscache".to_string();
    let refusal: RefusedTraffic = traffic(443, "1.1.1.1");
    assert!(!stops_traffic(&rule, &refusal));
    assert_eq!(
        block_cause_for_refusal(&refusal, &[rule]),
        BlockCause::NothingAllows
    );
}

/// The event's rule origin names the local rule by registry id or by display name,
/// and names a policy rule with its policy flag.
#[test]
fn filter_origin_names_a_local_and_a_managed_rule() {
    let mut local: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    local.firewall_rule.name = "trial-win-block".to_string();
    let names: [BlockingRuleName; 1] = [BlockingRuleName {
        unique_name: "{47768149-1fd2-4bee-a46f-bffb564aca29}".to_string(),
        display_name: "trial-win-block".to_string(),
        managed: false,
    }];
    let mut refused: RefusedTraffic = traffic(443, "1.1.1.1");
    refused.filter_origin = Some("{47768149-1fd2-4bee-a46f-bffb564aca29}".to_string());
    assert_eq!(
        block_cause_for_refusal_with_names(&refused, &[local], &names),
        BlockCause::Rule {
            name: "trial-win-block".to_string(),
            managed: false,
        }
    );
    let mut managed: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    managed.firewall_rule.name = "Policy block".to_string();
    managed.unique_name = Some("policy-block-gpo".to_string());
    managed.managed = true;
    refused.filter_origin = Some("policy-block-gpo".to_string());
    assert_eq!(
        block_cause_for_refusal_with_names(&refused, &[managed], &[]),
        BlockCause::Rule {
            name: "Policy block".to_string(),
            managed: true,
        }
    );
}

/// A policy rule blocked by an unknown registry field asks instead of naming it.
#[test]
fn policy_rule_with_unknown_restriction_asks() {
    let mut managed: BlockingRule = basic_rule(r"C:\trial-allow\win2.exe");
    managed.firewall_rule.name = "Policy block".to_string();
    managed.unique_name = Some("policy-block-gpo".to_string());
    managed.managed = true;
    managed.unknown_restriction = true;
    let mut refused: RefusedTraffic = traffic(443, "1.1.1.1");
    refused.filter_origin = Some("policy-block-gpo".to_string());
    assert_eq!(
        block_cause_for_refusal(&refused, &[managed]),
        BlockCause::NothingAllows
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
    rule.firewall_rule.name = "only-443".to_string();
    rule.unique_name = Some("only-443".to_string());
    rule.firewall_rule.remote_ports = "443".to_string();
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

/// How Windows treats programs going out says nothing about visitors:
/// they are kept out until something lets them in,
/// also on a PC where every program may go out.
#[test]
fn a_visitor_nothing_lets_in_is_not_said_to_be_stopped_by_a_rule() {
    for origin in [None, Some("Default Inbound".to_string())] {
        let refusal: RefusedTraffic = RefusedTraffic {
            direction: Direction::Incoming,
            outbound_allows_without_rule: true,
            filter_origin: origin,
            ..traffic(443, "1.1.1.1")
        };
        assert_eq!(
            block_cause_for_refusal(&refusal, &[]),
            BlockCause::NothingAllows
        );
    }
}

/// An incoming rule on the same protocol and local port matches an incoming refusal.
#[test]
fn incoming_rule_matches_its_local_port() {
    let mut rule: BlockingRule = basic_rule("");
    rule.firewall_rule.direction = Direction::Incoming;
    rule.firewall_rule.protocol = 6;
    rule.firewall_rule.local_ports = "445".to_string();
    let refusal: RefusedTraffic = RefusedTraffic {
        direction: Direction::Incoming,
        local_address: "10.0.2.15".to_string(),
        local_port: 445,
        remote_address: "10.0.2.20".to_string(),
        remote_port: 50000,
        ..traffic(443, "1.1.1.1")
    };
    assert!(stops_traffic(&rule, &refusal));
}

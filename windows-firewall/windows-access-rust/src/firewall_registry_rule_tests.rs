//! Controls for parsing one firewall rule value from the registry.

/// What:
///     `super::*` brings the parsing functions of this module into the test module.
/// Why:
///     The controls call the parser and matcher without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as registryRule from './firewall_registry_rule.ts';
/// ```
use super::*;
/// What:
///     `crate::blocking_rule_for_refusal::{ block_cause_for_refusal, BlockCause }`
///     decides the cause from a parsed policy rule and an event origin.
/// Why:
///     A policy rule from the registry must name itself in the refused list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockCauseForRefusal, BlockCause } from './blocking_rule_for_refusal.ts';
/// ```
use crate::blocking_rule_for_refusal::{
    BlockCause,
    block_cause_for_refusal,
};

/// A simple policy rule value becomes a blocking rule with its display name and managed flag.
#[test]
fn policy_rule_value_parses_name_program_and_policy_flag() {
    let data: &str = r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\trial-allow\win2.exe|Name=policy-block-gpo|";
    let rule: crate::blocking_rule_for_refusal::BlockingRule =
        blocking_rule_from_registry_data("policy-block-gpo", data, true);
    assert_eq!(rule.firewall_rule.name, "policy-block-gpo");
    assert!(rule.managed);
    assert_eq!(rule.firewall_rule.action, wfwc_rule_core::Action::Block);
    assert_eq!(
        rule.firewall_rule.direction,
        wfwc_rule_core::Direction::Outgoing
    );
    assert_eq!(
        rule.firewall_rule.application_name,
        r"C:\trial-allow\win2.exe"
    );
    assert!(!rule.unknown_restriction);
    let traffic: crate::blocking_rule_for_refusal::RefusedTraffic =
        crate::blocking_rule_for_refusal::RefusedTraffic {
            program: r"C:\trial-allow\win2.exe".to_string(),
            direction: wfwc_rule_core::Direction::Outgoing,
            local_address: "10.0.2.15".to_string(),
            local_port: 50000,
            remote_address: "1.1.1.1".to_string(),
            remote_port: 80,
            protocol: crate::refused_connection::ConnectionProtocol::Tcp,
            filter_origin: Some("policy-block-gpo".to_string()),
            active_networks: wfwc_rule_core::Networks {
                domain: true,
                private: true,
                public: true,
            },
            outbound_allows_without_rule: true,
        };
    assert_eq!(
        block_cause_for_refusal(&traffic, &[rule]),
        BlockCause::Rule {
            name: "policy-block-gpo".to_string(),
            managed: true,
        }
    );
}

/// A policy rule whose registry id is a GUID shows the display name stored in its value.
#[test]
fn registry_value_name_maps_to_its_display_name() {
    let data: &str = "v2.33|Action=Block|Active=TRUE|Dir=Out|Name=Policy block|";
    assert_eq!(
        display_name_from_registry_data("policy", data),
        "Policy block"
    );
    assert_eq!(
        display_name_from_registry_data("policy", "v2.33|Action=Block"),
        "policy"
    );
}

/// A rule value with an unknown restriction asks instead of matching.
#[test]
fn unknown_restriction_field_marks_the_rule_uncertain() {
    let data: &str = "v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\\win2.exe|Name=odd|Mystery=1|";
    let rule: crate::blocking_rule_for_refusal::BlockingRule =
        blocking_rule_from_registry_data("odd", data, false);
    assert!(rule.unknown_restriction);
}

/// A port and profile in the value are read into the matcher fields.
#[test]
fn ports_and_profiles_parse_from_the_value() {
    let data: &str = "v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\\win2.exe|Protocol=6|RPort=80|Profile=Domain|Profile=Private|Name=limited|";
    let rule: crate::blocking_rule_for_refusal::BlockingRule =
        blocking_rule_from_registry_data("limited", data, true);
    assert_eq!(rule.firewall_rule.protocol, 6);
    assert_eq!(rule.firewall_rule.remote_ports, "80");
    assert!(rule.firewall_rule.networks.domain);
    assert!(rule.firewall_rule.networks.private);
    assert!(!rule.firewall_rule.networks.public);
    assert!(!rule.unknown_restriction);
}

/// A policy rule matches its COM copy when the shared fields agree and ignores the program path's case.
#[test]
fn same_policy_rule_matches_com_copy() {
    let data: &str = r"v2.33|Action=Block|Active=TRUE|Dir=Out|App=C:\trial-allow\win2.exe|Name=policy-block-gpo|";
    let registry: crate::firewall_rule::FirewallRule =
        blocking_rule_from_registry_data("policy-block-gpo", data, true).firewall_rule;
    let mut com: crate::firewall_rule::FirewallRule = registry.clone();
    com.application_name = r"c:\TRIAL-ALLOW\win2.exe".to_string();
    assert!(same_policy_rule(&registry, &com));
    com.action = wfwc_rule_core::Action::Allow;
    assert!(!same_policy_rule(&registry, &com));
    let mut other: crate::firewall_rule::FirewallRule = registry.clone();
    other.remote_ports = "80".to_string();
    assert!(!same_policy_rule(&registry, &other));
}

//! Controls for translating another program's rule both ways.

/// What:
///     `super::*` brings both translation functions of `other_rule.rs` into this test file:
///     `firewall_rule_from_other` and `other_rule_from_firewall`,
///     private names included.
/// Why:
///     The one round-trip control calls both in turn to check that a complete other rule
///     survives the translation unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as otherRule from './other_rule.ts';
/// ```
use super::*;
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks }` build one complete rule value.
/// Why:
///     The round-trip test fills every field,
///     including these shared enums.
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

/// One other rule with every field filled survives both translations unchanged.
#[test]
fn other_rule_round_trips_through_firewall_rule() {
    let original: OtherRule = OtherRule {
        name: "Java".to_string(),
        description: "A rule Windows made".to_string(),
        grouping: "Windows".to_string(),
        managed: false,
        application_name: r"C:\Java\bin\java.exe".to_string(),
        service_name: "SharedAccess".to_string(),
        protocol: 6,
        local_ports: "25565".to_string(),
        remote_ports: "443".to_string(),
        local_addresses: "127.0.0.1".to_string(),
        remote_addresses: "LocalSubnet".to_string(),
        icmp_types_and_codes: "8:0".to_string(),
        interface_types: "All".to_string(),
        interfaces: vec!["Ethernet".to_string()],
        direction: Direction::Incoming,
        action: Action::Block,
        networks: Networks::HOME,
        enabled: true,
        edge_traversal: true,
        edge_traversal_options: 3,
        package_id: "Package_1".to_string(),
        user_owner: "S-1-5-18".to_string(),
        user_authorized: "D:AI".to_string(),
        remote_users_authorized: "S-1-5-11".to_string(),
        remote_machines_authorized: "S-1-5-9".to_string(),
        secure_flags: 2,
    };
    let firewall: FirewallRule = firewall_rule_from_other(&original);
    let back: OtherRule = other_rule_from_firewall(&firewall);
    assert_eq!(back, original);
}

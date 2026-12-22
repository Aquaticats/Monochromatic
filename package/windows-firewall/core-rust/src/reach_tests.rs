//! Tests for the allow or block decision.

use super::*;
use crate::model::{
    PROTOCOL_TCP,
    RuleDetail,
};

/// The stock posture:
/// firewall on,
/// inbound blocked,
/// outbound allowed.
fn policy() -> ProfilePolicy {
    return ProfilePolicy {
        profile: Profiles::PRIVATE,
        enabled: true,
        default_inbound: Action::Block,
        default_outbound: Action::Allow,
    };
}

/// An inbound rule for one TCP port.
fn rule(
    action: Action,
    ports: &str,
) -> Rule {
    return Rule {
        id: None,
        name: "r".to_string(),
        description: String::new(),
        grouping: String::new(),
        program: None,
        service: None,
        direction: Direction::In,
        action,
        profiles: Profiles::ALL,
        enabled: true,
        detail: RuleDetail {
            protocol: PROTOCOL_TCP,
            local_ports: ports.to_string(),
            ..RuleDetail::default()
        },
    };
}

/// Someone connecting in to TCP 6739.
fn ssh() -> Traffic {
    return Traffic {
        direction: Direction::In,
        program: None,
        port: Some(6739),
        protocol: PROTOCOL_TCP,
        services: Vec::new(),
    };
}

#[test]
fn a_service_rule_counts_only_when_that_service_holds_the_port() {
    let mut remote = rule(Action::Allow, "6739");
    remote.service = Some("termservice".to_string());
    assert_eq!(
        judge(std::slice::from_ref(&remote), &policy(), &ssh()).action,
        Action::Block
    );
    let hosted = Traffic {
        services: vec!["TermService".to_string()],
        ..ssh()
    };
    assert_eq!(judge(&[remote], &policy(), &hosted).action, Action::Allow);
}

#[test]
fn with_no_rule_the_default_decides() {
    let verdict = judge(&[], &policy(), &ssh());
    assert_eq!(verdict.action, Action::Block);
    assert!(verdict.because.is_empty());
}

#[test]
fn a_matching_allow_rule_opens_the_port_and_a_block_rule_wins_over_it() {
    let allow = rule(Action::Allow, "22,6700-6800");
    assert_eq!(
        judge(std::slice::from_ref(&allow), &policy(), &ssh()).action,
        Action::Allow
    );
    let both = [allow, rule(Action::Block, "6739")];
    assert_eq!(judge(&both, &policy(), &ssh()).action, Action::Block);
}

#[test]
fn a_rule_for_another_port_does_not_match() {
    assert_eq!(
        judge(&[rule(Action::Allow, "22")], &policy(), &ssh()).action,
        Action::Block
    );
}

#[test]
fn an_allow_from_some_addresses_is_reported_as_limited() {
    let mut local = rule(Action::Allow, "6739");
    local.detail.remote_addresses = "LocalSubnet".to_string();
    assert!(judge(&[local], &policy(), &ssh()).limited);
}

#[test]
fn a_block_rule_for_certain_accounts_does_not_close_the_port_for_others() {
    let mut sandbox = rule(Action::Block, "6739");
    sandbox.detail.user_authorized = "D:(A;;CC;;;S-1-5-21-1)".to_string();
    let rules = [rule(Action::Allow, "6739"), sandbox];
    assert_eq!(judge(&rules, &policy(), &ssh()).action, Action::Allow);
}

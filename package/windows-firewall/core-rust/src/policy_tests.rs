//! Tests for `policy.rs`.

use super::*;
use crate::backend_fake::FakeFirewall;
use crate::compose::{
    RuleSpec,
    build,
};
use crate::model::Origin;
use crate::plan::apply;

fn allow_app(
    firewall: &FakeFirewall,
    program: &str,
) {
    firewall
        .add_rule(
            &build(&RuleSpec {
                program: program.into(),
                direction: Direction::Out,
                action: Action::Allow,
                profiles: Profiles::ALL,
                origin: Origin::Manual,
                label: None,
            })
            .expect("test step succeeds"),
        )
        .expect("test step succeeds");
}

#[test]
fn bootstrap_covers_every_service_windows_needs_to_stay_functional() {
    let firewall = FakeFirewall::new();
    let plan = bootstrap_plan(&firewall).expect("test step succeeds");
    assert_eq!(plan.adds(), BOOTSTRAP_SERVICES.len());
    assert_eq!(plan.removes(), 0);
}

#[test]
fn bootstrap_rules_are_scoped_to_a_service_not_to_svchost_as_a_whole() {
    // The whole point. A rule naming only svchost.exe would allow every service
    // sharing that host process, which would gut the exercise.
    let firewall = FakeFirewall::new();
    apply(
        &firewall,
        &bootstrap_plan(&firewall).expect("test step succeeds"),
    )
    .expect("test step succeeds");

    for rule in firewall.snapshot() {
        assert!(
            rule.service.is_some(),
            "bootstrap rule {} has no ServiceName",
            rule.name
        );
        assert_eq!(rule.direction, Direction::Out);
        assert_eq!(rule.action, Action::Allow);
    }
}

#[test]
fn bootstrap_names_dhcp_dns_and_time() {
    let firewall = FakeFirewall::new();
    apply(
        &firewall,
        &bootstrap_plan(&firewall).expect("test step succeeds"),
    )
    .expect("test step succeeds");

    let services: Vec<String> = firewall
        .snapshot()
        .into_iter()
        .filter_map(|r| return r.service)
        .collect();
    for want in ["Dhcp", "Dnscache", "W32Time"] {
        assert!(services.iter().any(|s| return s == want), "missing {want}");
    }
}

#[test]
fn bootstrap_is_idempotent() {
    // It is documented as "run this before flipping the default", which means it
    // will be run more than once by anyone being careful.
    let firewall = FakeFirewall::new();
    apply(
        &firewall,
        &bootstrap_plan(&firewall).expect("test step succeeds"),
    )
    .expect("test step succeeds");
    let second = bootstrap_plan(&firewall).expect("test step succeeds");
    assert!(second.is_empty(), "got:\n{}", second.describe());
}

#[test]
fn bootstrap_fills_in_only_what_is_missing() {
    let firewall = FakeFirewall::new();
    let plan = bootstrap_plan(&firewall).expect("test step succeeds");
    // Apply just the first rule.
    let mut partial = Plan::new();
    if let Some(crate::plan::Step::Add {
        rule,
        why,
    }) = plan.steps.first()
    {
        partial.add((**rule).clone(), why.clone());
    }
    apply(&firewall, &partial).expect("test step succeeds");

    assert_eq!(
        bootstrap_plan(&firewall)
            .expect("test step succeeds")
            .adds(),
        BOOTSTRAP_SERVICES.len() - 1
    );
}

#[test]
fn readiness_refuses_a_machine_that_has_not_been_bootstrapped() {
    let firewall = FakeFirewall::new();
    let why = readiness(&firewall)
        .expect("test step succeeds")
        .expect("should not be ready");
    assert!(why.contains("Dhcp"), "{why}");
    assert!(why.contains("bootstrap"), "should name the remedy: {why}");
}

#[test]
fn readiness_still_refuses_when_no_application_can_talk() {
    // Bootstrapped, but nothing else allowed: flipping the default here would
    // take the network away from every program on the machine.
    let firewall = FakeFirewall::new();
    apply(
        &firewall,
        &bootstrap_plan(&firewall).expect("test step succeeds"),
    )
    .expect("test step succeeds");

    let why = readiness(&firewall)
        .expect("test step succeeds")
        .expect("should not be ready");
    assert!(why.contains("no application"), "{why}");
    assert!(why.contains("watch add"), "should name the remedy: {why}");
}

#[test]
fn readiness_passes_once_bootstrapped_and_something_is_allowlisted() {
    let firewall = FakeFirewall::new();
    apply(
        &firewall,
        &bootstrap_plan(&firewall).expect("test step succeeds"),
    )
    .expect("test step succeeds");
    allow_app(&firewall, r"C:\Program Files\App\a.exe");

    assert_eq!(readiness(&firewall).expect("test step succeeds"), None);
}

#[test]
fn a_bootstrap_rule_does_not_count_as_an_application_allowlist() {
    // Otherwise bootstrapping alone would satisfy readiness, and the check that
    // stops you taking the network away from every application would never fire.
    let firewall = FakeFirewall::new();
    apply(
        &firewall,
        &bootstrap_plan(&firewall).expect("test step succeeds"),
    )
    .expect("test step succeeds");
    assert!(readiness(&firewall).expect("test step succeeds").is_some());
}

#[test]
fn a_backup_captures_every_profile_in_both_directions() {
    let firewall = FakeFirewall::new();
    let backup = PolicyBackup::capture(&firewall).expect("test step succeeds");
    assert_eq!(backup.version, BACKUP_VERSION);
    assert_eq!(backup.profiles.len(), 3);
    for p in &backup.profiles {
        assert_eq!(p.inbound, Action::Block);
        assert_eq!(p.outbound, Action::Allow);
    }
}

#[test]
fn restoring_puts_both_directions_back() {
    let firewall = FakeFirewall::new();
    let backup = PolicyBackup::capture(&firewall).expect("test step succeeds");

    set_default(
        &firewall,
        &[Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC],
        Direction::Out,
        Action::Block,
    )
    .expect("test step succeeds");
    assert!(
        firewall
            .policy()
            .expect("test step succeeds")
            .iter()
            .all(|p| return p.default_outbound == Action::Block)
    );

    restore(&firewall, &backup).expect("test step succeeds");
    for p in firewall.policy().expect("test step succeeds") {
        assert_eq!(p.default_outbound, Action::Allow);
        assert_eq!(p.default_inbound, Action::Block);
    }
}

#[test]
fn set_default_touches_only_the_named_profiles() {
    let firewall = FakeFirewall::new();
    set_default(
        &firewall,
        &[Profiles::PUBLIC],
        Direction::Out,
        Action::Block,
    )
    .expect("test step succeeds");

    for p in firewall.policy().expect("test step succeeds") {
        let expected = if p.profile == Profiles::PUBLIC {
            Action::Block
        } else {
            Action::Allow
        };
        assert_eq!(p.default_outbound, expected, "{}", p.profile.label());
    }
}

#[test]
fn svchost_path_follows_the_system_root() {
    // Hardcoding C:\Windows would produce a rule that silently matches nothing on
    // a machine installed elsewhere.
    let p = svchost_path();
    assert!(
        p.to_lowercase().ends_with(r"\system32\svchost.exe"),
        "got {p}"
    );
}

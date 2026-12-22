//! Tests for `backend_fake.rs`.
//!
//! These are tests *of the fake*,
//! which sounds circular but is not:
//! the fake's whole value is that it reproduces the real API's hostile behaviours,
//! so the reconciler is exercised against reality rather than against a friendlier
//! invention.
//! If the fake ever stops permitting duplicate names,
//! every test that
//! depends on wfwc's identity scheme becomes meaningless without failing.

use super::*;
use crate::model::{
    Direction,
    Profiles,
};

fn new_rule(name: &str) -> NewRule {
    return NewRule {
        name: name.to_string(),
        description: String::new(),
        grouping: crate::GROUP.to_string(),
        program: Some(r"C:\app\a.exe".to_string()),
        service: None,
        direction: Direction::Out,
        action: Action::Block,
        profiles: Profiles::ALL,
        enabled: true,
        detail: Default::default(),
    };
}

#[test]
fn duplicate_display_names_are_permitted() {
    // This mirrors the real API and is the reason wfwc embeds its own id in the
    // rule name. Windows genuinely allows this; a fake that rejected it would
    // hide the entire class of bug that identity.rs exists to prevent.
    let firewall = FakeFirewall::new();
    firewall
        .add_rule(&new_rule("same name"))
        .expect("test step succeeds");
    firewall
        .add_rule(&new_rule("same name"))
        .expect("test step succeeds");
    assert_eq!(firewall.snapshot().len(), 2);
}

#[test]
fn remove_by_name_removes_every_match() {
    // The trait contract is "make no rule with this name exist", not "remove
    // one". The COM implementation satisfies it by looping, because
    // INetFwRules::Remove's behaviour with duplicates is undocumented.
    let firewall = FakeFirewall::new();
    firewall
        .add_rule(&new_rule("dup"))
        .expect("test step succeeds");
    firewall
        .add_rule(&new_rule("dup"))
        .expect("test step succeeds");
    firewall
        .add_rule(&new_rule("keep"))
        .expect("test step succeeds");

    assert_eq!(
        firewall.remove_by_name("dup").expect("test step succeeds"),
        2
    );
    let left = firewall.snapshot();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].name, "keep");
}

#[test]
fn removing_a_missing_name_is_not_an_error() {
    // Matches the documented COM behaviour: "if a rule specified by the name
    // parameter does not exist in the collection, Remove has no effect."
    // The reconciler relies on this to be idempotent.
    let firewall = FakeFirewall::new();
    assert_eq!(
        firewall
            .remove_by_name("never existed")
            .expect("test step succeeds"),
        0
    );
}

#[test]
fn mutations_are_recorded_in_order() {
    // Dry-run support depends on being able to assert that NOTHING was written,
    // so the call log has to be trustworthy.
    let firewall = FakeFirewall::new();
    firewall
        .add_rule(&new_rule("a"))
        .expect("test step succeeds");
    firewall.remove_by_name("a").expect("test step succeeds");

    let calls = firewall.calls.borrow().clone();
    assert_eq!(
        calls,
        vec![Call::Add("a".to_string()), Call::Remove("a".to_string())]
    );
}

#[test]
fn a_fresh_fake_starts_with_windows_real_default_posture() {
    // Inbound blocked, outbound allowed. Starting from the permissive default is
    // deliberate: it is the posture this project exists to help change, so tests
    // that assume default-deny have to say so explicitly.
    let firewall = FakeFirewall::new();
    let policy = firewall.policy().expect("test step succeeds");
    assert_eq!(policy.len(), 3);
    for p in policy {
        assert!(p.enabled);
        assert_eq!(p.default_inbound, Action::Block);
        assert_eq!(p.default_outbound, Action::Allow);
    }
}

#[test]
fn setting_a_default_action_changes_only_the_named_profile_and_direction() {
    let firewall = FakeFirewall::new();
    firewall
        .set_default_action(Profiles::PUBLIC, Direction::Out, Action::Block)
        .expect("test step succeeds");

    for p in firewall.policy().expect("test step succeeds") {
        if p.profile == Profiles::PUBLIC {
            assert_eq!(p.default_outbound, Action::Block);
        } else {
            assert_eq!(p.default_outbound, Action::Allow);
        }
        // Inbound untouched everywhere.
        assert_eq!(p.default_inbound, Action::Block);
    }
}

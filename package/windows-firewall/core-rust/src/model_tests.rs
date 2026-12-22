//! Tests for `model.rs`.
//!
//! Sibling-file layout:
//! `model.rs` ends with a
//! `#[cfg(test)] #[path = "model_tests.rs"] mod tests;`,
//! so this file is
//! compiled only for `cargo test` and is exempt from the per-file line budget.

use super::*;

#[test]
fn direction_round_trips_through_com_values() {
    for d in [Direction::In, Direction::Out] {
        assert_eq!(Direction::from_com(d.as_com()), Some(d));
    }
}

#[test]
fn action_round_trips_through_com_values() {
    for a in [Action::Allow, Action::Block] {
        assert_eq!(Action::from_com(a.as_com()), Some(a));
    }
}

#[test]
fn com_enum_values_match_the_windows_headers() {
    // Pinned against netfw.h rather than left implicit. These four numbers are
    // the entire contract between our model and the firewall; a typo here would
    // silently invert allow and block, which is the worst possible bug in this
    // program and would not be caught by any round-trip test.
    assert_eq!(Direction::In.as_com(), 1, "NET_FW_RULE_DIR_IN");
    assert_eq!(Direction::Out.as_com(), 2, "NET_FW_RULE_DIR_OUT");
    assert_eq!(Action::Block.as_com(), 0, "NET_FW_ACTION_BLOCK");
    assert_eq!(Action::Allow.as_com(), 1, "NET_FW_ACTION_ALLOW");
}

#[test]
fn unknown_com_values_are_rejected_not_guessed() {
    // NET_FW_ACTION_MAX is 2; a rule reporting it is something we do not model,
    // and guessing would be worse than failing loudly.
    assert_eq!(Direction::from_com(0), None);
    assert_eq!(Direction::from_com(3), None);
    assert_eq!(Action::from_com(2), None);
    assert_eq!(Action::from_com(-1), None);
}

#[test]
fn profiles_all_is_the_sentinel_not_the_union() {
    // NET_FW_PROFILE2_ALL is 0x7FFFFFFF, deliberately not DOMAIN|PRIVATE|PUBLIC.
    // If this ever becomes 7, a rule written as "all profiles" would silently
    // mean "the three profiles that exist today".
    assert_eq!(Profiles::ALL.0, 0x7FFF_FFFF);
    assert_ne!(
        Profiles::ALL.0,
        Profiles::DOMAIN.0 | Profiles::PRIVATE.0 | Profiles::PUBLIC.0
    );
}

#[test]
fn profiles_all_contains_every_individual_profile() {
    for p in [Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC] {
        assert!(
            Profiles::ALL.contains(p),
            "ALL should contain {}",
            p.label()
        );
    }
}

#[test]
fn profiles_containment_is_by_bitmask() {
    let dom_priv = Profiles(Profiles::DOMAIN.0 | Profiles::PRIVATE.0);
    assert!(dom_priv.contains(Profiles::DOMAIN));
    assert!(dom_priv.contains(Profiles::PRIVATE));
    assert!(!dom_priv.contains(Profiles::PUBLIC));
}

#[test]
fn profiles_label_reads_as_a_human_would_write_it() {
    assert_eq!(Profiles::ALL.label(), "all");
    assert_eq!(Profiles::PRIVATE.label(), "private");
    assert_eq!(
        Profiles(Profiles::DOMAIN.0 | Profiles::PUBLIC.0).label(),
        "domain,public"
    );
}

#[test]
fn profiles_label_falls_back_to_hex_for_values_we_do_not_model() {
    // A rule could carry a bit we have no name for. Printing the raw value beats
    // printing an empty string that looks like a bug.
    assert_eq!(Profiles(0x40).label(), "0x40");
    assert_eq!(Profiles(0).label(), "0x0");
}

#[test]
fn rule_group_tagging_is_an_exact_match_not_a_prefix() {
    let mut r = Rule {
        id: None,
        name: "x".into(),
        description: String::new(),
        grouping: crate::GROUP.to_string(),
        program: None,
        service: None,
        direction: Direction::Out,
        action: Action::Block,
        profiles: Profiles::ALL,
        enabled: true,
        detail: Default::default(),
    };
    assert!(r.is_wfwc_grouped());

    // The integration-test group must NOT be treated as managed by the normal
    // code paths, or a crashed test run would leave rules that `wfwc` then
    // adopts and reconciles against a watch list that never mentioned them.
    r.grouping = crate::TEST_GROUP.to_string();
    assert!(!r.is_wfwc_grouped());

    r.grouping = "wfwc-something-else".into();
    assert!(!r.is_wfwc_grouped());
}

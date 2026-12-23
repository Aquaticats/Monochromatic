//! Controls for the firewall network phrases and active-off check.

use super::{
    all_networks_off,
    any_active_off,
    firewall_holds_fields,
    profile_phrase,
};

/// What:
///     Every profile combination has one phrase naming all profiles in the set.
/// Why:
///     A warning must not name only the active profile when all three are off.
#[test]
fn profile_phrase_names_every_profile_in_the_set() {
    assert_eq!(profile_phrase(false, false, false), None);
    assert_eq!(
        profile_phrase(true, false, false),
        Some("your work network".to_string())
    );
    assert_eq!(
        profile_phrase(false, true, false),
        Some("your home network".to_string())
    );
    assert_eq!(
        profile_phrase(false, false, true),
        Some("a public network".to_string())
    );
    assert_eq!(
        profile_phrase(true, true, false),
        Some("your work and home networks".to_string())
    );
    assert_eq!(
        profile_phrase(true, false, true),
        Some("your work and public networks".to_string())
    );
    assert_eq!(
        profile_phrase(false, true, true),
        Some("your home and public networks".to_string())
    );
    assert_eq!(profile_phrase(true, true, true), None);
}

/// What:
///     An inactive off profile warns without counting as an active off network.
/// Why:
///     The message can then warn about a later network without claiming decisions have no effect now.
#[test]
fn inactive_off_profile_is_not_an_active_off_network() {
    assert!(!all_networks_off(false, false, false));
    assert!(all_networks_off(true, true, true));
    assert!(!any_active_off(true, false, false, false, true, true));
    assert!(any_active_off(false, true, false, true, true, false));
    assert!(!any_active_off(false, false, false, true, true, true));
}

/// What:
///     The setup firewall fields say whether all profiles are on and which are on or kept off.
/// Why:
///     A profile kept off by policy is named beside the ones that are on.
#[test]
fn firewall_holds_fields_report_on_profiles_and_policy_kept_ones() {
    let (on, on_text, kept, kept_text) =
        firewall_holds_fields(true, true, true, false, false, false);
    assert!(on);
    assert!(on_text.is_empty());
    assert!(!kept);
    assert!(kept_text.is_empty());
    let (on2, on_text2, kept2, kept_text2) =
        firewall_holds_fields(true, true, false, false, false, true);
    assert!(!on2);
    assert_eq!(on_text2, "your work and home networks");
    assert!(kept2);
    assert_eq!(kept_text2, "a public network");
    let (on3, on_text3, kept3, kept_text3) =
        firewall_holds_fields(false, false, false, false, false, false);
    assert!(!on3);
    assert!(on_text3.is_empty());
    assert!(!kept3);
    assert!(kept_text3.is_empty());
}

/// A home network counts first,
/// since an opened port already lets people in there,
/// and a PC on no network has nothing to be warned about.
#[test]
fn this_network_prefers_a_home_network() {
    use wfwc_rule_core::screen::ThisNetwork;
    assert_eq!(super::this_network(false, true, true), ThisNetwork::Home);
    assert_eq!(super::this_network(false, false, true), ThisNetwork::Public);
    assert_eq!(super::this_network(true, false, false), ThisNetwork::Work);
    assert_eq!(super::this_network(false, false, false), ThisNetwork::Home);
}

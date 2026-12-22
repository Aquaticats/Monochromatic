//! Tests for naming rules.

use super::*;
use crate::model::{
    Action,
    Direction,
    Profiles,
    RuleDetail,
};

/// A rule nobody tagged,
/// as an installer would leave it.
fn foreign(
    name: &str,
    program: &str,
) -> Rule {
    return Rule {
        id: None,
        name: name.to_string(),
        description: String::new(),
        grouping: String::new(),
        program: Some(program.to_string()),
        service: None,
        direction: Direction::In,
        action: Action::Allow,
        profiles: Profiles::ALL,
        enabled: true,
        detail: RuleDetail::default(),
    };
}

#[test]
fn a_short_id_tells_same_named_rules_apart() {
    let one = foreign("Game", r"C:\a.exe");
    let two = foreign("Game", r"C:\b.exe");
    assert_ne!(short_id(&one), short_id(&two));
}

#[test]
fn a_rule_is_found_by_id_name_and_program() {
    let rules = vec![foreign("Game", r"C:\a.exe")];
    assert_eq!(find(&rules, &short_id(&rules[0])).len(), 1);
    assert_eq!(find(&rules, "game").len(), 1);
    assert_eq!(find(&rules, r"c:\A.EXE").len(), 1);
    assert!(find(&rules, "Gam").is_empty());
}

#[test]
fn a_wfwc_rule_is_found_by_the_name_the_person_gave_it() {
    let mut named = foreign("wfwc 0123456789ab Web IN-ALLOW", r"C:\a.exe");
    named.grouping = crate::GROUP.to_string();
    assert_eq!(label(&named), "Web");
    assert_eq!(find(std::slice::from_ref(&named), "web").len(), 1);
}

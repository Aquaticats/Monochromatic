//! Tests for `compose.rs`.

use super::*;
use crate::identity::{
    Classification,
    classify,
    parse_id,
};
use crate::model::Rule;

fn spec() -> RuleSpec {
    return RuleSpec {
        program: r"C:\Program Files\Discord\Discord.exe".to_string(),
        direction: Direction::Out,
        action: Action::Block,
        profiles: Profiles::ALL,
        origin: Origin::Manual,
        label: None,
    };
}

/// Round-trip a built rule back through the read path,
/// as if it had been written
/// to the firewall and enumerated again.
fn as_read_back(n: &crate::backend::NewRule) -> Rule {
    return Rule {
        id: None,
        name: n.name.clone(),
        description: n.description.clone(),
        grouping: n.grouping.clone(),
        program: n.program.clone(),
        service: n.service.clone(),
        direction: n.direction,
        action: n.action,
        profiles: n.profiles,
        enabled: n.enabled,
        detail: Default::default(),
    };
}

#[test]
fn a_built_rule_is_recognised_as_ours_when_read_back() {
    // The single most important property in this file: whatever compose writes,
    // identity::classify must recognise. If these two ever disagree, wfwc
    // creates rules it can never find again.
    let rule = build(&spec()).expect("test step succeeds");
    assert!(matches!(
        classify(&as_read_back(&rule)),
        Classification::Managed(_)
    ));
}

#[test]
fn built_rules_carry_the_group_tag() {
    assert_eq!(
        build(&spec()).expect("test step succeeds").grouping,
        crate::GROUP
    );
}

#[test]
fn the_name_is_derived_from_the_program_stem() {
    let rule = build(&spec()).expect("test step succeeds");
    assert!(rule.name.contains("Discord"), "got {}", rule.name);
    assert!(rule.name.contains("OUT-BLOCK"), "got {}", rule.name);
}

#[test]
fn a_label_overrides_the_program_stem_in_the_name() {
    let mut s = spec();
    s.label = Some("chat app".into());
    let rule = build(&s).expect("test step succeeds");
    assert!(rule.name.contains("chat app"), "got {}", rule.name);
    assert!(!rule.name.contains("Discord"), "got {}", rule.name);
    // Still identifiable.
    assert!(parse_id(&rule.name).is_some());
}

#[test]
fn every_built_rule_gets_a_distinct_id() {
    let a = build(&spec()).expect("test step succeeds");
    let b = build(&spec()).expect("test step succeeds");
    assert_ne!(parse_id(&a.name), parse_id(&b.name));
}

#[test]
fn build_with_id_preserves_identity_across_an_update() {
    // `rule update` is implemented as remove-then-add because the COM API has no
    // stable-key in-place update. Carrying the id across is what makes that a
    // modification rather than a delete-and-recreate, so a script holding the old
    // id still finds the rule.
    let before = build(&spec()).expect("test step succeeds");
    let id = parse_id(&before.name)
        .expect("test step succeeds")
        .to_string();

    let mut changed = spec();
    changed.action = Action::Allow;
    let after = build_with_id(&changed, &id).expect("test step succeeds");

    assert_eq!(parse_id(&after.name), Some(id.as_str()));
    assert_ne!(before.name, after.name, "the name reflects the new action");
    assert!(after.name.contains("OUT-ALLOW"));
}

#[test]
fn the_program_path_is_recorded_in_both_the_rule_and_its_metadata() {
    // The duplication is deliberate: it lets the reconciler notice an
    // ApplicationName that was hand-edited in wf.msc, because the description
    // still holds what wfwc originally wrote.
    let rule = build(&spec()).expect("test step succeeds");
    assert_eq!(rule.program.as_deref(), Some(spec().program.as_str()));

    match classify(&as_read_back(&rule)) {
        Classification::Managed(id) => {
            assert_eq!(id.meta.p.as_deref(), Some(spec().program.as_str()));
        }
        other => panic!("expected Managed, got {other:?}"),
    }
}

#[test]
fn watch_origin_survives_the_round_trip() {
    let mut s = spec();
    s.origin = Origin::Watch {
        w: "w-1".into(),
    };
    let rule = build(&s).expect("test step succeeds");

    match classify(&as_read_back(&rule)) {
        Classification::Managed(id) => {
            assert_eq!(
                id.meta.origin,
                Origin::Watch {
                    w: "w-1".into()
                }
            )
        }
        other => panic!("expected Managed, got {other:?}"),
    }
}

#[test]
fn service_rules_scope_to_one_service_not_the_whole_host_process() {
    // This is what keeps `policy bootstrap` from allowing every service that
    // happens to share an svchost.exe with DHCP.
    let rule = build_service_rule(
        r"C:\Windows\System32\svchost.exe",
        "Dhcp",
        Direction::Out,
        Action::Allow,
        "0123456789ab",
    )
    .expect("test step succeeds");

    assert_eq!(rule.service.as_deref(), Some("Dhcp"));
    assert!(rule.name.contains("Dhcp"));
    assert!(matches!(
        classify(&as_read_back(&rule)),
        Classification::Managed(_)
    ));
}

#[test]
fn a_program_whose_name_contains_a_forbidden_character_still_builds() {
    // `|` is rejected outright by the firewall API. compose must not be able to
    // emit a name containing one, whatever the path looks like.
    let mut s = spec();
    s.program = r"C:\weird\a|b.exe".to_string();
    let rule = build(&s).expect("test step succeeds");
    assert!(!rule.name.contains('|'), "got {}", rule.name);
    assert!(parse_id(&rule.name).is_some());
}

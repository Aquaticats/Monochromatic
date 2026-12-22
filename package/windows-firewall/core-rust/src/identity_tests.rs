//! Tests for `identity.rs`.
//!
//! This is the most safety-critical pure logic in the crate.
//! If `classify` returns `Managed` for a rule wfwc did not create,
//! wfwc will delete a stranger's
//! firewall rule.
//! Most of these tests are about that direction of failure.

use super::*;
use crate::model::{
    Profiles,
    Rule,
};

fn rule_with(
    name: &str,
    description: &str,
    group: &str,
) -> Rule {
    return Rule {
        id: None,
        name: name.to_string(),
        description: description.to_string(),
        grouping: group.to_string(),
        program: Some(r"C:\app\a.exe".to_string()),
        service: None,
        direction: Direction::Out,
        action: Action::Block,
        profiles: Profiles::ALL,
        enabled: true,
        detail: Default::default(),
    };
}

fn managed_rule() -> Rule {
    let meta = Meta::new(Origin::Manual, Some(r"C:\app\a.exe".to_string()));
    return rule_with(
        &make_name("a3f19c04e7b2", "a", Direction::Out, Action::Block),
        &meta.encode().expect("test step succeeds"),
        crate::GROUP,
    );
}

#[test]
fn generated_ids_are_hex_of_the_expected_length() {
    let id = new_id().expect("test step succeeds");
    assert_eq!(id.len(), ID_HEX_LEN);
    assert!(id.bytes().all(|b| return b.is_ascii_hexdigit()));
    assert_eq!(id, id.to_lowercase(), "parse_id rejects uppercase");
}

#[test]
fn generated_ids_do_not_repeat() {
    // Not a statistical test — just a smoke check that we are not returning a
    // constant, which a broken randomness source could plausibly do.
    let ids: std::collections::HashSet<_> = (0..64)
        .map(|_| return new_id().expect("test step succeeds"))
        .collect();
    assert_eq!(ids.len(), 64);
}

#[test]
fn name_round_trips_through_parse_id() {
    let name = make_name("0123456789ab", "Discord", Direction::Out, Action::Block);
    assert_eq!(name, "wfwc 0123456789ab Discord OUT-BLOCK");
    assert_eq!(parse_id(&name), Some("0123456789ab"));
}

#[test]
fn parse_id_rejects_anything_that_is_not_exactly_our_format() {
    // Each of these is a realistic way a name could look similar but not be ours.
    let bad = [
        "",
        "wfwc",
        "wfwc  Discord OUT-BLOCK",              // empty id
        "wfwc 0123456789 Discord OUT-BLOCK",    // 10 chars, too short
        "wfwc 0123456789abc Discord OUT-BLOCK", // 13 chars, too long
        "wfwc 0123456789AB Discord OUT-BLOCK",  // uppercase
        "wfwc 0123456789zz Discord OUT-BLOCK",  // not hex
        "wfwc-old 0123456789ab Discord",        // tag is not exactly `wfwc`
        "Wfwc 0123456789ab Discord",            // tag case matters
        "my wfwc 0123456789ab rule",            // tag not first
    ];
    for name in bad {
        assert_eq!(parse_id(name), None, "should have rejected {name:?}");
    }
}

#[test]
fn stems_are_sanitised_of_characters_the_api_forbids() {
    // `|` is explicitly forbidden in a rule name by the INetFwRule docs.
    let name = make_name("0123456789ab", "we|rd", Direction::In, Action::Allow);
    assert!(!name.contains('|'));
    assert_eq!(name, "wfwc 0123456789ab werd IN-ALLOW");
}

#[test]
fn control_characters_never_reach_a_rule_name() {
    let name = make_name("0123456789ab", "a\nb\tc", Direction::In, Action::Allow);
    assert!(!name.contains('\n') && !name.contains('\t'));
}

#[test]
fn a_stem_of_only_forbidden_characters_still_yields_a_usable_name() {
    // A rule with an empty name is rejected by the API, so this must not produce
    // one. `program` is the fallback.
    let name = make_name("0123456789ab", "|||", Direction::Out, Action::Block);
    assert_eq!(name, "wfwc 0123456789ab program OUT-BLOCK");
    assert_eq!(parse_id(&name), Some("0123456789ab"));
}

#[test]
fn absurdly_long_stems_are_truncated_but_stay_parseable() {
    let long = "x".repeat(500);
    let name = make_name("0123456789ab", &long, Direction::Out, Action::Block);
    assert!(name.len() < 100);
    assert_eq!(parse_id(&name), Some("0123456789ab"));
}

#[test]
fn meta_round_trips_through_json() {
    let meta = Meta::new(
        Origin::Watch {
            w: "watch-7".to_string(),
        },
        Some(r"C:\Program Files\App\a.exe".to_string()),
    );
    let encoded = meta.encode().expect("test step succeeds");
    assert_eq!(Meta::decode(&encoded), Some(meta));
}

#[test]
fn meta_json_is_a_single_line() {
    // It is displayed in wf.msc's properties dialog; a pretty-printed blob there
    // would be unreadable.
    let meta = Meta::new(Origin::Manual, Some("C:\\a.exe".into()));
    assert!(!meta.encode().expect("test step succeeds").contains('\n'));
}

#[test]
fn origin_is_flattened_not_nested() {
    // The shape is part of what a future migration would have to read, so pin it.
    let meta = Meta::new(
        Origin::Watch {
            w: "w1".into(),
        },
        None,
    );
    let json = meta.encode().expect("test step succeeds");
    assert!(json.contains(r#""k":"watch""#), "got {json}");
    assert!(json.contains(r#""w":"w1""#), "got {json}");
    assert!(!json.contains("origin"), "got {json}");
}

#[test]
fn meta_decode_rejects_non_wfwc_descriptions_without_erroring() {
    // Most of the ~500 descriptions on a real machine are prose. None of these
    // should be an error — just "not ours".
    for d in [
        "",
        "   ",
        "Inbound rule for Remote Desktop",
        "not json at all",
        "{ malformed",
        r#"{"v":999,"k":"manual","t":0}"#, // future schema version
        r#"{"k":"manual","t":0}"#,         // missing version
    ] {
        assert_eq!(Meta::decode(d), None, "should have rejected {d:?}");
    }
}

#[test]
fn classify_leaves_foreign_rules_alone() {
    // The single most important assertion in this file: a rule in another group
    // must never come back as Managed, whatever its name or description look like.
    let hostile = rule_with(
        "wfwc 0123456789ab Discord OUT-BLOCK",
        &Meta::new(Origin::Manual, None)
            .encode()
            .expect("test step succeeds"),
        "@FirewallAPI.dll,-28752",
    );
    assert_eq!(classify(&hostile), Classification::Foreign);

    // Including a group that merely starts the same way.
    let lookalike = rule_with(
        "wfwc 0123456789ab Discord OUT-BLOCK",
        &Meta::new(Origin::Manual, None)
            .encode()
            .expect("test step succeeds"),
        "wfwc-itest",
    );
    assert_eq!(classify(&lookalike), Classification::Foreign);
}

#[test]
fn classify_recognises_our_own_rules() {
    match classify(&managed_rule()) {
        Classification::Managed(id) => {
            assert_eq!(id.id, "a3f19c04e7b2");
            assert_eq!(id.meta.origin, Origin::Manual);
        }
        other => panic!("expected Managed, got {other:?}"),
    }
}

#[test]
fn a_renamed_rule_becomes_an_orphan_not_a_deletion_target() {
    // The user edited the display name in wf.msc. We can no longer identify it,
    // so it must not be treated as managed — but it is still tagged as ours, so
    // it is not Foreign either.
    let mut r = managed_rule();
    r.name = "my renamed rule".to_string();
    assert!(matches!(classify(&r), Classification::Orphan(_)));
}

#[test]
fn a_rule_with_a_mangled_description_becomes_an_orphan() {
    let mut r = managed_rule();
    r.description = "someone typed a note here".to_string();
    assert!(matches!(classify(&r), Classification::Orphan(_)));
}

#[test]
fn watch_derived_rules_carry_their_owning_watch() {
    // This back-pointer is what lets the reconciler remove a watch's rules when
    // the watch is deleted, without a separate index that could go stale.
    let meta = Meta::new(
        Origin::Watch {
            w: "w-42".into(),
        },
        Some("C:\\a.exe".into()),
    );
    let r = rule_with(
        &make_name("0123456789ab", "a", Direction::Out, Action::Block),
        &meta.encode().expect("test step succeeds"),
        crate::GROUP,
    );
    match classify(&r) {
        Classification::Managed(id) => {
            assert_eq!(
                id.meta.origin,
                Origin::Watch {
                    w: "w-42".into()
                }
            );
        }
        other => panic!("expected Managed, got {other:?}"),
    }
}

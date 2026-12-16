//! Controls for the destroy settle's identity guard:
//!  an object whose GUID or creation transaction group differs from the record's is refused,
//!  and nothing is destroyed.

use super::super::add_zfs_pool_answers::{
    ObjectIdentity,
    guid_of,
};
use super::{
    refuse_another_object,
    refuse_another_origin,
};

/// One identity under `name` with `guid` and `txg`.
fn identity(
    name: &str,
    guid: u64,
    txg: u64,
) -> ObjectIdentity {
    return ObjectIdentity {
        guid: guid_of(guid, name).expect("the fixture guid is canonical"),
        createtxg: txg,
    };
}

#[test]
fn the_recorded_identity_is_destroyable() {
    let live: ObjectIdentity = identity("tank/clones/topic", 7, 9);
    assert_eq!(
        refuse_another_object("tank/clones/topic", live.clone(), live.guid, live.createtxg),
        Ok(()),
        "the object the record names is the one the destroy may send"
    );
}

#[test]
fn another_guid_at_the_recorded_name_refuses_naming_both() {
    let live: ObjectIdentity = identity("tank/clones/topic", 7, 9);
    let recorded: ObjectIdentity = identity("tank/clones/topic", 8, 9);
    let refusal: String =
        refuse_another_object("tank/clones/topic", live, recorded.guid, recorded.createtxg)
            .expect_err("a reused name answers another GUID and is refused");
    assert!(refusal.contains("tank/clones/topic"), "{refusal}");
    assert!(refusal.contains("GUID 7"), "{refusal}");
    assert!(refusal.contains("GUID 8"), "{refusal}");
    assert!(refusal.contains("so nothing destroys it"), "{refusal}");
}

#[test]
fn another_transaction_group_refuses_naming_both() {
    let live: ObjectIdentity = identity("tank/clones/topic", 7, 10);
    let recorded: ObjectIdentity = identity("tank/clones/topic", 7, 9);
    let refusal: String =
        refuse_another_object("tank/clones/topic", live, recorded.guid, recorded.createtxg)
            .expect_err("the same GUID at another transaction group is another object");
    assert!(refusal.contains("transaction group 10"), "{refusal}");
    assert!(refusal.contains("at 9"), "{refusal}");
    assert!(refusal.contains("so nothing destroys it"), "{refusal}");
}

#[test]
fn the_recorded_origin_is_destroyable() {
    let origin: &str = "tank/checkout@git-worktree-clone-origin-0123456789abcdef0123456789abcdef";
    assert_eq!(
        refuse_another_origin("tank/clones/topic", Some(origin), origin),
        Ok(()),
        "a clone of the recorded snapshot is the one this add made"
    );
}

#[test]
fn another_origin_refuses_naming_both() {
    let recorded: &str = "tank/checkout@git-worktree-clone-origin-0123456789abcdef0123456789abcdef";
    let other: &str = "tank/checkout@git-worktree-clone-origin-fedcba9876543210fedcba9876543210";
    let refusal: String = refuse_another_origin("tank/clones/topic", Some(other), recorded)
        .expect_err("a clone of another snapshot is not this add's clone");
    assert!(refusal.contains(other), "{refusal}");
    assert!(refusal.contains(recorded), "{refusal}");
    assert!(refusal.contains("so nothing destroys it"), "{refusal}");
    let no_origin: String = refuse_another_origin("tank/clones/topic", None, recorded)
        .expect_err("a clone with no origin is not this add's clone");
    assert!(no_origin.contains("made from `nothing`"), "{no_origin}");
}

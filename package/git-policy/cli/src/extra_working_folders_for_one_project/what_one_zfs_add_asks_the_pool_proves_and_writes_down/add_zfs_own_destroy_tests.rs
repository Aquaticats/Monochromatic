//! Controls for the destroy settle's identity guard:
//!  an object whose GUID or creation transaction group differs from the record's is refused,
//!  and nothing is destroyed.

use super::super::add_zfs_pool_answers::{
    ObjectIdentity,
    guid_of,
};
use super::refuse_another_object;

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

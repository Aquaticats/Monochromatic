//! The manifest text a work item carries:
//! what round-trips and what is refused.

use super::*;

/// An identity with every field set.
fn identity(inode: u64) -> ObjectId {
    return ObjectId {
        device: 7,
        inode,
        birth: Some((1_700_000_000, 5)),
    };
}

/// A manifest survives the text a work item carries,
/// entries in order,
/// and an identity without a birth time does too.
#[test]
fn a_manifest_round_trips_through_its_text() {
    let name: String = "ab".repeat(20);
    let manifest: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity(1),
        entries: vec![
            identity(2),
            ObjectId {
                device: 7,
                inode: 3,
                birth: None,
            },
        ],
        kept: false,
        copied_git: None,
        inherited: 0,
        written_indices: Box::default(),
    };
    assert_eq!(
        TrashManifest::decode(name.as_str(), manifest.encode().as_str()),
        Ok(manifest)
    );
}

/// A manifest with no entries is just the identity of the trash.
#[test]
fn a_manifest_without_entries_round_trips() {
    let name: String = "cd".repeat(20);
    let manifest: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity(9),
        entries: Vec::new(),
        kept: false,
        copied_git: None,
        inherited: 0,
        written_indices: Box::default(),
    };
    assert_eq!(
        TrashManifest::decode(name.as_str(), manifest.encode().as_str()),
        Ok(manifest)
    );
}

/// A name that is not forty lowercase hexadecimal digits,
/// and text that is not identities,
/// are refused with a reason.
#[test]
fn a_name_or_an_identity_that_is_not_one_is_refused() {
    let name: String = "ef".repeat(20);
    let text: String = identity(1).encode();
    for bad in [
        "../../etc",
        "",
        "EF".repeat(20).as_str(),
        "ef".repeat(19).as_str(),
    ] {
        assert!(
            TrashManifest::decode(bad, text.as_str()).is_err(),
            "{bad:?}"
        );
    }
    for bad in ["", "other", "1:2:3", "1:2:-:-;nonsense"] {
        assert!(
            TrashManifest::decode(name.as_str(), bad).is_err(),
            "{bad:?}"
        );
    }
}

/// A manifest whose add set paths aside during the fill records the written entries by their indices.
#[test]
fn written_entries_are_recorded_by_their_indices() {
    let name: String = "56".repeat(20);
    let text: String = format!(
        "k{};{};{};{};{};w0,3",
        identity(31).encode(),
        identity(32).encode(),
        identity(33).encode(),
        identity(34).encode(),
        identity(35).encode()
    );
    let manifest: TrashManifest = TrashManifest::decode(name.as_str(), text.as_str())
        .expect("the manifest carries the indices of its written entries");
    assert!(
        manifest.encode().as_str().contains(";w0,3"),
        "the indices travel back out in order: {}",
        manifest.encode()
    );
    for bad in [
        format!(
            "k{};{};{};{};{};w0,",
            identity(31).encode(),
            identity(32).encode(),
            identity(33).encode(),
            identity(34).encode(),
            identity(35).encode()
        ),
        format!(
            "k{};{};{};{};{};w0,5",
            identity(31).encode(),
            identity(32).encode(),
            identity(33).encode(),
            identity(34).encode(),
            identity(35).encode()
        ),
        format!(
            "k{};{};{};{};{};w",
            identity(31).encode(),
            identity(32).encode(),
            identity(33).encode(),
            identity(34).encode(),
            identity(35).encode()
        ),
        format!(
            "k{};{};{};{};{};w0;w1",
            identity(31).encode(),
            identity(32).encode(),
            identity(33).encode(),
            identity(34).encode(),
            identity(35).encode()
        ),
    ] {
        assert!(
            TrashManifest::decode(name.as_str(), bad.as_str()).is_err(),
            "a damaged written list is refused: {bad}"
        );
    }
}

/// Each move gets its own name,
/// and the name carries the index,
/// so the disposal finds exactly the entry the move made.
#[test]
fn entry_names_are_distinct_per_move() {
    let names: std::collections::HashSet<String> = (0..50).map(entry_name).collect();
    assert_eq!(names.len(), 50, "no two moves share a name");
    assert!(entry_name(12).ends_with("12"));
}

/// A kept trash records its copied Git administration apart from the entries that stay,
/// and an old manifest without either marker decodes as one the service empties.
#[test]
fn a_kept_manifest_round_trips_and_an_old_one_decodes_unkept() {
    let name: String = "12".repeat(20);
    let manifest: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity(11),
        entries: vec![identity(12), identity(13)],
        kept: true,
        copied_git: Some(identity(14)),
        inherited: 1,
        written_indices: Box::default(),
    };
    assert_eq!(
        TrashManifest::decode(name.as_str(), manifest.encode().as_str()),
        Ok(manifest)
    );
    let old: String = format!("{};{}", identity(11).encode(), identity(12).encode());
    assert_eq!(
        TrashManifest::decode(name.as_str(), old.as_str()),
        Ok(TrashManifest {
            name: name.clone(),
            trash: identity(11),
            entries: vec![identity(12)],
            kept: false,
            copied_git: None,
            inherited: 0,
            written_indices: Box::default(),
        })
    );
    let doubled: String = format!(
        "k{};g{};g{}",
        identity(11).encode(),
        identity(12).encode(),
        identity(13).encode()
    );
    assert!(
        TrashManifest::decode(name.as_str(), doubled.as_str()).is_err(),
        "two copied administrations are a damaged manifest"
    );
    for bad in [
        format!("k{};i0;i0", identity(11).encode()),
        format!("k{};i1;i2", identity(11).encode()),
        format!("k{};ix", identity(11).encode()),
        format!("k{};i2;{}", identity(11).encode(), identity(12).encode()),
    ] {
        assert!(
            TrashManifest::decode(name.as_str(), bad.as_str()).is_err(),
            "{bad}"
        );
    }
}

/// The entries the emptying may remove are every set-aside entry and the copied Git administration of a trash
/// the service empties,
/// and only inherited old trash entries of a kept trash.
#[test]
fn the_removal_targets_follow_whether_the_trash_is_kept() {
    let name: String = "34".repeat(20);
    let kept: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity(21),
        entries: vec![identity(22), identity(23)],
        kept: true,
        copied_git: Some(identity(24)),
        inherited: 0,
        written_indices: Box::default(),
    };
    assert!(
        kept.removal_targets().is_empty(),
        "a kept trash keeps its set-aside entries and its copied Git administration"
    );
    let emptied: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity(21),
        entries: vec![identity(22), identity(23)],
        kept: false,
        copied_git: Some(identity(24)),
        inherited: 0,
        written_indices: Box::default(),
    };
    assert_eq!(
        emptied.removal_targets(),
        vec![
            (entry_name(0), identity(22)),
            (entry_name(1), identity(23)),
            (entry_name(2), identity(24)),
        ]
    );
    let inherited: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: identity(21),
        entries: vec![identity(22), identity(23)],
        kept: true,
        copied_git: Some(identity(24)),
        inherited: 1,
        written_indices: Box::default(),
    };
    assert_eq!(
        inherited.removal_targets(),
        vec![(entry_name(0), identity(22))],
        "an inherited old trash is emptied while the add's own entry and copied administration stay"
    );
}

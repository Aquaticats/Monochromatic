//! What:
//! Exercise the commit server's decision with kernel-shaped replies and refused compatibility checks.
//! Why:
//! A dataset with the requested name might be a replacement,
//! a snapshot or a clone with another request.
//! Only the same clone with the same local operation and nonce may supply a write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const write = compareIntent(claim, stats, () => "written");
//! assert.equal(write(), "written");
//! ```

use super::{BeforeRequests,CompatibilityStep,DatasetIdentity,EntryName,NextAction,RequestEntry,RequestNonce,RequestOutcome,Verdict,common_directory,compare_intent,expected_claim,prepare};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    clone_mount_intent::{MountOperation,intent_text},
    clone_mount_property_names::DESIRED_STATE_PROPERTY,
    dataset_guid::DatasetGuid,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::DMU_OBJECT_SET_FILESYSTEM;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_zfs_request_to_openzfs_kernel_device::{CompatibilityRefusal,DmuObjsetStats,NvList};
use std::path::Path;

fn claimed() -> RequestEntry {
    return RequestEntry {
        guid: DatasetGuid::parse("1234567890123456789").expect("a nonzero GUID"),
        nonce: RequestNonce::fresh().expect("a fresh request nonce"),
        operation: MountOperation::Mount,
        written_at: String::from("2026-11-27T21:14:14.000Z"),
        outcome: RequestOutcome::Claimed,
        dataset: String::from("tank/worktrees/one"),
    };
}

fn local(claim: &RequestEntry) -> NvList {
    let mut inner = NvList::new();
    inner.add_str("source", claim.dataset.as_str());
    inner.add_str("value", intent_text(claim.operation, &claim.nonce));
    let mut properties = NvList::new();
    properties.add_nvlist(DESIRED_STATE_PROPERTY, inner);
    return properties;
}

fn reply(claim: &RequestEntry) -> DatasetIdentity {
    let origin = b"tank/repo@ready";
    let mut stats = DmuObjsetStats {
        dds_num_clones: 0,
        dds_creation_txg: 1,
        dds_guid: claim.guid.value(),
        dds_type: DMU_OBJECT_SET_FILESYSTEM,
        dds_is_snapshot: 0,
        dds_inconsistent: 0,
        dds_redacted: 0,
        dds_origin: std::array::from_fn(|_| return 0),
        dds_flags: 0,
    };
    stats.dds_origin[..origin.len()].copy_from_slice(origin);
    return DatasetIdentity {
        stats,
        properties: local(claim),
    };
}

#[test]
fn only_the_claimed_file_and_its_own_guid_survive_decoding() {
    let mut claim = claimed();
    let name = EntryName {
        guid: claim.guid,
        attempt: 1,
    };
    let attempt = name.file_name();
    let text = claim.text();
    assert_eq!(expected_claim(&attempt, &text), Some((name, claim.clone())));
    for bad in ["../1.1", "bad", "0.1", "456.1"] {
        assert!(expected_claim(bad, &text).is_none());
    }
    assert!(expected_claim(&attempt, "bad").is_none());
    assert!(expected_claim(&attempt, &format!("{text}{text}")).is_none());
    claim.outcome = RequestOutcome::Waiting;
    assert!(expected_claim(&attempt, &claim.text()).is_none());
}

#[test]
fn a_replaced_or_non_filesystem_clone_cannot_supply_the_write() {
    let claim = claimed();
    let found = reply(&claim);
    assert!(matches!(
        compare_intent(&claim, &found, ()),
        NextAction::Write(())
    ));
    let mut altered = found.stats;
    altered.dds_origin.fill(0);
    for stats in [
        DmuObjsetStats {
            dds_guid: found.stats.dds_guid + 1,
            ..found.stats
        },
        DmuObjsetStats {
            dds_type: 0,
            ..found.stats
        },
        DmuObjsetStats {
            dds_is_snapshot: 1,
            ..found.stats
        },
        DmuObjsetStats {
            dds_inconsistent: 1,
            ..found.stats
        },
        DmuObjsetStats {
            dds_redacted: 1,
            ..found.stats
        },
        altered,
    ] {
        let changed = DatasetIdentity {
            stats,
            properties: local(&claim),
        };
        assert!(matches!(
            compare_intent(&claim, &changed, ()),
            NextAction::RefusedDevice
        ));
    }
}

#[test]
fn superseded_intent_is_distinct_from_a_malformed_or_inherited_read() {
    let claim = claimed();
    let mut found = reply(&claim);
    found.properties = NvList::new();
    assert!(matches!(
        compare_intent(&claim, &found, ()),
        NextAction::NoMatchingIntent
    ));
    found.properties = local(&claimed());
    assert!(matches!(
        compare_intent(&claim, &found, ()),
        NextAction::NoMatchingIntent
    ));
    let mut changed = claim.clone();
    changed.operation = MountOperation::Unmount;
    found.properties = local(&changed);
    assert!(matches!(
        compare_intent(&claim, &found, ()),
        NextAction::RefusedDevice
    ));
    changed.dataset = String::from("tank/worktrees");
    found.properties = local(&changed);
    assert!(matches!(
        compare_intent(&claim, &found, ()),
        NextAction::RefusedDevice
    ));
    found.properties = NvList::new();
    found
        .properties
        .add_str(DESIRED_STATE_PROPERTY, "invalid property response");
    assert!(matches!(
        compare_intent(&claim, &found, ()),
        NextAction::RefusedDevice
    ));
}

struct Deny(CompatibilityStep);
impl BeforeRequests for Deny {
    fn verdict(&self) -> Verdict {
        return Verdict::Refused(CompatibilityRefusal {
            step: self.0,
            file: None,
            detail: String::from("fixture"),
        });
    }
}

#[test]
fn a_missing_device_at_the_gate_is_distinct_from_an_unknown_kernel_layout() {
    let claim = claimed();
    assert!(matches!(
        prepare(&Deny(CompatibilityStep::Device), &claim),
        NextAction::RefusedDevice
    ));
    assert!(matches!(
        prepare(&Deny(CompatibilityStep::Header), &claim),
        NextAction::RefusedGate
    ));
}

#[test]
fn the_git_directory_selects_the_common_directory_and_a_malformed_pointer_stops_the_request() {
    let root = fixture("the-server-reads-the-linked-worktree-pointer");
    let git = root.join("worktrees/one");
    std::fs::create_dir_all(&git).expect("a linked worktree's own directory");
    assert_eq!(common_directory(&root), Some(root.clone()));
    assert_eq!(common_directory(Path::new("relative")), None);
    let pointer = git.join("commondir");
    std::fs::write(&pointer, "../..\n").expect("a linked worktree points two levels up");
    assert_eq!(common_directory(&git), Some(root));
    std::fs::write(&pointer, "\n").expect("the pointer was damaged");
    assert_eq!(common_directory(&git), None);
}

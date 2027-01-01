//! What:
//!  Controls of the next step for a settling clone:
//!  the add for a standing worktree,
//!  the destroy for a gone one.
//! Why:
//!  An add named for a gone worktree would make one nobody asked for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theNextStepForASettlingClone('one', goneRecord)).not.toContain('add again');
//! ```

use super::super::binding_record::BindingRecord;
use super::super::binding_words::{
    Phase,
    SettleReason,
};
use super::super::fixture_zfs_binding_record::record_naming;
use super::{
    TheNameAnswers,
    the_next_step_for_a_settling_clone,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use std::path::PathBuf;

/// A settling record whose slot folder is the given one and whose registration is absent.
fn a_record(
    slot_path: PathBuf,
    reason: SettleReason,
) -> BindingRecord {
    let registration: PathBuf = slot_path.join("no-such-registration");
    let mut record: BindingRecord = record_naming(
        Phase::Settling,
        slot_path.as_path(),
        registration.as_path(),
        None,
    );
    record.settle_reason = Some(reason);
    return record;
}

/// What the recorded name answers while it still is the record's own clone.
fn the_recorded(record: &BindingRecord) -> TheNameAnswers {
    return TheNameAnswers::ADataset {
        guid: record
            .clone_guid
            .expect("the fixture records the clone GUID"),
        createtxg: record
            .clone_createtxg
            .expect("the fixture records the clone group"),
    };
}

/// The command line that destroys an object only while its name still answers one GUID.
fn guarded(
    name: &str,
    guid: Option<DatasetGuid>,
    flag: &str,
) -> String {
    let digits: String = guid.expect("the fixture records the GUID").file_name();
    return format!(
        "`test \"$(zfs get -H -p -o value guid -- {name})\" = {digits} && zfs destroy {flag}-- {name}`"
    );
}

#[test]
fn a_gone_proof_refusal_is_ended_by_destroying_the_clone_and_committing() {
    let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Proof);
    let step: String = the_next_step_for_a_settling_clone("one", &record, &the_recorded(&record));
    let destroy: String = guarded(record.clone_dataset.as_str(), record.clone_guid, "-r ");
    assert!(step.contains(destroy.as_str()), "{step}");
    assert!(step.contains("then commit in this repository"), "{step}");
    assert!(!step.contains("add again"), "{step}");
    assert!(!step.contains("settle-worktree-clone-record"), "{step}");
}

#[test]
fn a_gone_clone_the_service_does_not_settle_is_told_to_destroy_both() {
    let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Enospc);
    let step: String = the_next_step_for_a_settling_clone("one", &record, &the_recorded(&record));
    let origin: String = guarded(
        record.origin_snapshot.as_str(),
        record.origin_snapshot_guid,
        "",
    );
    assert!(step.contains(origin.as_str()), "{step}");
    assert!(!step.contains("commit in this repository"), "{step}");
}

#[test]
fn a_standing_worktree_is_finished_by_the_add() {
    let record: BindingRecord = a_record(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        SettleReason::Proof,
    );
    let step: String = the_next_step_for_a_settling_clone("one", &record, &the_recorded(&record));
    assert_eq!(step, "run the add again at `one`");
}

/// Another dataset GUID than the fixture's.
const ANOTHER_GUID: &str = "1111111111111111111";

#[test]
fn a_name_that_is_not_shown_to_be_the_recorded_clone_names_no_destroy() {
    for reason in [SettleReason::Proof, SettleReason::Enospc] {
        let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), reason);
        let createtxg: u64 = record
            .clone_createtxg
            .expect("the fixture records the clone group");
        let another: DatasetGuid = DatasetGuid::parse(ANOTHER_GUID).expect("a GUID");
        let cases: [TheNameAnswers; 4] = [
            TheNameAnswers::ADataset {
                guid: another,
                createtxg,
            },
            TheNameAnswers::ADataset {
                guid: record
                    .clone_guid
                    .expect("the fixture records the clone GUID"),
                createtxg: createtxg + 1,
            },
            TheNameAnswers::NoDataset,
            TheNameAnswers::Unread(String::from("the device did not open")),
        ];
        for live in cases {
            let step: String = the_next_step_for_a_settling_clone("one", &record, &live);
            assert!(!step.contains("zfs destroy"), "{live:?}: {step}");
            assert!(
                step.contains(record.clone_dataset.as_str()),
                "{live:?}: {step}"
            );
        }
    }
}

#[test]
fn another_dataset_at_the_name_is_said_with_both_guids() {
    let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Proof);
    let live: TheNameAnswers = TheNameAnswers::ADataset {
        guid: DatasetGuid::parse(ANOTHER_GUID).expect("a GUID"),
        createtxg: record
            .clone_createtxg
            .expect("the fixture records the clone group"),
    };
    let step: String = the_next_step_for_a_settling_clone("one", &record, &live);
    let recorded: String = record
        .clone_guid
        .expect("the fixture records a GUID")
        .file_name();
    assert!(step.contains(ANOTHER_GUID), "{step}");
    assert!(step.contains(recorded.as_str()), "{step}");
    assert!(
        step.contains("zfs get -H -p -o property,value guid,createtxg,origin"),
        "{step}"
    );
}

#[test]
fn a_record_without_the_clones_identity_names_no_destroy() {
    let mut record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Proof);
    let live: TheNameAnswers = the_recorded(&record);
    record.clone_guid = None;
    let step: String = the_next_step_for_a_settling_clone("one", &record, &live);
    assert!(!step.contains("zfs destroy"), "{step}");
}

#[test]
fn an_origin_snapshot_without_a_recorded_guid_is_not_named_for_destroy() {
    let mut record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Enospc);
    record.origin_snapshot_guid = None;
    let step: String = the_next_step_for_a_settling_clone("one", &record, &the_recorded(&record));
    let origin: String = format!("zfs destroy -- {}", record.origin_snapshot);
    assert!(!step.contains(origin.as_str()), "{step}");
    assert!(step.contains("zfs destroy -r -- "), "{step}");
}

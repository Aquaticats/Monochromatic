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
use super::the_next_step_for_a_settling_clone;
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

#[test]
fn a_gone_proof_refusal_is_ended_by_destroying_the_clone_and_committing() {
    let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Proof);
    let step: String = the_next_step_for_a_settling_clone("one", &record);
    let destroy: String = format!("`zfs destroy -r -- {}`", record.clone_dataset);
    assert!(step.contains(destroy.as_str()), "{step}");
    assert!(step.contains("then commit in this repository"), "{step}");
    assert!(!step.contains("add again"), "{step}");
    assert!(!step.contains("settle-worktree-clone-record"), "{step}");
}

#[test]
fn a_gone_clone_the_service_does_not_settle_is_told_to_destroy_both() {
    let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"), SettleReason::Enospc);
    let step: String = the_next_step_for_a_settling_clone("one", &record);
    let origin: String = format!("`zfs destroy -- {}`", record.origin_snapshot);
    assert!(step.contains(origin.as_str()), "{step}");
    assert!(!step.contains("commit in this repository"), "{step}");
}

#[test]
fn a_standing_worktree_is_finished_by_the_add() {
    let record: BindingRecord = a_record(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        SettleReason::Proof,
    );
    let step: String = the_next_step_for_a_settling_clone("one", &record);
    assert_eq!(step, "run the add again at `one`");
}

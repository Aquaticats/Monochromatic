//! What:
//!  Controls of the next step:
//!  the add for a standing worktree,
//!  the destroy and the settling command for a gone one.
//! Why:
//!  An add named for a gone worktree would make one nobody asked for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theNextStepForASettlingClone('one', goneRecord)).not.toContain('add again');
//! ```

use super::the_next_step_for_a_settling_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use std::path::PathBuf;

/// A settling record whose slot folder is the given one and whose registration is absent.
fn a_record(slot_path: PathBuf) -> BindingRecord {
    let registration: PathBuf = slot_path.join("no-such-registration");
    return record_naming(
        Phase::Settling,
        slot_path.as_path(),
        registration.as_path(),
        None,
    );
}

#[test]
fn a_gone_worktree_is_settled_by_destroying_the_clone_and_then_the_settling_command() {
    let record: BindingRecord = a_record(PathBuf::from("/no/such/slot"));
    let step: String = the_next_step_for_a_settling_clone("one", &record);
    let destroy: String = format!("`zfs destroy -r -- {}`", record.clone_dataset);
    assert!(step.contains(destroy.as_str()), "{step}");
    assert!(
        step.contains(
            "settle-worktree-clone-record one --confirm-removal-of one --confirm-clone-guid "
        ),
        "{step}"
    );
    assert!(!step.contains("add again"), "{step}");
}

#[test]
fn a_standing_worktree_is_finished_by_the_add() {
    let record: BindingRecord = a_record(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let step: String = the_next_step_for_a_settling_clone("one", &record);
    assert_eq!(step, "run the add again at `one`");
}

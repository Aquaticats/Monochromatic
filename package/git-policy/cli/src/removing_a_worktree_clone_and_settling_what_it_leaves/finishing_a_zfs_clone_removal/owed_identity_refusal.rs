//! What:
//!  The refusal an unproved clone identity earns in the owed destroyer:
//!  a named refusal for a reused name,
//!  a named refusal for a pool that answers,
//!  and a still-busy standstill for a pool this process cannot see at all.
//! Why:
//!  A command in a namespace the pool was not imported into
//!  reads `ENOENT` for the clone,
//!  its parent,
//!  and every listing step alike;
//!  so its proof fails on the first listing step,
//!  however the clone stands.
//!  Naming that as an identity refusal on every command
//!  would hide the one refusal a person must act on,
//!  and the commit service,
//!  which reads the pool from the namespace that imported it,
//!  already owns the destroy that command cannot make.
//!  A pool that answers its parent but refuses a step,
//!  and a name that now holds another clone,
//!  keep their refusals,
//!  with the proof's own words beside them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = refusalForAnUnprovedIdentity(probe, plan, absence);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::OwedDestruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_pinned_parent,
};

/// What:
///  What an unproved clone identity earns:
///  a named refusal for a reused name or a pool that answers,
///  and a still-busy standstill for a pool this process cannot see at all.
/// Why:
///  The file's own doc gives the namespace shape;
///  this answer only maps the proof's outcome onto it,
///  so the live destroyer and its controls read one mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = refusalForAnUnprovedIdentity(probe, plan, absence);
/// ```
pub(super) fn refusal_for_an_unproved_identity(
    probe: &dyn DatasetReader,
    plan: &DestructionPlan,
    unproved: Result<CloneAbsence, RemovalStop>,
) -> OwedDestruction {
    return match unproved {
        Ok(CloneAbsence::Reused {
            guid,
        }) => OwedDestruction::Refused {
            said: format!(
                "the clone's identity could not be proved before its destroy \
                 (its recorded name now answers GUID {}, \
                 and no child of its parent carries the recorded GUID {})",
                guid.file_name(),
                plan.facts.clone_guid.file_name(),
            ),
        },
        Err(stop) => {
            if the_pool_does_not_answer_for_the_parent(probe, plan.facts.clone_dataset.as_str()) {
                OwedDestruction::StillBusy
            } else {
                OwedDestruction::Refused {
                    said: format!(
                        "the clone's identity could not be proved before its destroy ({})",
                        stop.message(),
                    ),
                }
            }
        }
        // The caller takes the gone and standing answers itself,
        // so neither reaches this answer.
        Ok(CloneAbsence::Gone)
        | Ok(CloneAbsence::There {
            ..
        }) => OwedDestruction::StillBusy,
    };
}

/// What:
///  Whether this process's pool reads answer `ENOENT`
///  for the clone's parent dataset too.
/// Why:
///  That is the shape a pool imported into another namespace takes here:
///  the clone's own name,
///  its parent,
///  and the first listing step all answer
///  that no pool or dataset stands.
///  A parent that answers proves this process can read the pool,
///  so a refusal past it is a real one to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const invisible = probe.identity(parent).errno === ENOENT;
/// ```
fn the_pool_does_not_answer_for_the_parent(
    probe: &dyn DatasetReader,
    clone_dataset: &str,
) -> bool {
    let Ok(parent) = the_pinned_parent(clone_dataset) else {
        return false;
    };
    return match probe.identity(parent.as_str()) {
        Err(failure) => failure.errno == Some(libc::ENOENT),
        Ok(_) => false,
    };
}

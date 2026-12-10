//! What:
//!  What the pool answers about the recorded clone's existence,
//!  read by its name and by its GUID under the pinned parent.
//! Why:
//!  The state this command exists for is a clone whose absence cannot be proved,
//!  so a refused or partial listing is an answer and never a stop:
//!  it is kept,
//!  printed as evidence,
//!  and the person confirms against it
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command",
//!  read 3,
//!  and W3 of the fourth removal-side check).
//!  A clone that answers,
//!  a name reused by another GUID and a GUID carried by another name are stops:
//!  each proves the recorded clone may stand,
//!  and no removal and no settling command acts on a slot whose clone stands.
//!  The proof itself is the removal's own,
//!  so the settling command and a removal can never disagree about what
//!  "gone" means.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const presence = theClonesPresence(probe, 'tank/wt/topic', guid);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::{
    SettlingStop,
    TheAbsenceBesideThePlan,
    ThePlanNobodyCouldRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};

/// What:
///  The four answers a pool gives about one recorded clone.
/// Why:
///  Each leads one way:
///  a clone that stands and a name or GUID that answers elsewhere refuse,
///  a proved absence goes on to confirm the removals,
///  and an absence the pool could not prove goes on too,
///  with the refusal kept as the evidence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Presence = { kind: 'stands'; name; guid } | { kind: 'elsewhere'; found } | { kind: 'gone' } | { kind: 'unprovable'; evidence };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TheClonesPresence {
    /// The recorded name answers with the recorded GUID.
    Stands {
        /// The name that answered.
        name: String,
        /// The GUID it answered.
        guid: DatasetGuid,
    },
    /// The recorded name answers with another GUID.
    TheNameHoldsAnother {
        /// The name that answered.
        name: String,
        /// The GUID it answered.
        guid: DatasetGuid,
    },
    /// Another name under the pinned parent carries the recorded GUID.
    AnswersElsewhere {
        /// The dataset that carries it.
        found: String,
    },
    /// No child of the pinned parent carries the name or the GUID.
    ProvedGone,
    /// The pool refused the listing or answered it only in part,
    /// and this is what it said.
    Unprovable {
        /// The refusal,
        /// kept for the lines a person reads.
        evidence: String,
    },
}

impl TheClonesPresence {
    /// Whether this answer proves the recorded clone may stand.
    pub fn stops(&self) -> bool {
        return matches!(
            self,
            TheClonesPresence::Stands { .. }
                | TheClonesPresence::TheNameHoldsAnother { .. }
                | TheClonesPresence::AnswersElsewhere { .. }
        );
    }

    /// What the plan folder holds for this clone,
    /// in the one difference a sentence about a plan it cannot read needs,
    /// or nothing for an answer that stops the run before the plan folder.
    /// Why:
    ///  A plan nobody can read is a stop at this command's sixth read,
    ///  and its sentence says whether a removal has a clone left to destroy
    ///  beside that plan,
    ///  which is what decides whether the release has a route.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const absence = presence.absenceBesideAPlan(); // 'gone' | 'unprovable' | undefined
    /// ```
    pub fn absence_beside_a_plan(&self) -> Option<TheAbsenceBesideThePlan> {
        return match self {
            TheClonesPresence::ProvedGone => Some(TheAbsenceBesideThePlan::Gone),
            TheClonesPresence::Unprovable {
                ..
            } => Some(TheAbsenceBesideThePlan::Unprovable),
            TheClonesPresence::Stands {
                ..
            }
            | TheClonesPresence::TheNameHoldsAnother {
                ..
            }
            | TheClonesPresence::AnswersElsewhere {
                ..
            } => None,
        };
    }

    /// The sentence a line prints for a stop,
    /// or nothing for an answer the run goes on from,
    /// with the plan beside the clone when one cannot be read.
    pub fn stop_sentence(
        &self,
        plan: Option<ThePlanNobodyCouldRead>,
    ) -> Option<SettlingStop> {
        return match self {
            TheClonesPresence::Stands {
                name,
                guid,
            } => Some(SettlingStop::TheCloneStillStands {
                clone: name.clone(),
                guid: guid.file_name(),
                plan,
            }),
            TheClonesPresence::TheNameHoldsAnother {
                name,
                guid,
            } => Some(SettlingStop::TheNameHoldsAnother {
                name: name.clone(),
                guid: guid.file_name(),
                plan,
            }),
            TheClonesPresence::AnswersElsewhere {
                found,
            } => Some(SettlingStop::TheCloneAnswersElsewhere {
                found: found.clone(),
                plan,
            }),
            TheClonesPresence::ProvedGone
            | TheClonesPresence::Unprovable {
                ..
            } => None,
        };
    }
}

/// What:
///  The pool's answer about one recorded clone,
///  as the settling command reads it.
/// Why:
///  The removal's proof answers with a stop where a listing refused,
///  and this command reads that same answer as the state it exists for,
///  so the mapping is stated once here rather than in the command's steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const presence = theClonesPresence(probe, clone, guid);
/// ```
pub fn the_clones_presence(
    probe: &dyn DatasetReader,
    clone_dataset: &str,
    clone_guid: DatasetGuid,
) -> TheClonesPresence {
    return match the_clone_absence(probe, clone_dataset, clone_guid) {
        Ok(CloneAbsence::There {
            name,
            guid,
        }) => match name == clone_dataset {
            true => TheClonesPresence::Stands {
                name,
                guid,
            },
            false => TheClonesPresence::AnswersElsewhere {
                found: name,
            },
        },
        Ok(CloneAbsence::Reused {
            guid,
        }) => TheClonesPresence::TheNameHoldsAnother {
            name: String::from(clone_dataset),
            guid,
        },
        Ok(CloneAbsence::Gone) => TheClonesPresence::ProvedGone,
        Err(stop) => TheClonesPresence::Unprovable {
            evidence: stop.message(),
        },
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_absence_tests.rs"]
mod tests;

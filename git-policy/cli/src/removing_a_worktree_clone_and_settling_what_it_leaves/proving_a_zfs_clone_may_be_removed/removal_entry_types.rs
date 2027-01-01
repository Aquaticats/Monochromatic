//! What:
//!  The shapes one removal's entry is made over and the step it takes with the plan that stands:
//!  the proof and loss those steps leave,
//!  and what the entry does with a plan that already stands.
//! Why:
//!  They are the entry's own vocabulary rather than a step of its order,
//!  and they are what `removal_entry.rs` and `removal_resume.rs` both name,
//!  so they sit in a file of their own that both use and neither owns.
//!  They decide nothing and write nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PreparedRemoval = { recorded, registration, proven, lost, forced };
//! type WhatTheEntryDoesWithAPlan = 'refuses-one-that-stands' | 'adopts-one-that-stands';
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::lineage_proof::ProvenRemoval;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::loss_names::NamesToBeLost;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;

/// What:
///  What one entry does with the destruction plan that stands for its clone.
/// Why:
///  A fresh entry refuses one,
///  a resumed removal adopts it,
///  and a forced start past a plan it could not read does neither:
///  it never reads the file,
///  because the file is what refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheEntryDoesWithAPlan = 'refuses-one-that-stands' | 'adopts-one-that-stands' | 'reads-no-plan';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum WhatTheEntryDoesWithAPlan {
    /// The entry refuses a plan that stands and names it.
    RefusesOneThatStands,
    /// The entry adopts a plan that stands and carries its loss forward.
    AdoptsOneThatStands,
    /// The entry reads no plan at all.
    ReadsNoPlan,
}

/// What:
///  One removal's proof and loss,
///  with the identities that stage proved and the acts force made.
/// Why:
///  The entry writes its plan from exactly these values and the reading prints them,
///  so neither can hold a clone of one reading and an origin of another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prepared = { recorded; registration; proven; lost; forced };
/// ```
pub(super) struct PreparedRemoval {
    /// The add's record as the removal read it.
    pub(super) recorded: RecordedBinding,
    /// The registration's live identity,
    /// which the plan's `admin` field records.
    pub(super) registration: ObjectId,
    /// The proof's identities,
    /// inventory and own snapshots.
    pub(super) proven: ProvenRemoval,
    /// The names a removal would lose.
    pub(super) lost: NamesToBeLost,
    /// What this run did only because of a force.
    pub(super) forced: ForcedActs,
}

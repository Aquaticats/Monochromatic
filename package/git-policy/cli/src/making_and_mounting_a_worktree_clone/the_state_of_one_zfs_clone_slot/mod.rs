//! What:
//!  Whether a file watch opened before a clone's mount still sees the tree
//!  afterwards,
//!  and the line that tells the person which watches to reopen.
//! Why:
//!  An inotify watch belongs to the directory object it was set on,
//!  never to the path:
//!  a mount over the slot covers the directory Git registered there,
//!  so a program that opened the slot before the mount holds a watch on the
//!  covered directory and sees no write in the clone's own tree
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Dependency repair and watchers").
//!  The wrapper can act on that fact in three ways,
//!  and this folder owns the two the wrapper can prove:
//!  it decides whether the path names another directory object than the one the
//!  registration recorded,
//!  and it writes the sentence naming the watches a person must reopen.
//!  It never reopens another process's watch and never stops a daemon:
//!  an editor's watcher is the editor's,
//!  and the owner decided on 2026-11-03 that the wrapper neither starts nor
//!  stops Git's fsmonitor daemon (`package/git-policy/cli/README.md`,
//!  "The wrapper's own Git and fsmonitor").
//!  The wrapper's own waits are safe by construction:
//!  each sets its watch when it starts waiting
//!  (`waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/watching_the_lock_folder.rs`),
//!  so no watch of the wrapper's outlives a mount.
//!  Plan step 21 builds this,
//!  and the add's end calls it once the fill is verified
//!  (`the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_run_end.rs`).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `slot_state_classification.rs`:
//!   the state one slot is in,
//!   in the design's order of proof.
//! - `slot_state_evidence.rs`:
//!   what the readings saw,
//!   one line per source.
//! - `slot_state_next_actions.rs`:
//!   the one next safe action for each state.
//! - `slot_state_report.rs`:
//!   the report and the lines it prints.
//! - `watch_rebinding.rs`:
//!   the comparison,
//!   the sentence and the one call the
//!   add's end makes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { watches, line } = afterTheMount(slot, recorded); // line only when the watches are blind
//! ```

pub mod watch_rebinding;

pub use watch_rebinding::{
    AfterTheMount,
    Watches,
    after_the_mount,
    the_object_the_path_shows,
    the_persons_line,
    what_a_watch_set_before_still_sees,
};

pub mod slot_state_classification;

pub mod slot_state_evidence;

pub mod slot_state_next_actions;

pub mod slot_state_report;

/// The binding record's own fixture,
///  shaped here so a control of this folder and of the move refusal build the
///  same record,
///  and never part of the release executable.
#[cfg(test)]
#[path = "slot_state_test_records.rs"]
pub(crate) mod slot_state_test_records;

pub use slot_state_classification::{
    ProofStoppedBy,
    SlotRouteState,
    classify_slot,
    slot_name_of,
};

pub use slot_state_evidence::evidence;

pub use slot_state_next_actions::{
    next_safe_action,
    registration_sentence,
};

pub use slot_state_report::{
    NO_DATASET,
    SlotStateReport,
    report_of,
};

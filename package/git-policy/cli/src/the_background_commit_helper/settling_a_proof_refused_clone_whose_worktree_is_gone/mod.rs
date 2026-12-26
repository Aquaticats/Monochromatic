//! What:
//!  Settling a proof-refused worktree clone whose worktree is already gone,
//!  also when hourly snapshots of the clone were made since it stopped,
//!  and telling a person once when the proof cannot be given.
//! Why:
//!  Two clones stood in `phase=settling` with `settleReason=proof` for days on 2026-12-23,
//!  their worktrees gone and the main checkout holding everything they held,
//!  while each kept its origin snapshot and hourly snapshots of the clone filled the drive
//!  (issue 7259).
//!  A worktree that is gone runs no command at its slot,
//!  so the add's own resume never reaches the clone;
//!  the commit service reads the binding records and settles that state to its end.
//!  The proof is the add's own:
//!  the clone's tree is compared with the fill proof before anything is destroyed,
//!  and the clone's own snapshots are destroyed before its head.
//!  A snapshot whose creation transaction group is at or below the clone's belongs to the history the clone inherited,
//!  so it cannot be shown to hold nothing the clone did not,
//!  and the settle refuses.
//!  A refusal is written as a notice in the common Git directory,
//!  shown once by the next wrapper command,
//!  and not written again for that slot
//!  (the record folder's `settling_clone_notices.rs`,
//!  which `doctor` reads too).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `settling_clone_pool.rs`:
//!   the pool seam the settle and its controls answer.
//! - `settling_proof_refused_clone_words.rs`:
//!   the sentence a person reads when the proof cannot be given.
//! - `settling_proof_refused_clone_steps.rs`:
//!   the list of gone-worktree proof settles,
//!   the snapshot split,
//!   and the record removals.
//! - `putting_the_private_proof_slot_away.rs`:
//!   the unmount of what a dead pass left at the private slot,
//!   and the removal of that slot's folder.
//! - `settling_proof_mounted_at_a_private_slot.rs`:
//!   the gone clone's tree proved at a private slot the root handler can mount without its worktree.
//! - `the_live_settling_clone_pool.rs`:
//!   the seam's live answer over the typed ZFS device and the add's own proof.
//! - `settling_proof_refused_clones.rs`:
//!   one settling clone taken through proof,
//!   snapshots,
//!   destroys and records.
//! - `settling_given_up_clones_notes.rs`:
//!   the note beside a set-aside clone and the questions a later pass asks of it.
//! - `settling_given_up_clones.rs`:
//!   the clones an add set aside,
//!   looked through one at a time and slowly.
//! - `the_live_settling_proof_refused_clones.rs`:
//!   the service's entry over this machine's own seams.

pub mod putting_the_private_proof_slot_away;
pub mod settling_clone_pool;
pub(crate) mod settling_given_up_clones;
mod settling_given_up_clones_notes;
pub mod settling_proof_mounted_at_a_private_slot;
pub mod settling_proof_refused_clone_steps;
pub mod settling_proof_refused_clone_words;
pub mod settling_proof_refused_clones;
pub mod the_live_settling_clone_pool;
pub mod the_live_settling_proof_refused_clones;

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_proof_refused_clones_tests.rs"]
mod tests;

//! What:
//!  The unmount half of the ZFS worktree clone route:
//!  one removal's staging folder under the account's `~/.cache`,
//!  the record beside it that lets a later process finish the unmount,
//!  the `user-cache` pin that orders the bind,
//!  the identity comparisons that guard every move,
//!  the stacked-mount rollback,
//!  the checked reattach,
//!  and the wrapper's `rmdir`-only cleanup.
//! Why:
//!  Plan step 9 builds the route the accepted design and its staging design
//!  settled:
//!  the handler reopens the recorded parent,
//!  verifies the slot and the mount,
//!  binds the staging folder and makes the bind private,
//!  moves the clone onto it,
//!  verifies the placement,
//!  releases the descriptors that would hold it busy,
//!  and unmounts from the held descriptor without force or lazy detach
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Descriptor mount and unmount";
//!  `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The unmount call from staging";
//!  `doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "Decision").
//!  The module lives beside the attach rather than inside the sweep,
//!  so the sweep's turn calls one dispatch function and two other rounds can
//!  change the sweep's own files without moving the unmount.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `staged_folder_error.rs`:
//!   Why a record or a staging folder's identity could not be read,
//!   written or compared.
//! - `staging_folder_name.rs` derives the directory and evidence names from a clone GUID.
//! - `staged_folder_identity.rs`:
//!   The five fields the route records for a staging folder:
//!   device,
//!   inode,
//!   birth time,
//!   owner and mode.
//! - `staging_call_words.rs`
//! - `slot_walk_calls.rs`:
//!   The walks and dataset reads the unmount turn needs:
//!   reopening the recorded parent,
//!   opening the.
//! - `staging_calls_contract.rs`
//! - `staged_unmount_held.rs`
//! - `staged_folder_record_text.rs`
//! - `staging_calls_the_handles.rs`
//! - `staged_folder_record.rs`:
//!   The staged-folder record:
//!   one JSON object per clone GUID beside its staging folder,
//!   holding the.
//! - `staged_record_reading.rs`:
//!   The order the staged-folder record is judged in:
//!   the boot id first and on its own,
//!   the handle.
//! - `staging_calls.rs`:
//!   The kernel calls the unmount route makes:
//!   the bind of the staging folder,
//!   its propagation change.
//! - `staging_claim.rs`:
//!   The staging claim one repository keeps for each folder the wrapper made,
//!   outside the queue for ignored file copies.
//! - `staging_claim_text.rs`
//! - `staging_claim_file.rs`
//! - `unmount_checks.rs`:
//!   The identity comparisons the unmount makes before any move:
//!   the reopened slot's mount id,
//!   device.
//! - `reattach.rs`:
//!   The checked move of a staged clone back to its slot:
//!   the slot opened without crossing anything,
//!   its.
//! - `unmount_turn_answers.rs`
//! - `unmount_turn_preflight.rs`
//! - `user_cache_pin_record.rs`
//! - `staged_unmount_recovery_outcome.rs`
//! - `staged_unmount_recovery_reads.rs`
//! - `staged_unmount_recovery_calls.rs`
//! - `unmount_turn_request.rs`
//! - `unmount_pair.rs`
//! - `unmount_record.rs`:
//!   The record a removal writes before its first bind,
//!   and the shape checks the staging folder must.
//! - `user_cache_pin.rs`:
//!   The pin of the `user-cache` mount,
//!   the account's passwd home it is reached from,
//!   and the check that.
//! - `staged_unmount.rs`:
//!   The unmount of a staged mount from the descriptor a process holds,
//!   and the later sweep that holds.
//! - `staged_unmount_recovery.rs`
//! - `unmount_turn.rs`:
//!   One removal's unmount turn:
//!   the checks,
//!   the staging folder and its record,
//!   the bind and its.
//! - `user_cache_pin_home_and_cache.rs`
//! - `mounts_that_keep_the_staging_folder.rs`:
//!   covering mounts and unreadable mount evidence that leave staging names in place.
//!
//! - `staging_release_proof.rs` matches the root record and the unmount request.
//! - `staging_cleanup.rs` describes claimed names and checks their identity.
//! - `staging_claim_preparation.rs` holds a private claim before an unmount intent is sent.
//! - `removing_the_claimed_staging_folder.rs` proves one empty folder can be removed.
//! - `staging_claim_sweep.rs` checks the repository's own claims after a removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = unmountOneClone(context, verified, request); // the sweep's unmount arm
//! ```

/// The names one GUID derives:
/// the folder,
/// its record and its claim.
pub mod staging_folder_name;

/// Why a staging record or folder identity could not be read.
pub mod staged_folder_error;

/// The five fields one staging folder's identity holds.
pub mod staged_folder_identity;

/// The record beside a staging folder and its write and read.
pub mod staged_folder_record;

/// The record's fields and the text it is written as.
pub mod staged_folder_record_text;

/// The `user-cache` pin's file and the words a refusal carries.
pub mod user_cache_pin_record;

/// The account's passwd home and the cache descriptor.
pub mod user_cache_pin_home_and_cache;

/// The `user-cache` pin's check against the cache's mount.
pub mod user_cache_pin;

/// The kernel handles a folder is named by,
/// and the two kernel files the calls read.
pub mod staging_calls_the_handles;

/// The kernel calls the unmount route makes,
/// behind one trait.
pub mod staging_calls;

/// The call names a refusal carries,
/// and its errno.
pub mod staging_call_words;

/// The trait every staging call and its control keeps.
pub mod staging_calls_contract;

/// The order the staged-folder record is judged in.
pub mod staged_record_reading;

/// The walks to the slot and the dataset GUID read.
pub mod slot_walk_calls;

/// The identity comparisons the unmount makes before any move.
pub mod unmount_checks;

/// The checked move of a staged clone back to its slot.
pub mod reattach;

/// The record a removal writes before its first bind.
pub mod unmount_record;

/// One removal's unmount turn.
pub mod unmount_turn;

/// What one turn answered and the refusals it builds.
pub mod unmount_turn_answers;

/// The facts and seams one unmount turn reads and acts on.
pub mod unmount_turn_request;

/// The read a forced removal makes over every holder namespace before the
/// turn's first mount call,
/// and the seam it asks the forced arm through.
pub mod unmount_turn_preflight;

/// The topmost read,
/// the pair's two unmounts and the move back.
pub mod unmount_pair;

/// The held-descriptor unmount and the later sweep from the record.
pub mod staged_unmount;

/// The two unmounts a held descriptor takes,
/// with their checks.
pub mod staged_unmount_held;

/// The finish of an interrupted unmount from the record's handle.
pub mod staged_unmount_recovery;
/// The two mount calls the staged-folder recovery makes:
/// the clone taken down there and then the bind,
/// and a leftover bind unbound.
#[cfg(target_os = "linux")]
pub mod staged_unmount_recovery_calls;
/// The two values the staged-folder recovery is written in:
/// what one later sweep reads,
/// and what the recovery answered.
#[cfg(target_os = "linux")]
pub mod staged_unmount_recovery_outcome;
/// The reads the staged-folder recovery makes before it acts:
/// the reading's words,
/// the mount a name lands on,
/// and the proof that nothing stands.
#[cfg(target_os = "linux")]
pub mod staged_unmount_recovery_reads;

/// The staging claim one repository keeps,
/// its own facts and the refusals it is judged by.
pub mod staging_claim;

/// One claim's text read field by field.
pub mod staging_claim_text;

/// The claim file written atomically and read back within its bound.
pub mod staging_claim_file;

/// A read failure or a covering mount that keeps a claimed folder.
mod mounts_that_keep_the_staging_folder;

/// The wrapper's rmdir-only cleanup and the folder's creation.
pub mod staging_cleanup;

/// The checks that turn one held staging claim into an empty-directory removal.
pub mod removing_the_claimed_staging_folder;

/// Reserve the unmount folder and bind its identity to the request.
pub(crate) mod staging_claim_preparation;

/// Match a claimed folder with its root record,
/// boot,
/// namespace and unmount answer.
pub(crate) mod staging_release_proof;

/// Settle only the repository's claims,
/// at the end of a bound removal.
pub(crate) mod staging_claim_sweep;

/// A recording implementation of the calls,
/// never in the release build.
#[cfg(test)]
pub(crate) mod staging_calls_control;

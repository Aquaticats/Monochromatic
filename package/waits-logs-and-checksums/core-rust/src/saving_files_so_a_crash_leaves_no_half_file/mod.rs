//! Saves a file under a new name first,
//! so a crash leaves the old file or the new one and never half of either,
//! with folders only the account may read,
//! syncing to disk,
//! and the reasons a save failed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_record_made_durable_with_a_sync.rs`:
//!   making a record that was already written survive a power loss:
//!   the flush of its file,
//!   the sync of the folder whose entry names it,
//!   and the switch a control makes both no-ops with.
//! - `a_record_or_folder_the_account_alone_may_read_and_write.rs`:
//!   the permission bits that keep a file or a folder to the account that made it,
//!   the folders the wrapper creates with them,
//!   and the removal of a folder tree it retires.
//! - `a_record_read_with_the_reason_it_was_refused.rs`:
//!   reading a record as a regular file,
//!   never through a final link and never past the caller's limit,
//!   and the reason a refusal gives.
//! - `cleaning_up_a_path_by_its_text.rs`:
//!   lexical path normalization.
//! - `entries_of_one_open_folder.rs`:
//!   one folder held open,
//!   and the entries below it read and listed by name.
//! - `log_lines_appended_without_a_lock.rs`:
//!   one line or entry appended to a log with one write,
//!   and the rotation that takes a full file off its name.
//! - `name_held_while_one_thread_publishes_it.rs`:
//!   the in-memory claim on a file name that one thread of this process is publishing by the checked rename.
//! - `publishing_entries_in_one_open_folder.rs`:
//!   entries created,
//!   filled and published by name below one open folder.
//! - `questions_about_a_path_or_a_byte.rs`:
//!   small questions about a path or a byte that the add plans ask.
//! - `random_names.rs`:
//!   random identifiers in the layout of the incumbent's `randomUUID`.
//! - `saving_private_files.rs`:
//!   writing a record whole:
//!   the staging file beside it,
//!   the exclusive publish,
//!   the rename that never replaces a name,
//!   and the names the other three files' callers reach.
//! - `private_storage_replacing_a_record.rs`:
//!   publishing a record over the one the same name already holds,
//!   in one rename,
//!   with or without making it durable.
//! - `rename_that_never_replaces.rs`:
//!   the rename that never replaces an existing name,
//!   and the test for a filesystem that cannot do it.
//! - `scratch_entry_removal.rs`:
//!   how one scratch entry is removed within its ceiling,
//!   and which commit scratch trees a later command takes for abandoned.
//! - `tree_held_by_a_live_process.rs`:
//!   the claim a live process keeps on a tree's own directory,
//!   and the question a sweep asks of it before removing a tree.
//! - `service_scratch_trees_of_queued_requests.rs`:
//!   the commit scratch trees the requests this service holds still name,
//!   which a collection is not to remove by age.
//! - `why_a_file_step_failed.rs`:
//!   the fail-closed failure of reading or recovering durable transaction state.
//! - `file_steps_that_report_why_they_failed.rs`:
//!   no-follow file operations recovery and landing share.
//! - `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`:
//!   what any scratch folder of this wrapper must be,
//!   how old an entry must be before a preparation removes it,
//!   the sweep that removes the stale entries of one folder,
//!   and which commit scratch trees a later command removes and what one is named.
//! - `private_scratch_places_repository.rs`:
//!   the repository scratch directory,
//!   its sweep and the paths a later attempt may use.
//! - `private_scratch_places.rs`:
//!   where short-lived private files live:
//!   the per-user scratch directory and the repository scratch directory,
//!   never the system temporary directory.
//! - `scratch_location_renewal.rs`:
//!   the renewal of a scratch directory's modification time while the command that keeps it is alive,
//!   and how often that happens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // saving_files_so_a_crash_leaves_no_half_file/index.ts: one `export * from './file'` per module below.
//! ```
/// The permission bits that keep a file or a folder to the account that made it,
/// the folders the wrapper creates with them,
/// and the removal of a folder tree it retires.
pub mod a_record_or_folder_the_account_alone_may_read_and_write;

/// Making a record that was already written survive a power loss:
/// the flush of its file,
/// the sync of the folder whose entry names it,
/// and the switch a control makes both no-ops with.
pub mod a_record_made_durable_with_a_sync;

/// Reading a record as a regular file,
/// never through a final link and never past the caller's limit,
/// and the reason a refusal gives.
pub mod a_record_read_with_the_reason_it_was_refused;

/// Writing a record whole:
/// the staging file beside it,
/// the exclusive publish,
/// the rename that never replaces a name,
/// and the names the other three files' callers reach.
pub mod saving_private_files;

/// Publishing a record over the one the same name already holds,
/// in one rename,
/// with or without making it durable.
pub mod private_storage_replacing_a_record;

/// One folder held open,
/// and the entries below it read and listed by name.
pub mod entries_of_one_open_folder;

/// Entries created,
/// filled and published by name below one open folder.
pub mod publishing_entries_in_one_open_folder;

/// How one scratch entry is removed within its ceiling,
/// and which commit scratch trees a later command takes for abandoned.
pub mod scratch_entry_removal;

/// Whether a tree is held by a live process,
/// asked by the claim a holder keeps on the tree's own directory,
/// and what a sweep does with that answer.
pub mod tree_held_by_a_live_process;

/// What any scratch folder of this wrapper must be:
/// the check that it is this account's private directory,
/// how old an entry must be before a preparation removes it,
/// and the sweep that removes the stale entries of one folder.
pub mod a_private_scratch_folder_and_the_stale_entries_a_sweep_removes;

/// The repository scratch directory,
/// its sweep and the paths a later attempt may use.
pub mod private_scratch_places_repository;

/// Where short-lived private files live:
///  the per-user scratch directory and the repository scratch directory,
///  never the system temporary directory.
pub mod private_scratch_places;

/// The renewal of a scratch directory's modification time while the command that keeps it is alive,
///  which is what keeps a sweep from taking a folder someone still uses.
pub mod scratch_location_renewal;

/// Random identifiers in the layout of the incumbent's `randomUUID`.
pub mod random_names;

/// Lexical path normalization.
pub mod cleaning_up_a_path_by_its_text;

/// The rename that never replaces an existing name,
///  and the test for a filesystem that cannot do it.
pub mod rename_that_never_replaces;

/// One line or entry appended to a log with one write,
/// and the rotation that takes a full file off its name.
pub mod log_lines_appended_without_a_lock;

/// The in-memory claim on a file name that one thread of this process is publishing by the checked rename.
pub mod name_held_while_one_thread_publishes_it;

/// Small questions about a path or a byte that the add plans ask.
#[cfg(unix)]
pub mod questions_about_a_path_or_a_byte;

/// The fail-closed failure of reading or recovering durable transaction state.
pub mod why_a_file_step_failed;

/// No-follow file operations recovery and landing share.
pub mod file_steps_that_report_why_they_failed;

/// The commit scratch trees the requests this service holds still name,
/// which a collection is not to remove by age.
pub mod service_scratch_trees_of_queued_requests;

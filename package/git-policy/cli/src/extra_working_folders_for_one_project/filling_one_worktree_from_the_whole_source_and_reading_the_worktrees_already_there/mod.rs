//! Fills a new worktree from a copy of its source's files instead of Git's own checkout,
//! with whether two paths may share data blocks,
//! the empty subvolume Git fills,
//! the target Git leaves,
//! the check that both convert files alike,
//! the swap and the index step,
//! and reads the worktrees already there:
//! the operands of a worktree command,
//! the branch each registration holds,
//! the processes working inside them,
//! the two commands that finish or remove one an interrupted add left,
//! and the record of one a removal kept.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_clone_block_cloning.rs`:
//!   the pool's block-cloning switch and what the clone rung does when it reads off.
//! - `worktree_clone_domain.rs`:
//!   the clone domain of a reflink:
//!   whether two paths share data blocks,
//!   and why they do not.
//! - `worktree_finish_commands.rs`:
//!   the commands a message prints to finish or remove a worktree an interrupted `git worktree add` left.
//! - `worktree_removed_notices.rs`:
//!   the notice that the commit service removed a worktree whose branch landed,
//!   and the lines a handed-over removal stores for its outcome.
//! - `worktree_operands.rs`:
//!   the operands of one `git worktree` subcommand,
//!   read the way Git's own option parser leaves them.
//! - `worktree_process_inside_answers.rs`:
//!   the answers one read of a process gives,
//!   and the words a person reads about the process that keeps a worktree.
//! - `worktree_process_inside_deleted_suffix.rs`:
//!   the suffix the kernel appends to a descriptor's target after the file is unlinked.
//! - `worktree_process_inside_parents_and_children_of_this_command.rs`:
//!   the programs that led to this command and those it started,
//!   whose command lines keep no worktree.
//! - `worktree_process_inside.rs`:
//!   whether any process is working inside a folder,
//!   which keeps a landed worktree.
//! - `whether_this_service_sees_every_program.rs`:
//!   whether the service may judge who works in a folder.
//! - `worktree_waiting_removal_notices.rs`:
//!   the notice of a removal that waits for such a service.
//! - `worktree_landed_registrations.rs`:
//!   the linked worktrees a repository registers,
//!   with the branch each one has checked out.
//! - `worktree_kept_notices.rs`:
//!   the record of a worktree a removal kept,
//!   which the next command of the repository shows once.
//! - `worktree_snapshot_source_attributes_in_untracked_folders.rs`:
//!   whether a folder Git lists as wholly untracked may hold a `.gitattributes` file.
//! - `worktree_snapshot_source_changed_paths.rs`:
//!   what Git's status lists as changed or untracked in a worktree,
//!   for the snapshot source.
//! - `worktree_subvolume.rs`:
//!   the empty subvolume made at the destination of a `git worktree add` before Git runs,
//!   and its cleanup.
//! - `worktree_snapshot_source_cheap_refusals.rs`:
//!   the reasons a snapshot rung or a clone rung cannot serve a planned add,
//!   read from the two filesystems before anything is copied.
//! - `worktree_snapshot_source_refusal.rs`:
//!   why a source cannot be copied,
//!   and which kind of check said so.
//! - `worktree_snapshot_source_reads.rs`:
//!   the reads the source's checks make,
//!   each timed as the work it is:
//!   the Git configuration and the reasons it rules a source out,
//!   and the cleanliness of the files.
//! - `worktree_snapshot_source.rs`:
//!   the snapshot source:
//!   whether the creating worktree can be snapshotted for a new worktree,
//!   and what that needs.
//! - `worktree_ladder_target_conversion_agreement.rs`:
//!   the checks that the new worktree converts files the way the source does:
//!   its conversion settings in the order the configuration gives them,
//!   its `.gitattributes` files against the source's,
//!   and every filter an attribute selects or the configuration extends.
//! - `worktree_ladder_target.rs`:
//!   what both filling rungs read from Git's `--no-checkout` result,
//!   and the one step that applies the tree difference.
//! - `worktree_snapshot_index_step.rs`:
//!   the index step of the snapshot rung:
//!   prove the copy against the source's index,
//!   settle an entry by content where the stat data cannot vouch for it,
//!   and keep the snapshot's own index when the source changed under the copy.
//! - `worktree_snapshot_place.rs`:
//!   the swap of a finished snapshot with the destination,
//!   and the settling of what the exchange displaced.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/index.ts: one `export * from './file'` per module below.
//! ```
/// The empty subvolume made at the destination of a `git worktree add` before Git runs,
/// and its cleanup.
#[cfg(target_os = "linux")]
pub mod worktree_subvolume;

/// The operands of one `git worktree` subcommand,
/// read the way Git's own option parser leaves them.
#[cfg(unix)]
pub mod worktree_operands;

/// The record of a worktree a removal kept,
/// which the next command of the repository shows once.
pub mod worktree_kept_notices;

/// The notice that the commit service removed a worktree whose branch landed,
/// which the next command of the repository shows once.
pub mod worktree_removed_notices;

/// The notice that a removal waits for a commit service that sees every program,
/// written once and shown once.
pub(crate) mod worktree_waiting_removal_notices;

/// Whether the commit service sees every program,
/// which every removal it makes by itself asks first.
pub(crate) mod whether_this_service_sees_every_program;

/// The clone domain of a reflink:
/// whether two paths share data blocks,
/// and why they do not.
#[cfg(target_os = "linux")]
pub mod worktree_clone_domain;

/// Whether a folder Git lists as wholly untracked may hold a `.gitattributes` file.
#[cfg(target_os = "linux")]
mod worktree_snapshot_source_attributes_in_untracked_folders;

/// What Git's status lists as changed or untracked in a worktree,
/// for the snapshot source.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_source_changed_paths;

/// The cheap reasons a snapshot rung or a clone rung cannot serve a planned add.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_source_cheap_refusals;

/// Why a source cannot be copied,
/// and which kind of check said so.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_source_refusal;

/// The reads the source's checks make,
/// each timed as the work it is.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_source_reads;

/// The snapshot source:
/// whether the creating worktree can be snapshotted for a new worktree,
/// and what that needs.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_source;

/// The swap of a finished snapshot with the destination,
/// and the settling of what the exchange displaced.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_place;

/// The index step of the snapshot rung:
/// prove the copy against the source's index,
/// settle an entry by content where the stat data cannot vouch for it,
/// and keep the snapshot's own index when the source changed under the copy.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_index_step;

/// The pool's block-cloning switch and what the clone rung does when it reads off.
#[cfg(target_os = "linux")]
pub mod worktree_clone_block_cloning;

/// The checks that the new worktree converts files the way the source does:
/// its conversion settings in the order the configuration gives them,
/// its `.gitattributes` files against the source's,
/// and every filter an attribute selects or the configuration extends.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_target_conversion_agreement;

/// What both filling rungs read from Git's `--no-checkout` result,
/// and the one step that applies the tree difference.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_target;

/// The commands a message prints to finish or remove a worktree an interrupted `git worktree add` left.
#[cfg(target_os = "linux")]
pub mod worktree_finish_commands;

/// The linked worktrees a repository registers,
/// with the branch each one has checked out.
pub mod worktree_landed_registrations;

/// Whether any process is working inside a folder,
/// which keeps a landed worktree.
/// The answers one read of a process gives,
/// and the words a person reads about the process that keeps a worktree.
pub mod worktree_process_inside_answers;

/// The suffix the kernel appends to a descriptor's target after the file is unlinked.
pub mod worktree_process_inside_deleted_suffix;

pub mod worktree_process_inside;
/// The programs that led to this command and those it started.
pub(crate) mod worktree_process_inside_parents_and_children_of_this_command;

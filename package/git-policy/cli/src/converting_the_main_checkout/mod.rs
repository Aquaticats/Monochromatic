//! Turns the main checkout into a btrfs subvolume,
//! a kind of disk that copies a whole folder at once,
//! and undoes it,
//! and holds the subvolume_ files of that conversion with the pieces both conversions are made of:
//! the disk's calls,
//! the pass that copies a tree,
//! the rewrite of Git's index,
//! the stage identity,
//! the claim one command at a time,
//! and the journal's text.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `single_owner_claim_record.rs`:
//!   the text of one claim file and the record it reads back as.
//! - `subvolume_anchor.rs`:
//!   an open directory that every operation inside it is addressed through,
//!   so a replaced path cannot redirect them.
//! - `subvolume_arguments.rs`:
//!   the grammar of `git monochromatic-git-policy-cli migrate-to-subvolume`.
//! - `subvolume_entry_count.rs`:
//!   the count of the entries under a checkout,
//!   from which the free space a migration needs follows.
//! - `subvolume_error.rs`:
//!   the failure type of the subvolume migration and its simulated-kill hook.
//! - `single_owner_claim_liveness.rs`:
//!   the owner a claim names and whether that process still runs.
//! - `single_owner_claim_purpose_note.rs`:
//!   the note beside a claim that names its purpose:
//!   its text,
//!   its two writers,
//!   and the reader that tells whose purpose it names.
//! - `subvolume_file_write_steps.rs`:
//!   write-and-flush and directory-flush steps that the migration's writers share.
//! - `single_owner_claim_files.rs`:
//!   the numbered claim files one item's claims are kept in:
//!   their generation names,
//!   the private file every write goes through,
//!   and the publishing,
//!   reading and releasing of one.
//! - `single_owner_claim.rs`:
//!   the numbered claim files that let exactly one command work on one worktree or checkout,
//!   without a lock.
//! - `subvolume_index.rs`:
//!   the stat rewrite of a Git index file's bytes.
//! - `subvolume_index_file_rewrite_and_install.rs`:
//!   the rewrite of one index's stat fields and the install that replaces the index with it.
//! - `subvolume_index_file_zeroed_stat.rs`:
//!   an index with the stat data of named paths zeroed,
//!   so Git hashes those files instead of trusting them.
//! - `subvolume_index_install_into_new_worktree.rs`:
//!   the first index of a new worktree:
//!   written into `index.lock` and linked under its name,
//!   nothing replaced.
//! - `subvolume_journal_leftover_names.rs`:
//!   the names a killed journal write may leave beside the journal.
//! - `subvolume_journal_writes.rs`:
//!   the journal's durable writes:
//!   one file written exclusively and renamed over its target,
//!   and the error for a journal that cannot be understood.
//! - `subvolume_journal.rs`:
//!   the migration journal beside the checkout.
//! - `subvolume_lock.rs`:
//!   the index locks the migration holds,
//!   marked with a token that names the migration.
//! - `subvolume_index_files.rs`:
//!   the index stat rewrite applied to the checkout's index and to those of its linked worktrees.
//! - `subvolume_platform.rs`:
//!   the operating-system operations of the migration behind one trait,
//!   and the Linux implementation.
//! - `subvolume_preflight.rs`:
//!   the paths of a migration and the refusals that stop it before anything is created.
//! - `subvolume_preflight_paths.rs`:
//!   the paths of a migration and the free space its metadata needs.
//! - `subvolume_preflight_refusal.rs`:
//!   one refusal and the two texts it is built from.
//! - `subvolume_migrate_options.rs`:
//!   what a person asked a migration to do,
//!   and how one ended.
//! - `subvolume_preflight_rollback_refusals.rs`:
//!   the refusals of a rollback and of deleting the old tree.
//! - `subvolume_registered_worktrees.rs`:
//!   the linked worktrees of a main checkout and the registrations that are not one of them.
//! - `subvolume_index_refresh_of_every_worktree.rs`:
//!   the index rewrite of a checkout and of every linked worktree inside it,
//!   side by side within the host's budget.
//! - `subvolume_sync_attrs.rs`:
//!   copying owner,
//!   permissions,
//!   times and extended attributes onto a copy.
//! - `subvolume_sync_attrs_fifo.rs`:
//!   opening and creating the named pipes of a copied tree.
//! - `subvolume_sync_attrs_losses.rs`:
//!   what a copy of one entry could not carry,
//!   counted by kind.
//! - `subvolume_sync_attrs_extended.rs`:
//!   the extended attributes copied onto a copy,
//!   removed from it and compared with the original's.
//! - `subvolume_sync_attrs_owner_and_times.rs`:
//!   the owner,
//!   permission bits and times of a copy,
//!   set in the order that keeps them.
//! - `subvolume_sync_pass_state_and_checks.rs`:
//!   the pieces every step of a tree sync shares:
//!   options,
//!   statistics,
//!   work entries,
//!   the pass state and the entry checks.
//! - `subvolume_pass_report.rs`:
//!   the lines a tree pass says about what it could not carry into the destination.
//! - `subvolume_sync.rs`:
//!   one idempotent pass that makes a directory tree match another,
//!   in process.
//! - `subvolume_run.rs`:
//!   the state a migration command carries between its steps.
//! - `subvolume_migrate_words.rs`:
//!   the lines a migration says:
//!   the facts the run begins with,
//!   and the closing text with everything left to do.
//! - `subvolume_rollback_subvolume_removal.rs`:
//!   removing a subvolume and every subvolume nested in it,
//!   deepest first.
//! - `subvolume_sync_copy_link_record.rs`:
//!   the bookkeeping of a file with several names in a tree pass:
//!   whether a destination file is one of the recorded copies,
//!   recording a copy,
//!   and linking the next name to an earlier copy.
//! - `subvolume_sync_copy_one_entry.rs`:
//!   the copying of one source entry (file,
//!   symbolic link,
//!   named pipe) into the destination,
//!   as methods of the pass.
//! - `subvolume_sync_source_child.rs`:
//!   the dispatch of one source child by what it is.
//! - `subvolume_tree_proof.rs`:
//!   whether one entry of a tree that is about to be deleted is proved to stand,
//!   byte for byte,
//!   in the tree that is kept.
//! - `subvolume_what_a_deletion_keeps.rs`:
//!   the entries of a tree about to be deleted that cannot be proved to stand in the tree that is kept,
//!   moved into a folder beside the checkout.
//! - `worktree_convert_candidate.rs`:
//!   the worktree a conversion might change,
//!   read from its `.git` file and the registration that file names,
//!   without starting Git:
//!   its canonical root,
//!   its administrative and common directories,
//!   and the exact bytes of its `.git` file.
//! - `worktree_convert_inspection.rs`:
//!   the first look at a worktree a conversion might change:
//!   the sibling name the copy is built at,
//!   and every reason the conversion must not start,
//!   with the kind of each.
//! - `worktree_convert_journal_text.rs`:
//!   the shape of one conversion's journal,
//!   and the text it is written as.
//! - `worktree_convert_journal_writes.rs`:
//!   writing a conversion's journal into a file of its own,
//!   reading it back,
//!   and sweeping a temporary file a killed write left.
//! - `worktree_convert_journal.rs`:
//!   the journal of a conversion and the retirement of the kernel lock file older releases left.
//! - `subvolume_preflight_git_state_refusals.rs`:
//!   the refusals about Git's own state in a checkout and its linked worktrees.
//! - `worktree_convert_stage_identity.rs`:
//!   the identity of the object at a path,
//!   at a conversion's converting name,
//!   and with the directory that holds it held open.
//! - `subvolume_migrate_steps.rs`:
//!   the steps that change the checkout:
//!   create,
//!   the index locks,
//!   the exchange,
//!   and the finish.
//! - `subvolume_preflight_migration_refusals.rs`:
//!   the refusals that stop a fresh or resumed migration before anything is created.
//! - `subvolume_migrate.rs`:
//!   converting a main checkout into a btrfs subvolume,
//!   resumably.
//! - `subvolume_rollback_identity.rs`:
//!   which directory a name holds,
//!   by identity,
//!   for the carry and the rollback's exchange.
//! - `subvolume_rollback_carry_back.rs`:
//!   carrying the person's work back out of the new subvolume.
//! - `subvolume_rollback_stage.rs`:
//!   which directory the rollback deletes as the migration's stage,
//!   and the refusal when it is not the subvolume the migration made.
//! - `subvolume_rollback_refusals.rs`:
//!   the refusals a rollback and a deletion of the old tree answer with.
//! - `subvolume_rollback_removal.rs`:
//!   deleting the old tree once the person asks for it.
//! - `subvolume_rollback_swap.rs`:
//!   the exchange that turns the checkout back into the original tree.
//! - `subvolume_rollback.rs`:
//!   undoing a migration and deleting the old tree.
//! - `subvolume_command.rs`:
//!   `git monochromatic-git-policy-cli migrate-to-subvolume`:
//!   root discovery,
//!   modes and exit statuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // converting_the_main_checkout/index.ts: one `export * from './file'` per module below.
//! ```
/// The stat rewrite of a Git index file's bytes.
#[cfg(target_os = "linux")]
pub mod subvolume_index;

/// The first index of a new worktree:
/// written into `index.lock` and linked under its name,
/// nothing replaced.
#[cfg(target_os = "linux")]
pub mod subvolume_index_install_into_new_worktree;

/// The linked worktrees of a main checkout and the registrations that are not one of them.
#[cfg(target_os = "linux")]
pub mod subvolume_registered_worktrees;

/// An index with the stat data of named paths zeroed,
/// so Git hashes those files instead of trusting them.
#[cfg(target_os = "linux")]
pub mod subvolume_index_file_zeroed_stat;

/// The rewrite of one index's stat fields and the install that replaces the index with it.
#[cfg(target_os = "linux")]
pub mod subvolume_index_file_rewrite_and_install;

/// The index stat rewrite applied to the checkout's index and to those of its linked worktrees.
#[cfg(target_os = "linux")]
pub mod subvolume_index_files;

/// The index rewrite of a checkout and of every linked worktree inside it,
/// side by side within the host's budget.
#[cfg(target_os = "linux")]
pub mod subvolume_index_refresh_of_every_worktree;

/// Write-and-flush and directory-flush steps that the migration's writers share.
#[cfg(target_os = "linux")]
pub mod subvolume_file_write_steps;

/// The failure type of the subvolume migration and its simulated-kill hook.
#[cfg(target_os = "linux")]
pub mod subvolume_error;

/// The operating-system operations of the migration behind one trait,
/// and the Linux implementation.
#[cfg(target_os = "linux")]
pub mod subvolume_platform;

/// What a copy of one entry could not carry,
/// counted by kind.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_attrs_losses;

/// The extended attributes copied onto a copy,
/// removed from it and compared with the original's.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_attrs_extended;

/// The owner,
/// permission bits and times of a copy,
/// set in the order that keeps them.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_attrs_owner_and_times;

/// Opening and creating the named pipes of a copied tree.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_attrs_fifo;

/// Copying owner,
/// permissions,
/// times and extended attributes onto a copy.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_attrs;

/// The dispatch of one source child by what it is.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_source_child;

/// One idempotent pass that makes a directory tree match another,
/// in process.
#[cfg(target_os = "linux")]
pub mod subvolume_sync;

/// Whether one entry of a tree that is about to be deleted is proved to stand,
/// byte for byte,
/// in the tree that is kept.
#[cfg(target_os = "linux")]
pub mod subvolume_tree_proof;

/// The lines a tree pass says about what it could not carry into the destination.
#[cfg(target_os = "linux")]
pub mod subvolume_pass_report;

/// The pieces every step of a tree sync shares:
/// options,
/// statistics,
/// work entries,
/// the pass state and the entry checks.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_pass_state_and_checks;

/// The bookkeeping of a file with several names in a tree pass:
/// whether a destination file is one of the recorded copies,
/// recording a copy,
/// and linking the next name to an earlier copy.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_copy_link_record;

/// The copying of one source entry (file,
/// symbolic link,
/// named pipe) into the destination,
/// as methods of the pass.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_copy_one_entry;

/// The index locks the migration holds,
/// marked with a token that names the migration.
#[cfg(target_os = "linux")]
pub mod subvolume_lock;

/// An open directory that every operation inside it is addressed through,
/// so a replaced path cannot redirect them.
#[cfg(target_os = "linux")]
pub mod subvolume_anchor;

/// The names a killed journal write may leave beside the journal.
#[cfg(target_os = "linux")]
pub mod subvolume_journal_leftover_names;

/// The journal's durable writes:
/// one file written exclusively and renamed over its target,
/// and the error for a journal that cannot be understood.
#[cfg(target_os = "linux")]
pub mod subvolume_journal_writes;

/// The migration journal beside the checkout.
#[cfg(target_os = "linux")]
pub mod subvolume_journal;

/// The count of the entries under a checkout,
/// from which the free space a migration needs follows.
#[cfg(target_os = "linux")]
pub mod subvolume_entry_count;

/// The paths of a migration and the free space its metadata needs.
#[cfg(target_os = "linux")]
pub mod subvolume_preflight_paths;

/// One refusal and the two texts it is built from.
#[cfg(target_os = "linux")]
pub mod subvolume_preflight_refusal;

/// The refusals about Git's own state in a checkout and its linked worktrees.
#[cfg(target_os = "linux")]
pub mod subvolume_preflight_git_state_refusals;

/// The refusals that stop a fresh or resumed migration before anything is created.
#[cfg(target_os = "linux")]
pub mod subvolume_preflight_migration_refusals;

/// The refusals of a rollback and of deleting the old tree.
#[cfg(target_os = "linux")]
pub mod subvolume_preflight_rollback_refusals;

/// The paths of a migration and the refusals that stop it before anything is created.
#[cfg(target_os = "linux")]
pub mod subvolume_preflight;

/// The entries of a tree about to be deleted that cannot be proved to stand in the tree that is kept,
/// moved into a folder beside the checkout.
#[cfg(target_os = "linux")]
pub mod subvolume_what_a_deletion_keeps;

/// The state a migration command carries between its steps.
#[cfg(target_os = "linux")]
pub mod subvolume_run;

/// What a person asked a migration to do,
/// and how one ended.
#[cfg(target_os = "linux")]
pub mod subvolume_migrate_options;

/// The steps that change the checkout:
/// create,
/// the index locks,
/// the exchange,
/// and the finish.
#[cfg(target_os = "linux")]
pub mod subvolume_migrate_steps;

/// The lines a migration says:
/// the facts the run begins with,
/// and the closing text with everything left to do.
#[cfg(target_os = "linux")]
pub mod subvolume_migrate_words;

/// Converting a main checkout into a btrfs subvolume,
/// resumably.
#[cfg(target_os = "linux")]
pub mod subvolume_migrate;

/// The refusals a rollback and a deletion of the old tree answer with.
#[cfg(target_os = "linux")]
pub mod subvolume_rollback_refusals;

/// Carrying the person's work back out of the new subvolume.
#[cfg(target_os = "linux")]
pub mod subvolume_rollback_carry_back;

/// Deleting the old tree once the person asks for it.
#[cfg(target_os = "linux")]
pub mod subvolume_rollback_removal;

/// The exchange that turns the checkout back into the original tree.
#[cfg(target_os = "linux")]
pub mod subvolume_rollback_swap;

/// Undoing a migration and deleting the old tree.
#[cfg(target_os = "linux")]
pub mod subvolume_rollback;

/// Which directory the rollback deletes as the migration's stage,
/// and the refusal when it is not the subvolume the migration made.
#[cfg(target_os = "linux")]
pub mod subvolume_rollback_stage;

/// Removing a subvolume and every subvolume nested in it,
/// deepest first.
pub mod subvolume_rollback_subvolume_removal;

/// Which directory a name holds,
/// by identity,
/// for the carry and the rollback's exchange.
pub mod subvolume_rollback_identity;

/// The grammar of `git monochromatic-git-policy-cli migrate-to-subvolume`.
pub mod subvolume_arguments;

/// `git monochromatic-git-policy-cli migrate-to-subvolume`:
/// root discovery,
/// modes and exit statuses.
#[cfg(target_os = "linux")]
pub mod subvolume_command;

/// A stand-in `Platform` on a plain directory tree.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod subvolume_test_support_plain_platform;

/// A stand-in platform that can fail a clone and every hard link.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod subvolume_test_support_hooked_platform;

/// A stand-in platform that answers that it flushes its writes.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod subvolume_test_support_flushing_platform;

/// The fixture checkouts and run helpers of the subvolume migration controls.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod subvolume_test_support_fixtures;

/// The stand-in platform and fixture checkouts of the subvolume migration controls.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod subvolume_test_support;

/// The controls for issue 6420:
/// the four ways the checkout migration lost a person's data,
/// and the three faults the same issue names beside them.
#[cfg(all(test, target_os = "linux"))]
mod subvolume_no_data_is_lost_tests;

/// The text of one claim file and the record it reads back as.
#[cfg(target_os = "linux")]
pub mod single_owner_claim_record;

/// The note beside a claim that names its purpose:
/// its text,
/// its two writers,
/// and the reader that tells whose purpose it names.
#[cfg(target_os = "linux")]
pub mod single_owner_claim_purpose_note;

/// The numbered claim files one item's claims are kept in:
/// their generation names,
/// the private file every write goes through,
/// and the publishing,
/// reading and releasing of one.
#[cfg(target_os = "linux")]
pub mod single_owner_claim_files;

/// The owner a claim names and whether that process still runs.
#[cfg(target_os = "linux")]
pub mod single_owner_claim_liveness;

/// The numbered claim files that let exactly one command work on one worktree or checkout,
/// without a lock.
#[cfg(target_os = "linux")]
pub mod single_owner_claim;

/// The worktree a conversion might change,
/// read from its `.git` file and the registration that file names,
/// without starting Git.
#[cfg(target_os = "linux")]
pub mod worktree_convert_candidate;

/// The first look at a worktree a conversion might change:
/// the sibling name the copy is built at,
/// and every reason the conversion must not start,
/// with the kind of each.
#[cfg(target_os = "linux")]
pub mod worktree_convert_inspection;

/// The identity of the object at a path,
/// at a conversion's converting name,
/// and with the directory that holds it held open.
#[cfg(target_os = "linux")]
pub mod worktree_convert_stage_identity;

/// The shape of one conversion's journal,
/// and the text it is written as.
#[cfg(target_os = "linux")]
pub mod worktree_convert_journal_text;

/// Writing a conversion's journal into a file of its own,
/// reading it back,
/// and sweeping a temporary file a killed write left.
#[cfg(target_os = "linux")]
pub mod worktree_convert_journal_writes;

/// The claim a conversion takes and the retirement of the kernel lock file older releases left.
#[cfg(target_os = "linux")]
pub mod worktree_convert_journal;

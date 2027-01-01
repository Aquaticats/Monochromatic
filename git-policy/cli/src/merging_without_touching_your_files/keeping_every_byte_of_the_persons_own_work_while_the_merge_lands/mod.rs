//! Reads from Git what the merge needs,
//! judges every path it changes,
//! takes a file aside before the merge replaces or deletes it,
//! keeps a copy of a person's own bytes beside the path,
//! merges their two layers,
//! the worktree and the index,
//! onto the merge's result,
//! and holds the message,
//! the records and the lines a merge that stopped or was saved leaves.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_carry_place_write.rs`:
//!   the entry such a write makes:
//!   the mode Git's own checkout gives a file,
//!   a symbolic link,
//!   and the permission bits a person set on their own entry;
//!   and the mode and permission bits a path stands with,
//!   which the entry reader and a capture ask it for.
//! - `merge_isolation_carry_write_forms.rs`:
//!   the two forms one step of a carry writes:
//!   what one path's index entry becomes,
//!   and what its worktree file becomes.
//! - `merge_isolation_a_directory_the_branch_explains.rs`:
//!   whether a directory standing where the merge puts a file holds only files the merge deletes,
//!   judged through every directory below it.
//! - `merge_isolation_the_merges_paths_judged.rs`:
//!   the judgement of each path a merge changes:
//!   how the worktree stands at it against the two sides,
//!   and a directory the branch's own files explain.
//! - `merge_isolation_carry_kept_path.rs`:
//!   one path a carry kept whole:
//!   what stands at it of the person's work,
//!   what the merge made of it,
//!   and the line that says both and names the command that reaches the merge's version.
//! - `merge_isolation_carry_layer_sides.rs`:
//!   the three sides of one layer of one path:
//!   the mode and the object each side holds,
//!   and the mode the layer ends with.
//! - `merge_isolation_carry_layers.rs`:
//!   what one layer of one path ends as once the person's work is merged with the merge.
//! - `merge_isolation_carry_write_failures.rs`:
//!   why a carry or a clear stopped,
//!   and the words a write that stopped leaves about the copy it kept.
//! - `merge_isolation_carry_objects.rs`:
//!   the Git plumbing a capture runs:
//!   the bytes of one path written as one object,
//!   the index's own entries,
//!   and the directory a Git start runs in.
//! - `merge_isolation_carry_reads.rs`:
//!   what a carry reads from the repository:
//!   the file form and the stored bytes of one object,
//!   one path's index entry,
//!   and the raw changes between two commits.
//! - `merge_isolation_carry_plans.rs`:
//!   what one captured path's writes are,
//!   once the merge's change is known.
//! - `merge_isolation_carry_notice.rs`:
//!   the lines a carried merge prints about the paths it kept,
//!   merged or left alone.
//! - `merge_isolation_index_reading.rs`:
//!   the index read the way a merge's recovery needs it.
//! - `merge_isolation_carry_ref.rs`:
//!   the ref of its own that keeps a capture's objects from `git gc`,
//!   and the dropping of that ref once nothing needs it.
//! - `merge_isolation_carry_landed.rs`:
//!   what Git's own update left at each path of a merge,
//!   which tells its own file from a save that accepts it.
//! - `merge_isolation_message.rs`:
//!   the commit message of an isolated merge.
//! - `merge_isolation_take_aside_names.rs`:
//!   the private name a take gives a file it moves aside,
//!   and the merge record that name is tied to.
//! - `merge_isolation_kept_copies.rs`:
//!   the copies of the person's own bytes a merge keeps beside a path,
//!   and the record of each.
//! - `merge_isolation_kept_copies_words.rs`:
//!   the lines a kept copy earns,
//!   and the reason it stays when the file at its path holds its bytes.
//! - `merge_isolation_take_asides_proof.rs`:
//!   the evidence a take or a removal rests on:
//!   the bytes a path holds as Git's object store reads them,
//!   and the last look a kept copy's removal is decided by.
//! - `merge_isolation_take_asides_finish.rs`:
//!   what comes of the files one take moved aside:
//!   the putting back of the ones no write reached,
//!   the proof that nothing can write into one any more,
//!   the removal of the private names once the merge's content is in place,
//!   and the restore of what Git did not write.
//! - `merge_isolation_kept_copies_decisions_evidence.rs`:
//!   the evidence one decision about a kept copy rests on:
//!   which merge names the copy,
//!   where else its bytes are kept,
//!   and whether the file at its path holds them again in the same form.
//! - `merge_isolation_kept_copies_decisions_outcomes.rs`:
//!   what one decision does about a copy,
//!   and the line each of the three prints.
//! - `merge_isolation_kept_copies_decisions.rs`:
//!   the one decision every command makes about a copy a merge kept.
//! - `merge_isolation_kept_copies_decisions_sweep.rs`:
//!   the copies a command decides all at once:
//!   every copy this worktree's records name,
//!   and the copies left beside one path of a merge that still runs.
//! - `merge_isolation_take_asides.rs`:
//!   the take of a worktree file a merge must replace or delete,
//!   and the private names it leaves behind.
//! - `merge_isolation_carry_place_judgement.rs`:
//!   the judgement one planned worktree write stands on and the answer it gives:
//!   what stood at the path when the write was judged,
//!   the index entries a check accepts,
//!   and what the write came to.
//! - `merge_isolation_carry_place_private_names.rs`:
//!   the private names one such write makes beside its path:
//!   the name the new bytes are written under before they take the path,
//!   and the removal of a name the write turned out not to need.
//! - `merge_isolation_carry_place_take.rs`:
//!   the take of the entry a planned write judged:
//!   the rename that moves it aside,
//!   the check of the identity and the bytes the take caught,
//!   and the putting back of an entry that was not the one that was judged.
//! - `merge_isolation_carry_place.rs`:
//!   putting one planned worktree write in place,
//!   or leaving a path alone because what stands there is not the entry that was judged.
//! - `merge_isolation_carry_write_batches.rs`:
//!   which step of a carry a batch of writes is,
//!   and the test markers each of its steps reaches.
//! - `merge_isolation_carry_mark_reached.rs`:
//!   reaching one test marker of a carry write,
//!   or refusing the step when the marker variable is malformed.
//! - `merge_isolation_carry_writes.rs`:
//!   what a carry writes:
//!   the index records of a batch,
//!   one file through a private name and a rename,
//!   and the bounded wait for `index.lock`.
//! - `merge_isolation_carry_apply_at_the_worktree_top.rs`:
//!   what one step of the carry reads at the top of the worktree:
//!   the object and the index entry each side of one captured path holds,
//!   whether what stands at a path is one of the two the capture and the change explain,
//!   and the context and the runner its Git starts with.
//! - `merge_isolation_carry_apply_clear_and_restore_what_is_already_in_place.rs`:
//!   whether a path already holds what a putting back would write there.
//! - `merge_isolation_carry_apply_clear_and_restore.rs`:
//!   the two writes of a carry that put a path back without merging anything:
//!   the clear before the merge,
//!   and the restore of a merge that did not land.
//! - `merge_isolation_carry_apply.rs`:
//!   writing it back:
//!   the carry of each layer after the merge,
//!   and the report the command ends with.
//! - `merge_isolation_git_reads.rs`:
//!   the questions an isolated merge asks Git.
//! - `merge_isolation_open_merge_words.rs`:
//!   the sentences a person reads about the merge another command left open.
//! - `merge_isolation_apply_findings.rs`:
//!   the words an isolated merge prints when it could not be finished now.
//! - `merge_isolation_apply_findings_what_stood_in_the_checkout.rs`:
//!   what stood in this checkout against a merge's write,
//!   and the lines for a save that could not be kept or recorded.
//! - `merge_isolation_save_records_the_ref_that_was_typed.rs`:
//!   the ref a save keeps for the merge the next command makes again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_every_byte_of_the_persons_own_work_while_the_merge_lands/index.ts: one `export * from './file'` per module below.
//! ```
/// The judgement of each path a merge changes:
/// how the worktree stands at it against the two sides,
/// and a directory the branch's own files explain.
pub mod merge_isolation_the_merges_paths_judged;

/// Whether a directory standing where the merge puts a file holds only files the merge deletes,
/// judged through every directory below it.
pub mod merge_isolation_a_directory_the_branch_explains;

/// The ref a save keeps for the merge a later command makes again.
pub mod merge_isolation_save_records_the_ref_that_was_typed;

/// The index read the way a merge's recovery needs it.
pub mod merge_isolation_index_reading;

/// The private name a take gives a file it moves aside,
/// and the merge record that name is tied to.
pub mod merge_isolation_take_aside_names;

/// The take of a worktree file a merge must replace or delete,
/// and the private names it leaves behind.
pub mod merge_isolation_take_asides;

/// The proof that no program can write into a file whose last name is about to go.
pub mod merge_isolation_take_asides_proof;

/// What comes of the files one take moved aside:
/// the putting back of the ones no write reached,
/// the proof that nothing can write into one any more,
/// the removal of the private names once the merge's content is in place,
/// and the restore of what Git did not write.
pub mod merge_isolation_take_asides_finish;

/// Whether a path already holds what a putting back would write there.
pub mod merge_isolation_carry_apply_clear_and_restore_what_is_already_in_place;

/// Why a carry or a clear stopped,
/// and the words a write that stopped leaves about the copy it kept.
pub mod merge_isolation_carry_write_failures;

/// Which step of a carry a batch of writes is,
/// and the test markers each of its steps reaches.
pub mod merge_isolation_carry_write_batches;

/// The two forms one step of a carry writes:
/// what one path's index entry becomes,
/// and what its worktree file becomes.
pub mod merge_isolation_carry_write_forms;

/// The copies of the person's own bytes a merge keeps beside a path,
/// and the record of each.
pub mod merge_isolation_kept_copies;

/// The evidence one decision about a kept copy rests on:
/// which merge names the copy,
/// where else its bytes are kept,
/// and whether the file at its path holds them again in the same form.
pub mod merge_isolation_kept_copies_decisions_evidence;

/// What one decision does about a copy,
/// and the line each of the three prints.
pub mod merge_isolation_kept_copies_decisions_outcomes;

/// The one decision every command makes about a copy a merge kept.
pub mod merge_isolation_kept_copies_decisions;

/// The copies a command decides all at once:
/// every copy this worktree's records name,
/// and the copies left beside one path of a merge that still runs.
pub mod merge_isolation_kept_copies_decisions_sweep;

/// The lines a kept copy earns,
/// and the reason it stays when the file at its path holds its bytes.
pub mod merge_isolation_kept_copies_words;

/// The commit message of an isolated merge.
pub mod merge_isolation_message;

/// The Git plumbing a capture runs:
/// the bytes of one path written as one object,
/// the index's own entries,
/// and the directory a Git start runs in.
pub mod merge_isolation_carry_objects;

/// The ref of its own that keeps a capture's objects from `git gc`,
/// and the dropping of that ref once nothing needs it.
pub mod merge_isolation_carry_ref;

/// What one step of the carry reads at the top of the worktree.
pub mod merge_isolation_carry_apply_at_the_worktree_top;

/// The clear before the merge and the restore of a merge that did not land.
pub mod merge_isolation_carry_apply_clear_and_restore;

/// Writing it back:
/// the carry of each layer after the merge,
/// and the report the command ends with.
pub mod merge_isolation_carry_apply;

/// What a carry reads from the repository:
/// the file form and the stored bytes of one object,
/// one path's index entry,
/// and the raw changes between two commits.
pub mod merge_isolation_carry_reads;

/// What Git's own update left at each path of a merge,
/// which tells its own file from a save that accepts it.
pub mod merge_isolation_carry_landed;

/// What a carry writes:
/// the index records of a batch,
/// one file through a private name and a rename,
/// and the bounded wait for `index.lock`.
pub mod merge_isolation_carry_mark_reached;

pub mod merge_isolation_carry_writes;

/// What one captured path's writes are,
/// once the merge's change is known.
pub mod merge_isolation_carry_plans;

/// The three sides of one layer of one path:
/// the mode and the object each side holds,
/// and the mode the layer ends with.
pub mod merge_isolation_carry_layer_sides;

/// What one layer of one path ends as once the person's work is merged with the merge.
pub mod merge_isolation_carry_layers;

/// The lines a carried merge prints about the paths it kept,
/// merged or left alone.
pub mod merge_isolation_carry_notice;

/// One path a carry kept whole:
/// what stands at it of the person's work,
/// what the merge made of it,
/// and the line that says both and names the command that reaches the merge's version.
pub mod merge_isolation_carry_kept_path;

/// The judgement one planned worktree write stands on and the answer it gives.
pub mod merge_isolation_carry_place_judgement;

/// The private names one such write makes beside its path.
pub mod merge_isolation_carry_place_private_names;

/// The take of the entry a planned write judged.
pub mod merge_isolation_carry_place_take;

/// Putting one planned worktree write in place,
/// or leaving a path alone because what stands there is not the entry that was judged.
pub mod merge_isolation_carry_place;

/// The entry such a write makes:
/// the mode Git's own checkout gives a file,
/// a symbolic link,
/// and the permission bits a person set on their own entry.
pub mod merge_isolation_carry_place_write;

/// The words an isolated merge prints when it could not be finished now.
pub mod merge_isolation_apply_findings;

/// What stood in this checkout against a merge's write,
/// and the lines for a save that could not be kept or recorded.
pub mod merge_isolation_apply_findings_what_stood_in_the_checkout;

/// The questions an isolated merge asks Git and the terminal.
pub mod merge_isolation_git_reads;

/// The sentences a person reads about the merge another command left open in this checkout.
pub mod merge_isolation_open_merge_words;

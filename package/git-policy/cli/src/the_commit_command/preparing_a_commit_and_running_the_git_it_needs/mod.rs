//! Prepares the commit a person typed: reads the command line and the selection, builds the private index the project's rules correct, runs the git commit Git itself builds and waits for it under a ceiling, sends the request and retries when the branch moved, keeps the timing record, and gates what landed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `commit_args_token_bytes.rs`:
//!   one token of a commit command line,
//!   read as the bytes it is:
//!   an option's name,
//!   a cluster's letters and the value it carries inline.
//! - `commit_args.rs`:
//!   argument transforms of native preparation:
//!   normalisation,
//!   global split,
//!   `-a` removal and private arguments.
//! - `commit_conclusion.rs`:
//!   the conclusion of a settled commit transaction:
//!   preparation,
//!   landing and post-landing completion.
//! - `commit_index_selection.rs`:
//!   the selection a commit names:
//!   the choices that shape its private index,
//!   its `git add` arguments and the interactive selection.
//! - `commit_no_change.rs`:
//!   the normalization-only transaction for a correction that removed every change.
//! - `commit_pathspec_matching_nothing.rs`:
//!   the pathspec a caller names that Git refuses for matching nothing,
//!   read from the words of the private staging (issue 6283).
//! - `commit_prepare_part_durations.rs`:
//!   how long each stretch of a commit's preparation held no Git child,
//!   by name,
//!   for the timing record.
//! - `native_commit_configuration.rs`:
//!   the configuration native `git commit` reads that decides what it writes,
//!   and its effective values.
//! - `post_commit.rs`:
//!   the post-commit gate over a landed commit:
//!   its events,
//!   its blocking and the backup it allows.
//! - `commit_index_bytes.rs`:
//!   the one read of the real index that every private copy of a commit is written from.
//! - `commit_form_refusal_from_git.rs`:
//!   the refusal Git prints for such a form,
//!   asked of Git itself.
//! - `commit_index_copying.rs`:
//!   the copying of the real index into a private index and the check of whether it may seed an explicit-path commit.
//! - `commit_staged_additions.rs`:
//!   the finding for a staged deletion that an explicit-path commit cannot record.
//! - `commit_selection_staging_failure.rs`:
//!   why a start of the private staging ended:
//!   Git's own failure,
//!   or the caller's pathspec that matches nothing.
//! - `commit_selection_staging_element_words.rs`:
//!   the words one pathspec element is read as:
//!   an exact file name,
//!   a directory or a pattern,
//!   or a subtraction that applies to every element of the list.
//! - `commit_selection_staging_selection.rs`:
//!   what one selection gives the staging step:
//!   its elements,
//!   the pathspec file itself,
//!   or nothing when this reader cannot take that file.
//! - `commit_selection_staging.rs`:
//!   the worktree paths an explicit-path commit stages,
//!   and the two `git add` starts that stage them.
//! - `commit_carried_additions.rs`:
//!   the selected additions an explicit-path commit carries into its private index,
//!   each with the stat data the real index recorded,
//!   and the one in-process write that puts them there.
//! - `commit_index_entries_at_named_paths.rs`:
//!   the entries two index files hold at the paths a named selection spells,
//!   read in process,
//!   so the staged-deletion question and the staged-additions question start no Git over a long list of names.
//! - `commit_index_checks.rs`:
//!   the questions about the private index this process answers without a Git start:
//!   whether it holds exactly the base revision's tree,
//!   and which selected paths the real index stages as additions.
//! - `commit_objects_pack.rs`:
//!   the one pack file a commit's staged worktree bytes are written into, and its index,
//!   so the entries naming them are ones `git write-tree` accepts.
//! - `commit_index_named_worktree_entries_plain_files.rs`:
//!   the named worktree files this route stages as plain files:
//!   one file's bytes and the stat data the index records,
//!   the modes and the bound that read follows,
//!   and the index entry the file is written as.
//! - `commit_index_named_worktree_entries_paths_git_would_rewrite.rs`:
//!   the named paths Git itself would store as other bytes than the worktree holds,
//!   asked of Git in one start.
//! - `commit_index_named_worktree_entries.rs`:
//!   the named worktree files an explicit-path commit writes into its private index in process,
//!   each with the object name and the bytes the policies then read,
//!   so a correction is known before `git add` stages anything.
//! - `commit_worktree_records.rs`:
//!   the worktree completion records of selected corrections and of hook changes,
//!   read from one listing of the settled entries and with their original blob names computed in process.
//! - `commit_index_staging.rs`:
//!   the staging of one selection into the private commit index:
//!   the copy of the index this preparation read,
//!   the reset to the base an explicit-path commit needs,
//!   and the `git add` that stages the selected paths.
//! - `commit_index_retry.rs`:
//!   the second attempt of an initialization whose branch moved under the commit,
//!   which rebuilds the private index to hold exactly the tree it commits.
//! - `commit_named_ignored_files.rs`:
//!   the named files an ignore rule refuses,
//!   decided from the selection before any `git add` runs (issue 6278).
//! - `commit_staged_deletions.rs`:
//!   the commit-only finding for a staged deletion that an explicit-path commit cannot record because the path is
//!   still on disk.
//! - `private_index_stage.rs`:
//!   slice 6:
//!   writes one corrected file into the private commit index as a blob and an index entry.
//! - `commit_convergence.rs`:
//!   slice 6:
//!   the commit path's bounded policy convergence over the private index.
//! - `commit_index.rs`:
//!   the private commit index of one transaction:
//!   its files,
//!   and the initialization that reads the real index once and refreshes the private copy.
//! - `scratch_commit_step.rs`:
//!   what the waiting notice of the scratch `git commit` saw while the step ran,
//!   for the timing record.
//! - `commit_timing_record_line.rs`:
//!   one timing record as the single line of JSON it is written as.
//! - `commit_timing_record_writing.rs`:
//!   the one append that writes a timing record to its file,
//!   best effort.
//! - `commit_command_input.rs`:
//!   what one commit command is handed,
//!   and how it ended.
//! - `commit_command_directory.rs`:
//!   the directory one commit command runs in:
//!   the effective invocation directory after every `-C`,
//!   and the real Git the commit's own starts run.
//! - `commit_command_words.rs`:
//!   the words one commit command says when it stops,
//!   each handed to the thread that writes standard error.
//! - `commit_command_form_refusal.rs`:
//!   the refusal of a `git commit` whose options are a form real Git refuses,
//!   with Git's own status and bytes.
//! - `scratch_step_ceiling_stop.rs`:
//!   what the ceiling of the scratch `git commit` does when it comes:
//!   ends the step it watches,
//!   and answers whether that step was signalled.
//! - `scratch_step_stall_decided_once.rs`:
//!   the one decision two enforcers of a step's ceiling make together:
//!   whether the ceiling stands aside for a step the kernel holds in a disk wait,
//!   and the process the kernel is holding.
//! - `scratch_step_held_by_the_kernel.rs`:
//!   the line a commit prints when the step it stopped is still held by the kernel.
//! - `scratch_step_look_below.rs`:
//!   one look at the step the commit waits for and the programs below it.
//! - `scratch_step_notice_line.rs`:
//!   the line a commit prints while it waits for the `git commit` of its scratch repository.
//! - `scratch_step_programs_below.rs`:
//!   the programs a look of the notice saw below the step,
//!   and the time each was credited with.
//! - `native_commit_waiting_notice_ceiling.rs`:
//!   the ceiling of the commit Git builds in the scratch repository,
//!   as the setting a person gives it.
//! - `native_commit_waiting_notice_signing.rs`:
//!   whether that commit is signed:
//!   the configuration says so or the command line asks for it.
//! - `native_commit_waiting_notice_watch.rs`:
//!   the thread that watches that commit:
//!   one look at the step and the programs below it,
//!   the ceiling's decision,
//!   and the line a person reads while it runs.
//! - `native_commit_waiting_notice.rs`:
//!   the waiting notice of the commit Git builds in the scratch repository.
//! - `scratch_step_stop_words.rs`:
//!   the words a stopped scratch `git commit` prints.
//! - `scratch_step_stop_record.rs`:
//!   the record of one stop of the scratch `git commit`,
//!   taken whole from the enforcer of its ceiling that ended the step.
//! - `commit_preparation_ceiling_duty.rs`:
//!   the duty one native commit hands the wait that owns its step:
//!   the spot the step's number is published into,
//!   and its ceiling with everything that wait is told.
//! - `commit_preparation.rs`:
//!   native `git commit` in the shadow,
//!   the prepared commit read back and `prepared.json`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // preparing_a_commit_and_running_the_git_it_needs/index.ts: one `export * from './file'` per module below.
//! ```
/// The refusal Git prints for such a form,
///  asked of Git itself.
pub mod commit_form_refusal_from_git;

/// Slice 6:
/// writes one corrected file into the private commit index as a blob and an index entry.
pub mod private_index_stage;

/// Slice 6:
/// the commit path's bounded policy convergence over the private index.
pub mod commit_convergence;

/// The conclusion of a settled commit transaction:
/// preparation,
/// landing and post-landing completion.
pub mod commit_conclusion;

/// The normalization-only transaction for a correction that removed every change.
pub mod commit_no_change;

/// The finding for a staged deletion that an explicit-path commit cannot record.
pub mod commit_staged_additions;

/// The selected additions an explicit-path commit carries into its private index,
/// each with the stat data the real index recorded,
/// and the one in-process write that puts them there.
pub mod commit_carried_additions;

pub mod commit_staged_deletions;

/// The entries two index files hold at the paths a named selection spells,
/// read in process,
/// so the staged-deletion question and the staged-additions question start no Git over a long list of names.
pub mod commit_index_entries_at_named_paths;

/// The named worktree files this route stages as plain files,
/// with the stat data and the index entry each one is written as.
pub mod commit_index_named_worktree_entries_plain_files;

/// The named paths Git itself would store as other bytes than the worktree holds,
/// asked of Git in one start.
pub mod commit_index_named_worktree_entries_paths_git_would_rewrite;

/// The named worktree files an explicit-path commit writes into its private index in process,
/// so the policies know which of the paths it names they correct before `git add` stages any of them.
pub mod commit_index_named_worktree_entries;

/// The one pack file a commit's staged worktree bytes are written into, and its index,
/// so that the entries naming them are ones `git write-tree` accepts.
pub mod commit_objects_pack;

/// What one commit command is handed,
/// and how it ended.
pub mod commit_command_input;

/// The directory one commit command runs in:
/// the effective invocation directory after every `-C`,
/// and the real Git the commit's own starts run.
pub mod commit_command_directory;

/// The words one commit command says when it stops,
/// each handed to the thread that writes standard error.
pub mod commit_command_words;

/// The refusal of a `git commit` whose options are a form real Git refuses,
/// with Git's own status and bytes.
pub mod commit_command_form_refusal;

/// The worktree completion records of selected corrections and of hook changes.
pub mod commit_worktree_records;

/// One timing record as the single line of JSON it is written as.
pub mod commit_timing_record_line;

/// The one append that writes a timing record to its file,
/// best effort.
pub mod commit_timing_record_writing;

/// How long each stretch of a commit's preparation held no Git child,
/// by name,
/// for the timing record.
pub mod commit_prepare_part_durations;

/// Argument transforms of native preparation:
/// normalisation,
/// global split,
/// `-a` removal and private arguments.
pub mod commit_args;

/// One token of a commit command line,
/// read as the bytes it is:
/// an option's name,
/// a cluster's letters and the value it carries inline.
pub mod commit_args_token_bytes;

/// The private commit index of one transaction:
/// its files,
/// and the initialization that reads the real index once and refreshes the private copy.
pub mod commit_index;

/// The questions about the private index this process answers without a Git start:
/// whether it holds exactly the base revision's tree,
/// and which selected paths the real index stages as additions.
pub mod commit_index_checks;

/// The staging of one selection into the private commit index:
/// the copy of the index this preparation read,
/// the reset to the base an explicit-path commit needs,
/// and the `git add` that stages the selected paths.
pub mod commit_index_staging;

/// The second attempt of an initialization whose branch moved under the commit,
/// which rebuilds the private index to hold exactly the tree it commits.
pub mod commit_index_retry;

/// The worktree paths an explicit-path commit stages,
/// and the two `git add` starts that stage them.
pub mod commit_selection_staging;

/// Why a start of the private staging ended:
/// Git's own failure,
/// or the caller's pathspec that matches nothing.
pub mod commit_selection_staging_failure;

/// The words one pathspec element is read as:
/// an exact file name,
/// a directory or a pattern,
/// or a subtraction that applies to every element of the list.
pub mod commit_selection_staging_element_words;

/// What one selection gives the staging step:
/// its elements,
/// the pathspec file itself,
/// or nothing when this reader cannot take that file.
pub mod commit_selection_staging_selection;

/// The named files an ignore rule refuses,
/// decided from the selection before any `git add` runs (issue 6278).
pub mod commit_named_ignored_files;

/// The pathspec a caller names that Git refuses for matching nothing,
/// read from the words of the private staging (issue 6283).
pub mod commit_pathspec_matching_nothing;

/// The one read of the real index that every private copy of a commit is written from.
pub mod commit_index_bytes;

/// The copying of the real index into a private index and the check of whether it may seed an explicit-path commit.
pub mod commit_index_copying;

/// What the waiting notice of the scratch `git commit` saw while the step ran,
/// for the timing record.
pub mod scratch_commit_step;

/// The selection a commit names:
/// the choices that shape its private index,
/// its `git add` arguments and the interactive selection.
pub mod commit_index_selection;

/// The duty one native commit hands the wait that owns its step:
/// the spot the step's number is published into,
/// and its ceiling with everything that wait is told.
pub mod commit_preparation_ceiling_duty;

/// Native `git commit` in the shadow,
/// the prepared commit read back and `prepared.json`.
pub mod commit_preparation;

/// The configuration native `git commit` reads that decides what it writes,
/// and its effective values.
pub mod native_commit_configuration;

/// What the ceiling of the scratch `git commit` does when it comes:
/// ends the step it watches,
/// and answers whether that step was signalled.
pub mod scratch_step_ceiling_stop;

/// The words a stopped scratch `git commit` prints.
pub mod scratch_step_stop_words;

/// The record of one stop of the scratch `git commit`,
/// taken whole from the enforcer of its ceiling that ended the step.
pub mod scratch_step_stop_record;

/// The one decision two enforcers of a step's ceiling make together:
/// whether the ceiling stands aside for a step the kernel holds in a disk wait.
pub mod scratch_step_stall_decided_once;

/// The line a commit prints while it waits for the `git commit` of its scratch repository.
pub mod scratch_step_notice_line;

/// The line a commit prints when the step it stopped is still held by the kernel.
pub mod scratch_step_held_by_the_kernel;

/// The programs a look of the notice saw below the step,
/// and the time each was credited with.
pub mod scratch_step_programs_below;

/// One look at the step the commit waits for and the programs below it.
pub mod scratch_step_look_below;

/// The ceiling of the commit Git builds in the scratch repository,
/// as the setting a person gives it.
pub mod native_commit_waiting_notice_ceiling;

/// Whether that commit is signed:
/// the configuration says so or the command line asks for it.
pub mod native_commit_waiting_notice_signing;

/// The thread that watches that commit:
/// one look at the step and the programs below it,
/// the ceiling's decision,
/// and the line a person reads while it runs.
pub mod native_commit_waiting_notice_watch;

/// The waiting notice of the commit Git builds in the scratch repository.
pub mod native_commit_waiting_notice;

/// The post-commit gate over a landed commit:
/// its events,
/// its blocking and the backup it allows.
pub mod post_commit;

/// The work the preparation's whole-pathset questions do,
/// counted before a mend and after it:
/// the Git starts the two questions about the real index make over named paths,
/// the words the staging of a named selection carries,
/// the Git start the ignored-path question makes,
/// and the bytes a second policy pass reads again.
#[cfg(test)]
#[path = "commit_preparation_work_counted_tests.rs"]
mod preparation_work_counted_tests;

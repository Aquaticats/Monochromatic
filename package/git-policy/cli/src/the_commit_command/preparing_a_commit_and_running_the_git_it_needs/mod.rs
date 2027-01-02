//! Prepares the commit a person typed:
//! reads the command line and the selection,
//! builds the private index the project's rules correct,
//! runs the git commit Git itself builds and waits for it under a ceiling,
//! sends the request and retries when the branch moved,
//! keeps the timing record,
//! and gates what landed.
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
//! - `commit_carried_additions.rs`:
//!   the selected additions an explicit-path commit carries into its private index,
//!   each with the stat data the real index recorded,
//!   and the one in-process write that puts them there.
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
//! - `commit_conclusion.rs`:
//!   the conclusion of a settled commit transaction:
//!   preparation,
//!   landing and post-landing completion.
//! - `commit_index_bytes.rs`:
//!   the one read of the real index that every private copy of a commit is written from.
//! - `commit_form_refusal_from_git.rs`:
//!   the refusal Git prints for such a form,
//!   asked of Git itself.
//! - `commit_command_form_refusal.rs`:
//!   the refusal of a `git commit` whose options are a form real Git refuses,
//!   with Git's own status and bytes.
//! - `commit_index_copying.rs`:
//!   the copying of the real index into a private index and the check of whether it may seed an explicit-path commit.
//! - `commit_index_named_worktree_entries_plain_files.rs`:
//!   the named worktree files this route stages as plain files:
//!   one file's bytes and the stat data the index records,
//!   the modes and the bound that read follows,
//!   and the index entry the file is written as.
//! - `commit_index_retry.rs`:
//!   the second attempt of an initialization whose branch moved under the commit,
//!   which rebuilds the private index to hold exactly the tree it commits.
//! - `commit_index_selection.rs`:
//!   the selection a commit names:
//!   the choices that shape its private index,
//!   its `git add` arguments and the interactive selection.
//! - `commit_no_change.rs`:
//!   the normalization-only transaction for a correction that removed every change.
//! - `commit_objects_pack_workers.rs`:
//!   the number of threads the pack writer starts for a window of blobs.
//! - `commit_objects_pack_deflate.rs`:
//!   the blobs of one pack deflated across the machine's threads,
//!   one bounded window at a time.
//! - `commit_objects_pack.rs`:
//!   the one pack file a commit's staged worktree bytes are written into,
//!   and its index,
//!   so the entries naming them are ones `git write-tree` accepts.
//! - `commit_pathspec_matching_nothing.rs`:
//!   the pathspec a caller names that Git refuses for matching nothing,
//!   read from the words of the private staging (issue 6283).
//! - `commit_prepare_part_durations.rs`:
//!   how long each stretch of a commit's preparation held no Git child,
//!   by name,
//!   for the timing record.
//! - `commit_selection_staging_element_words.rs`:
//!   the words one pathspec element is read as:
//!   an exact file name,
//!   a directory or a pattern,
//!   or a subtraction that applies to every element of the list.
//! - `commit_staged_additions.rs`:
//!   the finding for a staged deletion that an explicit-path commit cannot record.
//! - `commit_selection_staging_failure.rs`:
//!   why a start of the private staging ended:
//!   Git's own failure,
//!   or the caller's pathspec that matches nothing.
//! - `commit_selection_staging_selection.rs`:
//!   what one selection gives the staging step:
//!   its elements,
//!   the pathspec file itself,
//!   or nothing when this reader cannot take that file.
//! - `commit_selection_staging.rs`:
//!   the worktree paths an explicit-path commit stages,
//!   and the two `git add` starts that stage them.
//! - `commit_index_entries_at_named_paths.rs`:
//!   the entries two index files hold at the paths a named selection spells,
//!   read in process,
//!   so the staged-deletion question and the staged-additions question start no Git over a long list of names.
//! - `commit_index_named_worktree_entries_paths_git_would_rewrite.rs`:
//!   the named paths Git itself would store as other bytes than the worktree holds,
//!   asked of Git in one start.
//! - `commit_index_checks.rs`:
//!   the questions about the private index this process answers without a Git start:
//!   whether it holds exactly the base revision's tree,
//!   and which selected paths the real index stages as additions.
//! - `commit_index_unchanged_marks.rs`:
//!   the assume-unchanged marks an explicit-path preparation writes on the entries the base shares with its private
//!   index,
//!   so Git and the staleness walk skip every file the commit does not name.
//! - `commit_index_named_worktree_entries.rs`:
//!   the named worktree files an explicit-path commit writes into its private index in process,
//!   each with the object name and the bytes the policies then read,
//!   so a correction is known before `git add` stages anything.
//! - `commit_index_staging.rs`:
//!   the staging of one selection into the private commit index:
//!   the copy of the index this preparation read,
//!   the reset to the base an explicit-path commit needs,
//!   and the `git add` that stages the selected paths.
//! - `commit_index.rs`:
//!   the private commit index of one transaction:
//!   its files,
//!   and the initialization that reads the real index once and refreshes the private copy.
//! - `commit_named_ignored_files.rs`:
//!   the named files an ignore rule refuses,
//!   decided from the selection before any `git add` runs (issue 6278).
//! - `commit_staged_deletions.rs`:
//!   the commit-only finding for a staged deletion that an explicit-path commit cannot record because the path is
//!   still on disk.
//! - `commit_timing_record_line.rs`:
//!   one timing record as the single line of JSON it is written as.
//! - `commit_worktree_records.rs`:
//!   the worktree completion records of selected corrections and of hook changes,
//!   read from one listing of the settled entries and with their original blob names computed in process.
//! - `native_commit_configuration.rs`:
//!   the configuration native `git commit` reads that decides what it writes,
//!   and its effective values.
//! - `native_commit_waiting_notice_ceiling.rs`:
//!   the ceiling of the commit Git builds in the scratch repository,
//!   as the setting a person gives it.
//! - `post_commit.rs`:
//!   the post-commit gate over a landed commit:
//!   its events,
//!   its blocking and the backup it allows.
//! - `private_index_stage.rs`:
//!   slice 6:
//!   writes one corrected file into the private commit index as a blob and an index entry.
//! - `commit_convergence.rs`:
//!   slice 6:
//!   the commit path's bounded policy convergence over the private index.
//! - `scratch_commit_step.rs`:
//!   what the waiting notice of the scratch `git commit` saw while the step ran,
//!   for the timing record.
//! - `commit_timing_record_writing.rs`:
//!   the one append that writes a timing record to its file,
//!   best effort.
//! - `scratch_step_ceiling_stop.rs`:
//!   what the ceiling of the scratch `git commit` does when it comes:
//!   ends the step it watches,
//!   and answers whether that step was signalled.
//! - `scratch_step_held_by_the_kernel.rs`:
//!   the line a commit prints when the step it stopped is still held by the kernel.
//! - `scratch_step_look_below.rs`:
//!   one look at the step the commit waits for and the programs below it.
//! - `scratch_step_notice_line.rs`:
//!   the line a commit prints while it waits for the `git commit` of its scratch repository.
//! - `scratch_step_programs_below.rs`:
//!   the programs a look of the notice saw below the step,
//!   and the time each was credited with.
//! - `scratch_step_stall_decided_once.rs`:
//!   the one decision two enforcers of a step's ceiling make together:
//!   whether the ceiling stands aside for a step the kernel holds in a disk wait,
//!   and the process the kernel is holding.
//! - `native_commit_waiting_notice_watch.rs`:
//!   the thread that watches that commit:
//!   one look at the step and the programs below it,
//!   the ceiling's decision,
//!   and the line a person reads while it runs.
//! - `scratch_step_stop_words.rs`:
//!   the words a stopped scratch `git commit` prints.
//! - `scratch_step_stop_record.rs`:
//!   the record of one stop of the scratch `git commit`,
//!   taken whole from the enforcer of its ceiling that ended the step.
//! - `service_commit_args_editor_opening.rs`:
//!   whether a `commit` command line opens an editor.
//! - `service_commit_args_fixed_message.rs`:
//!   the arguments of a commit Git built,
//!   rewritten so that the message the person already typed is used as it is and no editor opens.
//! - `service_commit_fitting_request.rs`:
//!   whether the request the embedded route would send fits the one line the service reads.
//! - `service_commit_line_reissued.rs`:
//!   the command line a commit is built again with once its editor has run and the branch moved.
//! - `service_commit_attempt_values.rs`:
//!   the values one commit command carries from the first attempt of its loop to the last.
//! - `service_commit_rebuild_ceiling.rs`:
//!   how long a commit whose branch moved under its build is built again,
//!   and the line that says so.
//! - `service_commit_after_a_moved_branch.rs`:
//!   what a commit does when the service answers that the branch moved under it.
//! - `service_commit_saved_message.rs`:
//!   the file a typed message is kept in when the commit it belonged to cannot be made.
//! - `service_commit_starts_the_server.rs`:
//!   the first thing a commit does about the service:
//!   start the server itself when nothing answers,
//!   and say why when it does not come up.
//! - `service_commit_tree_ownership.rs`:
//!   which end of a commit's scratch tree a submitted request leaves it to.
//! - `service_commit_waiting_notices.rs`:
//!   the submission of a prepared commit whose waiting notices are written away from the thread that waits.
//! - `named_paths_of_selection.rs`:
//!   the exact path names an explicit-path selection asked this commit to record,
//!   relative to the repository top whatever the person typed.
//! - `service_prepare_changes_config_and_pathspec_steps.rs`:
//!   the smaller steps of a service preparation.
//! - `native_commit_waiting_notice_signing.rs`:
//!   whether that commit is signed:
//!   the configuration says so or the command line asks for it.
//! - `native_commit_waiting_notice.rs`:
//!   the waiting notice of the commit Git builds in the scratch repository.
//! - `commit_preparation_ceiling_duty.rs`:
//!   the duty one native commit hands the wait that owns its step:
//!   the spot the step's number is published into,
//!   and its ceiling with everything that wait is told.
//! - `commit_preparation.rs`:
//!   native `git commit` in the shadow,
//!   the prepared commit read back and `prepared.json`.
//! - `service_native.rs`:
//!   the commits real Git builds for the service:
//!   an editor,
//!   a signature,
//!   and what the service does not embed.
//! - `service_commit_request_of.rs`:
//!   the request one attempt of a commit sends:
//!   the amended commit landing as a new one,
//!   the commit Git builds,
//!   or the commit the service builds from captured changes.
//! - `service_prepare_selection_refusals.rs`:
//!   the findings a preparation ends with when the selection the command line makes cannot be committed.
//! - `service_prepare_unmerged_staging.rs`:
//!   the staging start that puts every unmerged file's working copy into the commit's own index.
//! - `service_prepare_own_git_steps.rs`:
//!   the two Git steps a service preparation starts itself,
//!   with the face a task of the runtime asks.
//! - `service_prepare_what_it_reads.rs`:
//!   what a preparation reads once before it stages anything:
//!   the layout,
//!   the selection,
//!   the capture,
//!   the scratch directory,
//!   and the two index files.
//! - `service_prepare_the_policies.rs`:
//!   the policies a preparation runs over the commit's own index.
//! - `service_replay.rs`:
//!   the retry of a commit the service sent back:
//!   the captured change merged onto the branch,
//!   never prepared again from the worktree.
//! - `service_replay_capture_order.rs`:
//!   the capture order of every shared path of a replay,
//!   from one walk over the history.
//! - `service_replay_conclusion.rs`:
//!   the refusal of a conclusion whose operation another command ended while the commit was prepared.
//! - `service_prepare_the_ready_shape.rs`:
//!   the shape every ending of a preparation shares,
//!   and the conclusion state a retry is compared against.
//! - `service_replay_line_text.rs`:
//!   the small text steps of the replay of captured changes.
//! - `service_replay_the_word_pass.rs`:
//!   the word-level second pass over the files a line merge could not settle.
//! - `service_replay_the_merge_onto_the_branch.rs`:
//!   the tree the captured change makes,
//!   the merge of it onto the branch as it is now,
//!   and the commit that landed first on a path that still conflicts.
//! - `service_prepare_the_commit_index.rs`:
//!   the commit's own index,
//!   from the change a retry captured or from the working copy the command line selects.
//! - `copied_function_index_file.rs`:
//!   the repository's one functions index read at its place,
//!   and the query of that index for the commit's functions.
//! - `copied_function_verification.rs`:
//!   checking one indexed place in the committer's own tree,
//!   and wording the sentence for one copy.
//! - `copied_function_notes.rs`:
//!   the note lines a commit earns for bringing copied functions,
//!   capped at ten with one line counting the rest.
//! - `service_prepare.rs`:
//!   the answers service prepare holds.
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

/// The number of threads the pack writer starts for a window of blobs.
pub mod commit_objects_pack_workers;

/// The blobs of one pack deflated across the machine's threads,
/// one bounded window at a time.
pub(crate) mod commit_objects_pack_deflate;

/// The one pack file a commit's staged worktree bytes are written into,
/// and its index,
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

/// The assume-unchanged marks an explicit-path preparation writes on the private index's base-equal entries,
/// so neither Git nor the staleness walk looks at a file the commit does not name.
pub mod commit_index_unchanged_marks;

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

/// What a preparation reads once before it stages anything:
/// the layout,
/// the selection,
/// the capture,
/// the scratch directory,
/// and the two index files.
pub mod service_prepare_what_it_reads;

/// The commit's own index,
/// from the change a retry captured or from the working copy the command line selects.
pub mod service_prepare_the_commit_index;

/// The shape every ending of a preparation shares,
/// and the conclusion state a retry is compared against.
pub mod service_prepare_the_ready_shape;

/// The policies a preparation runs over the commit's own index.
pub mod service_prepare_the_policies;

/// The repository's one functions index read at its place.
pub mod copied_function_index_file;

/// Checking one indexed place in the committer's tree and wording one note.
pub mod copied_function_verification;

/// The note lines a commit earns for bringing copied functions.
pub mod copied_function_notes;

pub mod service_prepare;

/// The findings a preparation ends with when the selection the command line makes cannot be committed.
pub mod service_prepare_selection_refusals;

/// The staging start that puts every unmerged file's working copy into the commit's own index.
pub mod service_prepare_unmerged_staging;

/// The staging step of a preparation,
/// for a control that asks it directly.
#[cfg(test)]
pub mod service_prepare_exclude_or_stop_for_test;

/// The file a typed message is kept in when the commit it belonged to cannot be made.
pub mod service_commit_saved_message;

/// The two Git steps a service preparation starts itself,
/// with the face a task of the runtime asks.
pub mod service_prepare_own_git_steps;

/// The smaller steps of a service preparation.
pub mod service_prepare_changes_config_and_pathspec_steps;

/// The exact path names an explicit-path selection asked this commit to record.
pub mod named_paths_of_selection;

/// The arguments of a commit Git built,
/// rewritten so that the message the person already typed is used as it is and no editor opens.
pub mod service_commit_args_fixed_message;

/// Whether a `commit` command line opens an editor.
pub mod service_commit_args_editor_opening;

/// The command line a commit is built again with once its editor has run and the branch moved.
pub mod service_commit_line_reissued;

/// The values one commit command carries from the first attempt of its loop to the last.
pub mod service_commit_attempt_values;

/// What a commit does when the service answers that the branch moved under it.
pub mod service_commit_after_a_moved_branch;

/// Which end of a commit's scratch tree a submitted request leaves it to.
pub mod service_commit_tree_ownership;

/// Whether the request the embedded route would send fits the one line the service reads.
pub mod service_commit_fitting_request;

/// The request one attempt of a commit sends:
/// the amended commit landing as a new one,
/// the commit Git builds,
/// or the commit the service builds from captured changes.
pub mod service_commit_request_of;

/// The capture order of every shared path of a replay,
/// from one walk over the history.
pub mod service_replay_capture_order;

/// The word-level second pass over the files a line merge could not settle.
pub mod service_replay_the_word_pass;

/// The tree the captured change makes,
/// the merge of it onto the branch as it is now,
/// and the commit that landed first on a path that still conflicts.
pub mod service_replay_the_merge_onto_the_branch;

/// The retry of a commit the service sent back:
/// the captured change merged onto the branch,
/// never prepared again from the worktree.
pub mod service_replay;

/// The small text steps of the replay of captured changes.
pub mod service_replay_line_text;

/// The refusal of a conclusion whose operation another command ended while the commit was prepared.
pub mod service_replay_conclusion;

/// The commits real Git builds for the service:
/// an editor,
/// a signature,
/// and what the service does not embed.
pub mod service_native;

/// How long a commit whose branch moved under its build is built again,
/// and the line that says so.
pub mod service_commit_rebuild_ceiling;

/// The submission of a prepared commit whose waiting notices are written away from the thread that waits.
pub mod service_commit_waiting_notices;

/// The first thing a commit does about the service:
/// start the server itself when nothing answers,
/// and say why when it does not come up.
pub mod service_commit_starts_the_server;

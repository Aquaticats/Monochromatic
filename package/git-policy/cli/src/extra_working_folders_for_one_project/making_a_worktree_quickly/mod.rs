//! The rungs that make a new worktree: snapshot, clone, slow route, trash handling.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `idle_io_priority.rs`:
//!   running one stretch of storage work at the lowest I/O priority Linux offers.
//! - `ladder_step_ceilings.rs`:
//!   which of the ladder's own Git steps has a ceiling,
//!   and which number that ceiling is.
//! - `worktree_audit.rs`:
//!   the facts one audit line of a removed worktree carries.
//! - `worktree_branch_reflog.rs`:
//!   the commits a branch's own reflog says it moved between,
//!   which is what says whether a branch a merge brought in holds work of its own.
//! - `worktree_change_a_rung_cannot_serve.rs`:
//!   one path the target tree of an add changes,
//!   and why a cheap rung cannot serve it.
//! - `worktree_clone_block_cloning.rs`:
//!   the pool's block-cloning switch and what the clone rung does when it reads off.
//! - `worktree_clone_conversion_git_reads.rs`:
//!   how the conversion fence makes one Git run,
//!   and the two runs that read the blob sizes it decides with.
//! - `worktree_clone_conversion_rules.rs`:
//!   git's conversion rules for one path,
//!   read from its attributes and `core.autocrlf`/`core.eol`,
//!   as the decision whether a clone may carry the file.
//! - `worktree_clone_conversion_size_read_deadline.rs`:
//!   the join's shipped deadline,
//!   and the control that shortens it for one thread.
//! - `worktree_clone_conversion_size_read_free.rs`:
//!   the answered map of a size read an add will not use,
//!   and the thread that frees it,
//!   with the control seams that show where the free happened.
//! - `worktree_clone_domain.rs`:
//!   the clone domain of a reflink:
//!   whether two paths share data blocks,
//!   and why they do not.
//! - `worktree_clone_index.rs`:
//!   the install of the rung's index:
//!   the stat fields the clones recorded,
//!   and none for the paths the conversion fence leaves to Git.
//! - `worktree_clone_partial_index.rs`:
//!   the new worktree's index built from the tree of its `HEAD`,
//!   with the stat fields of the files the clones made.
//! - `worktree_completion_file_inspection.rs`:
//!   the descriptor-bound look at one added path's worktree copy.
//! - `worktree_completion.rs`:
//!   bringing added paths' worktree copies to their landed bytes.
//! - `worktree_finish_commands.rs`:
//!   the commands a message prints to finish or remove a worktree an interrupted `git worktree add` left.
//! - `worktree_kept_notices.rs`:
//!   the record of a worktree a removal kept,
//!   which the next command of the repository shows once.
//! - `worktree_operands.rs`:
//!   the operands of one `git worktree` subcommand,
//!   read the way Git's own option parser leaves them.
//! - `worktree_clone_conversion_decline.rs`:
//!   how many tracked paths a rule converts,
//!   and the share past which the rung declines to write them.
//! - `worktree_clone_partial_split.rs`:
//!   which tracked paths of a source with changes a clone may take,
//!   and which Git writes.
//! - `worktree_clone_paths.rs`:
//!   the clone rung's files in dependency order,
//!   the entry point last:
//!   one indexed path's names and the destination directories a run holds (`worktree_clone_paths`),
//!   one tracked entry and its clone (`worktree_clone_entry`),
//!   one run of entries on this thread (`worktree_clone_entries`),
//!   the slices of the blocking pool (`worktree_clone_slices`),
//!   the index install (`worktree_clone_index`),
//!   and the rung itself,
//!   whose module doc names each of them.
//! - `worktree_process_inside_answers.rs`:
//!   the answers one read of a process gives,
//!   and the words a person reads about the process that keeps a worktree.
//! - `worktree_process_inside.rs`:
//!   whether any process is working inside a folder,
//!   which keeps a landed worktree.
//! - `worktree_landed_registrations.rs`:
//!   the linked worktrees a repository registers,
//!   with the branch each one has checked out.
//! - `worktree_move_source.rs`:
//!   the worktree a `git worktree move` renames,
//!   resolved the way Git resolves that operand.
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
//! - `worktree_clone_entry.rs`:
//!   one tracked entry of the frozen index,
//!   made in the destination with the checks that prove the source did not move.
//! - `worktree_clone_entries.rs`:
//!   one run of those entries on this thread:
//!   what it created,
//!   what it recorded for the index,
//!   and why it stopped.
//! - `worktree_clone_partial_staged.rs`:
//!   the live listing of the paths the source staged,
//!   and the refusal of a staged path among the clones.
//! - `worktree_clone_slices.rs`:
//!   those entries cut into slices:
//!   contiguous runs,
//!   one job of the blocking pool each,
//!   and the worker count the host's budget allows.
//! - `worktree_clone.rs`:
//!   the clone rung itself:
//!   tracked files cloned into the new worktree,
//!   the source's index installed with fresh stat fields.
//! - `worktree_ladder_target_conversion_agreement.rs`:
//!   the checks that the new worktree converts files the way the source does:
//!   its conversion settings in the order the configuration gives them,
//!   its `.gitattributes` files against the source's,
//!   and every filter an attribute selects or the configuration extends.
//! - `worktree_ladder_target.rs`:
//!   what both filling rungs read from Git's `--no-checkout` result,
//!   and the one step that applies the tree difference.
//! - `worktree_clone_conversion_fence_attributes.rs`:
//!   the attributes a decision reads:
//!   which attributes file above a tracked path is untracked,
//!   what Git answers for each tracked path,
//!   and the half of the fence they decide before anything is copied.
//! - `worktree_clone_conversion_fence_write.rs`:
//!   the one Git run that writes the paths the fence leaves to Git.
//! - `worktree_clone_conversion_fence.rs`:
//!   the fence over a clone rung's bytes:
//!   which paths the clones may carry,
//!   and which paths Git must write.
//! - `worktree_clone_conversion_fence_measurement_routes.rs`:
//!   the measurement-only shapes of that fence:
//!   option C,
//!   option D,
//!   and the switch that picks one of them.
//! - `worktree_clone_conversion_beside_the_clone.rs`:
//!   the same fence beside the clone:
//!   its reads on a thread of their own while the tracked files are copied,
//!   and the seed the index is installed from once both have answered.
//! - `worktree_clone_conversion_size_read_answer.rs`:
//!   the answer a size read sends and the value one add holds while it runs,
//!   with the join within its deadline and the abandon that ends its Git child.
//! - `worktree_clone_conversion_size_read_seams.rs`:
//!   the seams a control arms to hold a read before its Git run,
//!   to hold it after its child ended,
//!   and to make its thread die before it answers.
//! - `worktree_clone_conversion_size_read_git_read.rs`:
//!   the early read's one `git ls-tree` run,
//!   the variable that keeps a partial clone from fetching,
//!   and the parse of the sizes it prints.
//! - `worktree_clone_conversion_size_read_start.rs`:
//!   the start of that read beside the add's source check,
//!   the thread that carries it,
//!   and the answer it sends once.
//! - `worktree_clone_conversion_size_read.rs`:
//!   the fence's one `git ls-tree` size read:
//!   the task a rung-1 add can start before its source check,
//!   and the join at the fence.
//! - `worktree_clone_partial_tracked.rs`:
//!   the source's index and the tree of its `HEAD`,
//!   the paths Git writes,
//!   and the stat fields the new index records.
//! - `worktree_clone_rung_limits.rs`:
//!   the provisional limits that send an add to Git's own checkout:
//!   a whole-tree size threshold where the source's filesystem has one,
//!   a mean file size edge,
//!   and a changed-file cut,
//!   each with the measurement it rests on.
//! - `worktree_clone_partial.rs`:
//!   the clone rung for a source with uncommitted changes:
//!   the paths the proof settles cloned,
//!   the index built from the tree,
//!   and the rest written by Git.
//! - `worktree_dirty_restore_left_out.rs`:
//!   the line that tells the person a snapshot of a checkout with changes left the changes out,
//!   and the journal record of what the add did with a dirty checkout.
//! - `worktree_dirty_restore_stage_git_questions.rs`:
//!   the questions the restore asks of the stage:
//!   the words of each Git run there,
//!   and the ignored paths the stage holds.
//! - `worktree_dirty_restore_proof.rs`:
//!   the proof that the stage equals what Git's checkout of the target commit makes.
//! - `worktree_dirty_restore.rs`:
//!   the restore of a snapshot of a main checkout with uncommitted changes,
//!   the files the reset cannot see,
//!   and the changes it leaves out.
//! - `worktree_ladder_finish_binding.rs`:
//!   the binding of an add to the directories Git made for it,
//!   and the claim on the stage name that a rung took or gives back.
//! - `worktree_ladder_finish_git_checkout.rs`:
//!   Git's own checkout in the bound worktree when a rung cannot finish the add,
//!   and the report of an add that could not be completed.
//! - `worktree_ladder_finish_clones.rs`:
//!   the answers worktree ladder finish clones holds.
//! - `worktree_ladder_target_tree_skip.rs`:
//!   the one read that lets a fast rung step aside when the tree the add names changes a path the fence must have Git
//!   write.
//! - `worktree_landed_removal_records.rs`:
//!   what one landed sweep is asked with and answers with:
//!   where it looks,
//!   each worktree it removed,
//!   left,
//!   finished or handed to the commit service,
//!   and everything one sweep did.
//! - `worktree_landed_removal_landed_branches.rs`:
//!   which branches the merge that just ran landed,
//!   and which of them hold a commit of their own.
//! - `worktree_slow_route_words.rs`:
//!   the words one slow-route sentence is made of:
//!   the value a person reads,
//!   the two leads,
//!   how the source is called,
//!   and where the line goes.
//! - `worktree_slow_route_unclean.rs`:
//!   the sentence for a source that cannot be shown unchanged,
//!   chosen by the kind of the refusal and Git's own status.
//! - `worktree_slow_route.rs`:
//!   the plain sentence that says why an add was not made as a snapshot,
//!   and where it goes.
//! - `worktree_snapshot_index_step.rs`:
//!   the index step of the snapshot rung:
//!   prove the copy against the source's index,
//!   settle an entry by content where the stat data cannot vouch for it,
//!   and keep the snapshot's own index when the source changed under the copy.
//! - `worktree_landed_removal_last_look.rs`:
//!   what a removal deletes beside the files Git keeps,
//!   and the sweep's last look that asks it again inside the removal.
//! - `worktree_landed_removal_one_candidate.rs`:
//!   one candidate of a landed sweep:
//!   the conditions it must meet,
//!   the fast destroy or the hand over to the commit service,
//!   and what the attempt came to.
//! - `worktree_landed_removal.rs`:
//!   the removal of every wrapper-made worktree whose branch a merge landed,
//!   which the commit service performs:
//!   the candidates this merge landed and the walk over them.
//! - `worktree_landed_sweep_notice.rs`:
//!   the words one landed sweep prints.
//! - `worktree_landed_after_a_merge.rs`:
//!   the commit and the branch one merge stood between,
//!   and the sweep of the worktrees whose branches it landed.
//! - `worktree_trash_entries.rs`:
//!   the removal of the entries a snapshot's leave-out moved into its trash,
//!   side by side.
//! - `worktree_trash_dispose_the_reason_a_trash_stays.rs`:
//!   the reason a trash the emptying leaves gives for every step it would not take,
//!   which every step and the service's own line are worded from.
//! - `worktree_trash_dispose_the_worktree_is_the_recorded_one.rs`:
//!   the checks that the worktree's `.git` file points into the directory the record was read from,
//!   before anything below it is opened.
//! - `worktree_trash_dispose_the_trash_held_open.rs`:
//!   the directories one emptying holds open from the worktree down to the trash,
//!   and the proof that the trash is the directory the snapshot made.
//! - `worktree_trash_dispose_after_the_entries.rs`:
//!   what the emptying does once a trash's entries are gone:
//!   the manifest the wrapper wrote inside it,
//!   the trash directory itself,
//!   and the parent above it.
//! - `worktree_trash_dispose.rs`:
//!   emptying a snapshot's trash:
//!   the two faces the commit service and an awaiting caller use,
//!   the request both of them make of the entries' removal,
//!   and the re-exports every caller names the moved parts by.
//! - `worktree_trash_dispose_awaiting.rs`:
//!   the service's handler for a trash work item,
//!   awaited by a caller that is itself a task of the runtime.
//! - `worktree_trash_unaccounted.rs`:
//!   what every later command in a worktree says about the trash left there:
//!   which directory nothing will empty,
//!   which trash it records again,
//!   and the wake that tells the service so.
//! - `worktree_ladder_finish_trash_record.rs`:
//!   the record of the trash a snapshot's leave-out made,
//!   written before the rung that published the worktree returns.
//! - `worktree_kept_folders.rs`:
//!   the folder a taken worktree folder is kept in when the name it came from is taken,
//!   and the cleanup that must leave it alone.
//! - `worktree_ladder_run_rung_and_refusal.rs`:
//!   the rung the ladder chose before real Git ran,
//!   and the log line and abandoned read every refused rung leaves.
//! - `worktree_ladder_run_choose.rs`:
//!   the choice of rung for one invocation,
//!   every check made before real Git runs.
//! - `worktree_ladder_run.rs`:
//!   the ladder's choice of rung before real Git runs.
//! - `worktree_ladder.rs`:
//!   the cheap-worktree ladder around one `git worktree add`:
//!   what runs before real Git and after it.
//! - `worktree_snapshot_placeholders_entries.rs`:
//!   one entry of a folder that holds worktrees,
//!   and the two moments a control may change the snapshot at.
//! - `worktree_snapshot_placeholders_hand_over.rs`:
//!   the trash a whole worktree folder goes into,
//!   the fresh empty folder that takes its place,
//!   and the folder kept beside the trash.
//! - `worktree_snapshot_placeholders.rs`:
//!   the empty folders a snapshot holds where its source holds a nested subvolume it did not carry,
//!   found below the folders that hold worktrees and removed as empty directories.
//! - `worktree_trash.rs`:
//!   setting aside what a snapshot of the main checkout leaves out,
//!   and having the commit service empty it.
//! - `worktree_snapshot_stubs.rs`:
//!   the stubs a snapshot holds for what must not be carried:
//!   the empty directories nested worktrees leave,
//!   and the worktree's own `.git` pointer.
//! - `worktree_snapshot_place.rs`:
//!   the swap of a finished snapshot with the destination,
//!   and the settling of what the exchange displaced.
//! - `worktree_snapshot.rs`:
//!   the snapshot rung's mechanics:
//!   snapshot to a stage name,
//!   make it a worktree,
//!   swap it into place.
//! - `worktree_ladder_finish_snapshot.rs`:
//!   the snapshot rung after real Git returned:
//!   the snapshot and the swap into place,
//!   and the fall back to Git's checkout.
//! - `worktree_ladder_finish.rs`:
//!   the ladder's steps after real Git returned:
//!   the clone rung and the claim each rung takes or gives back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // making_a_worktree_quickly/index.ts: one `export * from './file'` per module below.
//! ```
/// The folder a taken worktree folder is kept in when the name it came from is taken,
/// and the cleanup that must leave it alone.
pub mod worktree_kept_folders;

/// Bringing added paths' worktree copies to their landed bytes.
pub mod worktree_completion;

/// The descriptor-bound look at one added path's worktree copy.
pub mod worktree_completion_file_inspection;

/// The empty subvolume made at the destination of a `git worktree add` before Git runs,
/// and its cleanup.
#[cfg(target_os = "linux")]
pub mod worktree_subvolume;

/// The operands of one `git worktree` subcommand,
/// read the way Git's own option parser leaves them.
#[cfg(unix)]
pub mod worktree_operands;

/// The worktree a `git worktree move` renames,
/// resolved the way Git resolves that operand.
#[cfg(unix)]
pub mod worktree_move_source;

/// The record of a worktree a removal kept,
/// which the next command of the repository shows once.
pub mod worktree_kept_notices;

/// Fixtures shared by the controls of the cheap-worktree ladder.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod worktree_ladder_test_support;

/// The clone domain of a reflink:
/// whether two paths share data blocks,
/// and why they do not.
#[cfg(target_os = "linux")]
pub mod worktree_clone_domain;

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

/// The stubs a snapshot holds for what must not be carried:
/// the empty directories nested worktrees leave,
/// and the worktree's own `.git` pointer.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_stubs;

/// The swap of a finished snapshot with the destination,
/// and the settling of what the exchange displaced.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_place;

/// The snapshot rung's mechanics:
/// snapshot to a stage name,
/// make it a worktree,
/// swap it into place.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot;

/// The index step of the snapshot rung:
/// prove the copy against the source's index,
/// settle an entry by content where the stat data cannot vouch for it,
/// and keep the
///  snapshot's own index when the source changed under the copy.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_index_step;

/// One entry of a folder that holds worktrees,
/// and the two moments a control may change the snapshot at.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_placeholders_entries;

/// The trash a whole worktree folder goes into,
/// the fresh empty folder that takes its place,
/// and the folder kept beside the trash.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_placeholders_hand_over;

/// The empty folders a snapshot holds where its source holds a nested subvolume it did not carry,
/// found below the folders that
///  hold worktrees and removed as empty directories.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_placeholders;

/// The clone rung's files in dependency order,
/// the entry point last:
/// one indexed path's names and the destination directories a run holds
/// (`worktree_clone_paths`),
/// one tracked entry and its clone (`worktree_clone_entry`),
/// one run of entries on this thread (`worktree_clone_entries`),
/// the slices of the blocking pool (`worktree_clone_slices`),
/// the index install (`worktree_clone_index`),
/// and the rung itself,
/// whose module doc names each of them.
#[cfg(target_os = "linux")]
pub mod worktree_clone_paths;

/// One tracked entry of the frozen index,
/// made in the destination with the checks that prove the source did not move.
#[cfg(target_os = "linux")]
pub mod worktree_clone_entry;

/// One run of those entries on this thread:
/// what it created,
/// what it recorded for the index,
///  and why it stopped.
#[cfg(target_os = "linux")]
pub mod worktree_clone_entries;

/// Those entries cut into slices:
/// contiguous runs,
/// one job of the blocking pool each,
///  and the worker count the host's budget allows.
#[cfg(target_os = "linux")]
pub mod worktree_clone_slices;

/// The install of the rung's index:
/// the stat fields the clones recorded,
/// and none for the paths the conversion fence leaves to Git.
#[cfg(target_os = "linux")]
pub mod worktree_clone_index;

/// The clone rung itself:
/// tracked files cloned into the new worktree,
/// the source's index installed with fresh stat fields.
#[cfg(target_os = "linux")]
pub mod worktree_clone;

/// The clone rung for a source with uncommitted changes:
/// the paths the proof settles cloned,
/// the index built from the tree,
/// and the rest written by Git.
#[cfg(target_os = "linux")]
pub mod worktree_clone_partial;

/// Which tracked paths of a source with changes a clone may take,
/// and which Git writes.
#[cfg(target_os = "linux")]
pub mod worktree_clone_partial_split;

/// The new worktree's index built from the tree of its `HEAD`,
/// with the stat fields of the files the clones made.
#[cfg(target_os = "linux")]
pub mod worktree_clone_partial_index;

/// The source's index and the tree of its `HEAD`,
/// the paths Git writes,
/// and the stat fields the new index records.
#[cfg(target_os = "linux")]
pub mod worktree_clone_partial_tracked;

/// The live listing of the paths the source staged,
/// and the refusal of a staged path among the clones.
#[cfg(target_os = "linux")]
pub mod worktree_clone_partial_staged;

/// The provisional limits that send an add to Git's own checkout:
/// a whole-tree size threshold where the source's filesystem has one,
/// a mean file size edge,
/// and a changed-file cut,
/// each with the measurement it rests on.
#[cfg(target_os = "linux")]
pub mod worktree_clone_rung_limits;

/// Git's conversion rules for one path,
/// read from its attributes and `core.autocrlf`/`core.eol`,
/// as the decision whether a clone may carry the file.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_rules;

/// How many tracked paths a rule converts,
/// and the share past which the rung declines to write them.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_decline;

/// One path the target tree of an add changes,
/// and why a cheap rung cannot serve it.
#[cfg(target_os = "linux")]
pub mod worktree_change_a_rung_cannot_serve;

/// The attributes a decision reads:
/// which attributes file above a tracked path is untracked,
/// what Git answers for each tracked path,
/// and the half of the fence they decide before anything is copied.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_fence_attributes;

/// The fence over a clone rung's bytes:
/// which paths the clones may carry,
/// and which paths Git must write.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_fence;

/// The one Git run that writes the paths the fence leaves to Git.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_fence_write;

/// The measurement-only shapes of that fence:
/// option C,
/// option D,
/// and the switch that picks one of them.
#[cfg(all(target_os = "linux", feature = "measurement-routes"))]
pub mod worktree_clone_conversion_fence_measurement_routes;

/// The same fence beside the clone:
/// its reads on a thread of their own while the tracked files are copied,
/// and the seed the index is installed from once both have answered.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_beside_the_clone;

/// How the conversion fence makes one Git run,
/// and the two runs that read the blob sizes it decides with.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_git_reads;

/// The fence's one `git ls-tree` size read:
/// the task a rung-1 add can start before its source check,
/// and the join at the fence.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_size_read;

/// The answer a size read sends and the value one add holds while it runs,
/// with the join within its deadline and the abandon that ends its Git child.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_size_read_answer;

/// The seams a control arms to hold a read before its Git run,
/// to hold it after its child ended,
/// and to make its thread die before it answers.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_size_read_seams;

/// The early read's one `git ls-tree` run,
/// the variable that keeps a partial clone from fetching,
/// and the parse of the sizes it prints.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_size_read_git_read;

/// The start of that read beside the add's source check,
/// the thread that carries it,
/// and the answer it sends once.
#[cfg(target_os = "linux")]
pub mod worktree_clone_conversion_size_read_start;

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

/// Which of the ladder's own Git steps has a ceiling,
/// and which number that ceiling is.
#[cfg(target_os = "linux")]
pub mod ladder_step_ceilings;

/// The rung the ladder chose before real Git ran,
/// and the log line and abandoned read every refused rung leaves.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_run_rung_and_refusal;

/// The choice of rung for one invocation,
/// every check made before real Git runs.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_run_choose;

/// The ladder's choice of rung before real Git runs.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_run;

/// The one read that lets a fast rung step aside when the tree the add names changes a path the fence must have Git write.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_target_tree_skip;

/// The words one slow-route sentence is made of:
/// the value a person reads,
/// the two leads,
/// how the source is called,
/// and where the line goes.
#[cfg(target_os = "linux")]
pub mod worktree_slow_route_words;

/// The sentence for a source that cannot be shown unchanged,
/// chosen by the kind of the refusal and Git's own status.
#[cfg(target_os = "linux")]
pub mod worktree_slow_route_unclean;

/// The plain sentence that says why an add was not made as a snapshot,
/// and where it goes.
#[cfg(target_os = "linux")]
pub mod worktree_slow_route;

/// The binding of an add to the directories Git made for it,
/// and the claim on the stage name that a rung took or gives back.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_finish_binding;

/// Git's own checkout in the bound worktree when a rung cannot finish the add,
/// and the report of an add that could not be completed.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_finish_git_checkout;

/// The snapshot rung after real Git returned:
/// the snapshot and the swap into place,
/// and the fall back to Git's checkout.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_finish_snapshot;

/// The ladder's steps after real Git returned:
/// the clone rung and the claim each rung takes or gives back.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_finish;

/// The record of the trash a snapshot's leave-out made,
/// written before the rung that published the worktree returns.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_finish_trash_record;

/// The line a snapshot of a checkout with changes leaves,
/// and the journal record of what the add did with a dirty checkout.
#[cfg(target_os = "linux")]
pub mod worktree_dirty_restore_left_out;

/// The questions the restore asks of the stage.
#[cfg(target_os = "linux")]
pub mod worktree_dirty_restore_stage_git_questions;

/// The proof that the stage equals what Git's checkout of the target commit makes.
#[cfg(target_os = "linux")]
pub mod worktree_dirty_restore_proof;

/// The restore of a snapshot of a main checkout with uncommitted changes,
/// the files the reset cannot see,
/// and the changes it leaves out.
#[cfg(target_os = "linux")]
pub mod worktree_dirty_restore;

/// The facts one audit line of a removed worktree carries.
pub mod worktree_audit;

/// The cheap-worktree ladder around one `git worktree add`:
/// what runs before real Git and after it.
#[cfg(unix)]
pub mod worktree_ladder;

/// The commands a message prints to finish or remove a worktree an interrupted `git worktree add` left.
#[cfg(target_os = "linux")]
pub mod worktree_finish_commands;

/// Setting aside what a snapshot of the main checkout leaves out,
/// and having the commit service empty it.
#[cfg(target_os = "linux")]
pub mod worktree_trash;

/// Running one stretch of storage work at the lowest I/O priority Linux offers.
#[cfg(target_os = "linux")]
pub mod idle_io_priority;

/// The reason a trash the emptying leaves gives for every step it would not take,
/// which every step and the service's own line are worded from.
#[cfg(target_os = "linux")]
pub mod worktree_trash_dispose_the_reason_a_trash_stays;

/// The checks that the worktree whose trash is about to be emptied is the one
/// whose administrative directory the record names.
#[cfg(target_os = "linux")]
pub mod worktree_trash_dispose_the_worktree_is_the_recorded_one;

/// The directories one emptying holds open from the worktree down to the trash,
/// and the proof that the trash is the directory the snapshot made.
#[cfg(target_os = "linux")]
pub mod worktree_trash_dispose_the_trash_held_open;

/// What the emptying does once a trash's entries are gone:
/// the manifest the wrapper wrote inside it,
/// the trash directory itself,
/// and the parent above it.
#[cfg(target_os = "linux")]
pub mod worktree_trash_dispose_after_the_entries;

/// Emptying a snapshot's trash:
/// the two faces the commit service and an awaiting caller use,
/// the request both of them make of the entries' removal,
/// and the re-exports every caller names the moved parts by.
#[cfg(target_os = "linux")]
pub mod worktree_trash_dispose;

/// The service's handler for a trash work item,
/// awaited by a caller that is itself a task of the runtime.
pub mod worktree_trash_dispose_awaiting;

/// The removal of the entries a snapshot's leave-out moved into its trash,
/// side by side.
#[cfg(target_os = "linux")]
pub mod worktree_trash_entries;

/// What every later command in a worktree says about the trash left there:
///  which directory nothing will empty,
///  which trash it records again,
///  and the wake that tells the service so.
pub mod worktree_trash_unaccounted;

/// The commits a branch's own reflog says it moved between,
/// which is what says whether a branch a merge brought in holds work of its own.
pub mod worktree_branch_reflog;

/// The commit and the branch one merge stood between,
/// and the sweep of the worktrees whose branches it landed.
pub mod worktree_landed_after_a_merge;

/// The linked worktrees a repository registers,
/// with the branch each one has checked out.
pub mod worktree_landed_registrations;

/// What one landed sweep is asked with and answers with,
/// and everything one sweep did.
pub mod worktree_landed_removal_records;

/// Which branches the merge that just ran landed,
/// and which of them hold a commit of their own.
pub mod worktree_landed_removal_landed_branches;

/// One candidate of a landed sweep:
/// the conditions it must meet,
/// the fast destroy or the hand over to the commit service,
/// and what the attempt came to.
pub mod worktree_landed_removal_one_candidate;

/// The removal of every wrapper-made worktree whose branch a merge landed,
/// which the commit service performs:
/// the candidates this merge landed and the walk over them.
pub mod worktree_landed_removal;

/// The words one landed sweep prints.
pub mod worktree_landed_sweep_notice;

/// Whether any process is working inside a folder,
/// which keeps a landed worktree.
/// The answers one read of a process gives,
/// and the words a person reads about the process that keeps a worktree.
pub mod worktree_process_inside_answers;

pub mod worktree_process_inside;

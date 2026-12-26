//! The rungs that make a new worktree:
//! snapshot,
//! clone,
//! slow route,
//! trash handling.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `idle_io_priority.rs`:
//!   running one stretch of storage work at the lowest I/O priority Linux offers.
//! - `ladder_step_ceilings.rs`:
//!   which of the ladder's own Git steps has a ceiling,
//!   and which number that ceiling is.
//! - `worktree_change_a_rung_cannot_serve.rs`:
//!   one path the target tree of an add changes,
//!   and why a cheap rung cannot serve it.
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
//! - `worktree_clone_index.rs`:
//!   the install of the rung's index:
//!   the stat fields the clones recorded,
//!   and none for the paths the conversion fence leaves to Git.
//! - `worktree_clone_partial_index.rs`:
//!   the new worktree's index built from the tree of its `HEAD`,
//!   with the stat fields of the files the clones made.
//! - `worktree_completion_file_inspection.rs`:
//!   the descriptor-bound look at one added path's worktree copy.
//! - `worktree_completion_winning_tree.rs`:
//!   the tree entries and blob bytes of the winning commit a retried completion lands on.
//! - `worktree_completion_replacement_state.rs`:
//!   what a destination carries that its replacement keeps,
//!   and the checks of the file the exchange displaced.
//! - `worktree_completion_replacement.rs`:
//!   the replacement steps of one prepared worktree copy.
//! - `worktree_completion.rs`:
//!   bringing added paths' worktree copies to their landed bytes.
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
//! - `worktree_move_source.rs`:
//!   the worktree a `git worktree move` renames,
//!   resolved the way Git resolves that operand.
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
//! - `worktree_landed_sweep_record.rs`:
//!   the durable record a merge writes for the landed sweep the commit service runs.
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
//! - `worktree_landed_removal_last_look.rs`:
//!   what a removal deletes beside the files Git keeps,
//!   and the sweep's last look that asks it again inside the removal.
//! - `worktree_landed_removal_one_candidate.rs`:
//!   one candidate of a landed sweep:
//!   the conditions it must meet,
//!   the fast destroy or the hand over to the commit service,
//!   and what the attempt came to.
//! - `worktree_landed_removal_examined_outcome.rs`:
//!   what one examined worktree came to,
//!   put into the sweep's answer,
//!   and the retry record remembered or forgotten by that answer.
//! - `worktree_landed_removal_where_it_landed.rs`:
//!   which branch a candidate's work landed on,
//!   whose checkout its ignored files are compared with.
//! - `worktree_landed_removal_remembered_worktrees.rs`:
//!   the kept landed worktrees a later sweep remembers,
//!   examined again after proving the same worktree and branch still stand.
//! - `worktree_landed_removal.rs`:
//!   the removal of every wrapper-made worktree whose branch a merge landed,
//!   which the commit service performs:
//!   the walk over the candidates this merge landed.
//! - `worktree_landed_removal_entry.rs`:
//!   the two ways a landed sweep begins:
//!   after the merge and from its durable record.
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
//! - `worktree_ladder_run_choose_fences.rs`:
//!   the named fence answers the rung choice hands to the target-tree skip check.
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
//! - `worktree_leave_out_list_format.rs`:
//!   the bytes of a kept leave-out list:
//!   its header,
//!   entries and checksum.
//! - `worktree_leave_out_kept_list.rs`:
//!   the list of folders a full walk found to leave out,
//!   written beside its slot's record.
//! - `worktree_changed_since_the_kept_list.rs`:
//!   what changed between two snapshots,
//!   as paths,
//!   kinds and folder modes.
//! - `worktree_leave_out_changes_reconciler.rs`:
//!   the reconciliation state and the folder operations that turn a kept list into left-outs.
//! - `worktree_leave_out_changes_validation.rs`:
//!   the checks on a kept list and the changes since its snapshot before anything is reconciled.
//! - `worktree_leave_outs_from_kept_list_and_changes.rs`:
//!   the folders a new worktree leaves out from a kept list and what changed since.
//! - `worktree_leave_out_pool_types.rs`:
//!   the pool difference's range records,
//!   object facts and answers.
//! - `worktree_leave_out_pool_change_records.rs`:
//!   turning the pool's difference records into changed paths and the point where the walk is cheaper.
//! - `worktree_leave_out_pool_changes.rs`:
//!   the pool's difference requests through the device and the share of a walk's time an add may spend asking.
//! - `worktree_leave_out_list_candidates.rs`:
//!   the kept-list files standing in the record folder,
//!   newest snapshot first.
//! - `worktree_leave_outs_follow_a_list.rs`:
//!   the shapes of the route that follows the newest usable kept list to this add's snapshot.
//! - `worktree_leave_outs_follow_a_list_route.rs`:
//!   following the newest usable kept list to this add's snapshot or answering the walk.
//! - `worktree_trash_leave_out_counts.rs`:
//!   what one walk for the leave-out counted.
//! - `worktree_trash_leave_out_walk.rs`:
//!   the walk that lists a snapshot's folders several at once and says what to set aside.
//! - `worktree_leave_out_list_notes.rs`:
//!   writing one add's kept list and noting the list route in the timing record.
//! - `worktree_leave_outs_live_pool.rs`:
//!   the live ZFS pool behind the kept-list route.
//! - `worktree_leave_outs_mounted_tree.rs`:
//!   the mounted clone as the reconciliation's tree.
//! - `worktree_trash_shared.rs`:
//!   the leave-out's counts,
//!   its snapshot note and the path checks its walk and leave-out share.
//! - `worktree_trash_copied_worktrees.rs`:
//!   bounded read-only checks before moving the copies in order.
//! - `worktree_trash_protected_paths.rs`:
//!   the paths of a snapshot the leave-out never moves and the nested worktrees it refuses over.
//! - `worktree_trash.rs`:
//!   setting aside what a snapshot of the main checkout leaves out,
//!   and having the commit service empty it.
//! - `worktree_snapshot_stubs.rs`:
//!   the stubs a snapshot holds for what must not be carried:
//!   the empty directories nested worktrees leave,
//!   and the worktree's own `.git` pointer.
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

/// What one walk for the leave-out counted.
#[cfg(target_os = "linux")]
pub mod worktree_trash_leave_out_counts;

/// The bytes of a kept leave-out list:
/// its header,
/// entries and checksum.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_list_format;

/// The folders a full walk leaves out,
/// kept for one snapshot with each folder's proof.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_kept_list;

/// What changed between two snapshots,
/// as paths,
/// kinds and folder modes.
#[cfg(target_os = "linux")]
pub mod worktree_changed_since_the_kept_list;

/// The reconciliation state and the folder operations that turn a kept list into left-outs.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_changes_reconciler;

/// The checks on a kept list and the changes since its snapshot.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_changes_validation;

/// The leave-outs a new add reads from a kept list and the changes since its snapshot,
/// or walk.
#[cfg(target_os = "linux")]
pub mod worktree_leave_outs_from_kept_list_and_changes;

/// The pool difference's range records,
/// object facts and answers.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_pool_types;

/// Turning the pool's difference records into changed paths.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_pool_change_records;

/// The pool's snapshot difference turned into changed paths,
/// and the point where the walk is cheaper.
#[cfg(target_os = "linux")]
pub mod worktree_leave_out_pool_changes;

/// The kept-list files standing in the record folder.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_leave_out_list_candidates;

/// The shapes of the route that follows the kept list an earlier add wrote beside its slot's record.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_leave_outs_follow_a_list;

/// Following the kept list an earlier add wrote beside its slot's record,
/// or answering the walk.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_leave_outs_follow_a_list_route;

/// Writing one add's kept list and noting the list route in the timing record.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_leave_out_list_notes;

/// The live pool behind the kept-list route.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_leave_outs_live_pool;

/// The mounted clone as the reconciliation's tree.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_leave_outs_mounted_tree;

/// Bringing added paths' worktree copies to their landed bytes.
pub mod worktree_completion;

/// The descriptor-bound look at one added path's worktree copy.
pub mod worktree_completion_file_inspection;

/// The tree entries and blob bytes of the winning commit a retried completion lands on.
pub(crate) mod worktree_completion_winning_tree;

/// What a destination carries that its replacement keeps,
/// and the checks of the file the exchange displaced.
pub(crate) mod worktree_completion_replacement_state;

/// The replacement steps of one prepared worktree copy.
pub(crate) mod worktree_completion_replacement;

/// The worktree a `git worktree move` renames,
/// resolved the way Git resolves that operand.
#[cfg(unix)]
pub mod worktree_move_source;

/// Fixtures shared by the controls of the cheap-worktree ladder.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod worktree_ladder_test_support;

/// The stubs a snapshot holds for what must not be carried:
/// the empty directories nested worktrees leave,
/// and the worktree's own `.git` pointer.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_stubs;

/// The snapshot rung's mechanics:
/// snapshot to a stage name,
/// make it a worktree,
/// swap it into place.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot;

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
/// found below the folders that hold worktrees and removed as empty directories.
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
/// The named fence answers the rung choice hands to the target-tree skip check.
#[cfg(target_os = "linux")]
pub mod worktree_ladder_run_choose_fences;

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

/// The cheap-worktree ladder around one `git worktree add`:
/// what runs before real Git and after it.
#[cfg(unix)]
pub mod worktree_ladder;

/// The walk that lists a snapshot's folders several at once and says what to set aside.
#[cfg(target_os = "linux")]
pub(crate) mod worktree_trash_leave_out_walk;

/// The leave-out's counts,
/// its snapshot note and the path checks its walk and leave-out share.
#[cfg(target_os = "linux")]
pub mod worktree_trash_shared;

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

/// The commit and the branch one merge stood between,
/// and the sweep of the worktrees whose branches it landed.
pub mod worktree_landed_after_a_merge;

/// What one landed sweep is asked with and answers with,
/// and everything one sweep did.
pub mod worktree_landed_removal_records;

/// The durable record a merge writes for the landed sweep the commit service runs.
pub mod worktree_landed_sweep_record;

/// Which branches the merge that just ran landed,
/// and which of them hold a commit of their own.
pub mod worktree_landed_removal_landed_branches;

/// One candidate of a landed sweep:
/// the conditions it must meet,
/// the fast destroy or the hand over to the commit service,
/// and what the attempt came to.
pub mod worktree_landed_removal_one_candidate;

/// What one examined worktree came to,
/// put into the sweep's answer,
/// and the retry record remembered or forgotten by that answer.
pub(crate) mod worktree_landed_removal_examined_outcome;

/// Which branch a candidate's work landed on,
/// when that is not the branch of the merge that is looking.
pub(crate) mod worktree_landed_removal_where_it_landed;

/// The kept landed worktrees a later sweep remembers,
/// examined again after proving the same worktree and branch still stand.
pub(crate) mod worktree_landed_removal_remembered_worktrees;

/// The removal of every wrapper-made worktree whose branch a merge landed,
/// which the commit service performs:
/// the walk over the candidates this merge landed.
pub mod worktree_landed_removal;

/// The two ways a landed-worktree sweep begins:
/// after the merge that just ran and from its durable record.
pub mod worktree_landed_removal_entry;

/// The words one landed sweep prints.
pub mod worktree_landed_sweep_notice;

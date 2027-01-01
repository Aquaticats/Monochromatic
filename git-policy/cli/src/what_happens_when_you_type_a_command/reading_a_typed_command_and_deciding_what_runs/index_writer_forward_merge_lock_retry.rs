//! What:
//!  Runs a native merge again when Git lost the index to a lock taken after the wrapper's wait,
//!  as long as the merge changed nothing and the bound given to the person has not passed.
//! Why:
//!  The wait for `index.lock` ends when the holder lets go,
//!  and another program can take the lock again before Git starts;
//! `git merge` then dies with `stash failed` or `Unable to create ... index.lock`.
//!  The merge changed nothing on that refusal,
//!  so waiting for the lock again and running it again within the same bound gives the person one outcome.
//!  A merge that changed something is shown at once and never run twice.
//!  The state compared is only what a merge itself writes before this refusal,
//!  read from Git 2.98.0's source:
//!
//! - `builtin/merge.c` `cmd_merge()` writes `ORIG_HEAD` with `refs_update_ref(... "updating ORIG_HEAD")` before it
//!   chooses the fast-forward or the strategy path.
//!   Every attempt writes it,
//!   so it cannot separate a merge that changed
//!   the checkout from one that did not.
//! - On the fast-forward path `cmd_merge()` calls `create_autostash_ref(the_repository, "MERGE_AUTOSTASH")` when
//!   autostash is on;
//!   `merge.c` `checkout_fast_forward()` calls `refresh_index()` and
//!   `repo_hold_locked_index(r, &lock_file, LOCK_REPORT_ON_ERROR)` before `unpack_trees()` and `write_locked_index()`,
//!   so a held lock returns before the index or a worktree file changes.
//! - On the strategy path `cmd_merge()` calls `create_autostash_ref()` and then `save_state()`.
//!   `save_state()` calls `repo_hold_locked_index(..., 0)` (non-fatal) and runs `git stash create`;
//!   `builtin/stash.c`
//!   `create_stash()` -> `do_create_stash()` calls `repo_refresh_and_write_index()` first,
//!   which dies on the held lock.
//!   `sequencer.c` `create_autostash_internal()` writes `MERGE_AUTOSTASH` only after its own `git stash create`
//!   succeeds,
//!   so an autostash holds that entry when a later lock failure happens.
//!   `try_merge_strategy()` also starts with `repo_refresh_and_write_index()` and dies `Unable to write index.` before
//!   the strategy changes anything;
//!   `write_merge_heads()`,
//!   `write_merge_state()` and `prepare_to_commit()` write
//!   `MERGE_HEAD`,
//!   `MERGE_MODE` and `MERGE_MSG` only after a strategy succeeded.
//! - After a strategy succeeded `finish_automerge()` calls `write_tree_trivial()`,
//!   which asks for the index lock once more in `cache-tree.c` `write_index_as_tree()`.
//!   It asks without `LOCK_DIE_ON_ERROR`,
//!   so a lock another program holds there stops nothing:
//!   the tree is computed and only the index's own cache of it stays unwritten.
//!   Git 2.56.1 and older die there with the merge's result staged and no `MERGE_HEAD`,
//!   and the rerun then calls the merge's own files local changes
//!   (GitHub run 52630554518).
//! - `refs/stash` is written only by `builtin/stash.c` `do_store_stash()` (`stash push` and `stash store`);
//!   `create_stash()` and `do_create_stash()` never store it,
//!   so a merge before an index lock refusal cannot write it,
//!   and it is shared by every worktree of the repository besides.
//!
//!  `MERGE_HEAD` and `MERGE_AUTOSTASH` are therefore the state;
//!  `HEAD`,
//!  the index and `refs/stash` can change under another program's landing and are not compared.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runMergeAfterLockWait(forward, location, wait, name, stderr);
//! ```

/// The landing location,
/// including the real index and Git directory.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::landing_location::LandingLocation;
/// How one real Git run ended.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::exit_code;
/// The forward and its ending.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::{
    CoordinatedForward,
    ForwardedRun,
};
/// The retry helpers the service hold already uses.
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_hold_retry::{
    ATTEMPTS,
    DIE_STATUS,
    LOCK_REFUSAL,
    run_once,
    run_plainly,
    showed,
};
/// The wait for any program's hold on the index lock.
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::{
    merge_lock_ceiling,
    wait_for_index_release_here,
    wait_for_index_release_within,
};
/// What came of a wait for the index lock.
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
/// The names the scratch places are made under.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// The notice interval for waits.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE;
/// The engine failure exit status.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Bounded reads that tell an absent file from one that cannot be read.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
/// The Git directory file limit for merge state.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::GIT_FILE_LIMIT;
/// A scratch file whose output is shown only when the attempt is final.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::scratch_file;
/// The phase markers reached around a native merge's refusal.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
/// Wait notice timing.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// Reading and rewinding the captured standard error.
use std::io::{
    Read,
    Seek,
    SeekFrom,
    Write,
};
/// Borrowed filesystem paths.
use std::path::Path;
/// The wait's start and bound.
use std::time::{
    Duration,
    Instant,
};

/// What Git prints when it cannot create the index lock because another program holds it.
const FILE_EXISTS_REFUSAL: &str = "File exists";

/// The autostash entry Git writes into the Git directory.
const MERGE_AUTOSTASH_FILE: &str = "MERGE_AUTOSTASH";

/// The merge head Git writes when a merge is left open.
const MERGE_HEAD_FILE: &str = "MERGE_HEAD";

/// What:
///  When the merge's wait began and the bound the person was told.
/// Why:
///  The wait before Git and the wait after a lost attempt share one bound,
///  so a lock that never goes ends when the person was told,
///  not a bound later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergeLockWait = { began: Instant; ceiling: Duration };
/// ```
pub(crate) struct MergeLockWait {
    /// When the wait for the index lock began.
    began: Instant,
    /// The whole bound the wait may take.
    ceiling: Duration,
}

/// What:
///  Wait for any program's hold on the index lock before native Git runs a merge,
///  remembering the bound the wait was given.
/// Why:
///  The retry after Git loses the lock uses the same bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wait = waitForTheMergeIndexLock(realIndex, name);
/// ```
pub(crate) fn wait_for_the_merge_index_lock(
    real_index: &Path,
    command: &str,
) -> MergeLockWait {
    let began: Instant = Instant::now();
    let ceiling: Duration = merge_lock_ceiling();
    let _waited: IndexWait = wait_for_index_release_here(real_index, command);
    return MergeLockWait {
        began,
        ceiling,
    };
}

/// What:
///  Run native Git for a merge,
/// again while it is refused only because the index lock exists and it changed nothing,
///  within the wait's bound,
/// and show only the final attempt's standard error.
/// Why:
///  A lock taken after the first wait ended must not make the person meet Git's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = runMergeAfterLockWait(forward, location, wait, 'merge', stderr);
/// ```
pub(crate) fn run_merge_after_a_lock_wait(
    forward: &CoordinatedForward,
    location: &LandingLocation,
    wait: &MergeLockWait,
    name: &str,
    shown: &mut dyn Write,
) -> ForwardedRun {
    if let Err(error) = reach_transaction_phase(Phase::MergeBeforeNativeGit, None) {
        return ForwardedRun::Failed {
            stderr: format!("monochromatic-git-policy-cli: {error}\n"),
            code: ENGINE_FAILURE_EXIT_CODE,
        };
    }
    let git_dir: &Path = location.git_dir.as_path();
    let mut attempt: usize = 1;
    loop {
        let before: Option<MergeState> = MergeState::now(git_dir);
        let Ok(mut file) = scratch_file(forward.environment.as_slice(), SCRATCH_PLACES) else {
            return run_plainly(
                forward.real_git.as_path(),
                forward.arguments.as_slice(),
                forward.overlay.as_slice(),
            );
        };
        let Ok(for_child) = file.try_clone() else {
            return run_plainly(
                forward.real_git.as_path(),
                forward.arguments.as_slice(),
                forward.overlay.as_slice(),
            );
        };
        let outcome = match run_once(
            forward.real_git.as_path(),
            forward.arguments.as_slice(),
            forward.overlay.as_slice(),
            for_child,
        ) {
            Ok(outcome) => outcome,
            Err(error) => {
                return ForwardedRun::Failed {
                    stderr: error.line(forward.real_git.as_path()),
                    code: ENGINE_FAILURE_EXIT_CODE,
                };
            }
        };
        let code: i32 = exit_code(outcome);
        let mut said: Vec<u8> = Vec::new();
        let read_back: std::io::Result<usize> = match file.seek(SeekFrom::Start(0)) {
            Ok(_start) => file.read_to_end(&mut said),
            Err(error) => Err(error),
        };
        let text = String::from_utf8_lossy(said.as_slice());
        let refused_for_lock: bool = code == DIE_STATUS
            && read_back.is_ok()
            && text.contains(LOCK_REFUSAL)
            && text.contains(FILE_EXISTS_REFUSAL);
        if refused_for_lock
            && let Err(error) = reach_transaction_phase(Phase::MergeBeforeRetryStateRead, None)
        {
            return ForwardedRun::Failed {
                stderr: format!("monochromatic-git-policy-cli: {error}\n"),
                code: ENGINE_FAILURE_EXIT_CODE,
            };
        }
        let after: Option<MergeState> = MergeState::now(git_dir);
        let unchanged: bool = refused_for_lock
            && match (before.as_ref(), after.as_ref()) {
                (Some(known), Some(now)) => known == now,
                _ => false,
            };
        if !unchanged || attempt >= ATTEMPTS || wait.began.elapsed() >= wait.ceiling {
            return showed(shown, outcome, code, said.as_slice());
        }
        let waited: IndexWait = wait_for_index_release_within(
            location.real_index_path.as_path(),
            name,
            wait.ceiling.saturating_sub(wait.began.elapsed()),
            Cadence::from_environment(NOTICE_INTERVAL_VARIABLE),
            &mut std::io::stderr(),
        );
        if !matches!(waited, IndexWait::Released(_) | IndexWait::NotHeld) {
            return showed(shown, outcome, code, said.as_slice());
        }
        attempt += 1;
    }
}

/// What:
///  One state of a merge file:
///  absent,
///  or its bytes.
/// Why:
///  Absence is a state a merge leaves;
///  a file that is there and cannot be read is not a state,
///  and two failed readings must never compare equal as unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergeFileState = { kind: 'absent' } | { kind: 'bytes'; bytes: Buffer };
/// ```
#[derive(Eq, PartialEq)]
enum MergeFileState {
    /// Nothing exists at the path.
    Absent,
    /// The file's bytes.
    Bytes(Vec<u8>),
}

/// What:
///  The files whose change tells whether a failed merge changed something.
/// Why:
///  Only Git's own merge state files are compared,
///  because another program's landing changes `HEAD` and the index without this merge changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergeState = { mergeHead: MergeFileState; mergeAutostash: MergeFileState };
/// ```
#[derive(Eq, PartialEq)]
struct MergeState {
    /// The Git directory's `MERGE_HEAD` state.
    merge_head: MergeFileState,
    /// The Git directory's `MERGE_AUTOSTASH` state.
    merge_autostash: MergeFileState,
}

impl MergeState {
    /// What:
    ///  Read the merge state without starting Git or taking a lock,
    ///  answering nothing when a file is there and cannot be read.
    /// Why:
    ///  Both readings bracket one failed attempt,
    ///  and an unreadable state must stop the rerun rather than compare equal to another failed read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// MergeState.now(gitDir) // MergeState | undefined
    /// ```
    fn now(git_dir: &Path) -> Option<MergeState> {
        return Some(MergeState {
            merge_head: state_of(git_dir.join(MERGE_HEAD_FILE).as_path())?,
            merge_autostash: state_of(git_dir.join(MERGE_AUTOSTASH_FILE).as_path())?,
        });
    }
}

/// What:
///  The state of one merge file,
///  or nothing when the reading failed for another reason than absence.
/// Why:
///  A missing file is absent;
///  a non-regular file,
///  an over-long file or an operating-system refusal leaves the merge's state unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stateOf(path) // MergeFileState | undefined
/// ```
fn state_of(path: &Path) -> Option<MergeFileState> {
    return match read_regular_file(path, GIT_FILE_LIMIT) {
        Ok(bytes) => Some(MergeFileState::Bytes(bytes)),
        Err(ReadRefusal::Missing) => Some(MergeFileState::Absent),
        Err(ReadRefusal::NotRegular | ReadRefusal::TooLarge | ReadRefusal::Io(_)) => None,
    };
}

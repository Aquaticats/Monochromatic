//! What:
//!  Runs a native merge again when Git lost the index to a lock taken after the wrapper's wait,
//!  as long as the merge changed nothing and the bound given to the person has not passed.
//! Why:
//!  The wait for `index.lock` ends when the holder lets go,
//!  and another program can take the lock again before Git starts;
//! `git merge` then dies with `stash failed` or `Unable to create ... index.lock`.
//!  The merge changed nothing on that refusal,
//!  so waiting for the lock again and running it again within the same bound gives the person one outcome.
//!  A merge that changed something is shown at once and never run twice;
//!  Git's words for the lock,
//!  absent `MERGE_HEAD`,
//!  unchanged `MERGE_AUTOSTASH`,
//!  `refs/stash`,
//!  `ORIG_HEAD`,
//!  index bytes and `HEAD` reference tell the two apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runMergeAfterLockWait(forward, location, wait, name, stderr);
//! ```

/// The landing location,
/// including the real index and Git directory.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::landing_location::LandingLocation;
/// The repository shape the invocation selects.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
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
    wait_for_index_release_here,
    wait_for_index_release_within,
};
/// What came of a wait for the index lock.
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
/// The names the scratch places are made under.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// The notice interval for waits.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE;
/// The longest a merge waits for the index lock.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// The engine failure exit status.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Bounded plain-file reads.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file,
};
/// The largest fixed file the wrapper accepts.
use crate::waits_logs_names_and_checksums_used_everywhere::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES;
/// A scratch file whose output is shown only when the attempt is final.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::scratch_file;
/// The phase marker reached before native Git starts a merge.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
/// The ref reader for the branch and stash values.
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::{
    Lookup,
    RefValue,
    Refs,
};
/// The object format names the object-name width.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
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

/// The reference Git moves when an autostash is made.
const STASH_REFERENCE: &str = "refs/stash";

/// The reference the current branch tip resolves through.
const HEAD_REFERENCE: &str = "HEAD";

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
    let ceiling: Duration = MERGE_LOCK_CEILING;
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
    let common_dir: Option<&Path> = common_directory_of(&forward.identity);
    for attempt in 1..=ATTEMPTS {
        let before: MergeState = MergeState::now(
            location.real_index_path.as_path(),
            location.git_dir.as_path(),
            common_dir,
        );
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
        let unchanged: bool = false
            && refused_for_lock
            && MergeState::now(
                location.real_index_path.as_path(),
                location.git_dir.as_path(),
                common_dir,
            ) == before;
        if unchanged && attempt < ATTEMPTS && wait.began.elapsed() < wait.ceiling {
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
            continue;
        }
        return showed(shown, outcome, code, said.as_slice());
    }
    return ForwardedRun::Ran(DIE_STATUS);
}

/// What:
///  The files whose change tells whether a failed merge changed anything.
/// Why:
///  The index,
///  the merge markers,
///  the autostash and `HEAD` are what a merge writes before it could fail later;
///  equal bytes and equal references mean the merge changed nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergeState = { index, headPointer, headValue, origHead, mergeHead, mergeAutostash, stash };
/// ```
#[derive(Eq, PartialEq)]
struct MergeState {
    /// The real index bytes.
    index: Option<Vec<u8>>,
    /// The Git directory's `HEAD` file bytes.
    head_pointer: Option<Vec<u8>>,
    /// The object name `HEAD` resolves to.
    head_value: Option<String>,
    /// The Git directory's `ORIG_HEAD` bytes.
    orig_head: Option<Vec<u8>>,
    /// The Git directory's `MERGE_HEAD` bytes.
    merge_head: Option<Vec<u8>>,
    /// The Git directory's `MERGE_AUTOSTASH` bytes.
    merge_autostash: Option<Vec<u8>>,
    /// The object name `refs/stash` resolves to.
    stash: Option<String>,
}

impl MergeState {
    /// What:
    ///  Read the merge-visible state without starting Git or taking a lock.
    /// Why:
    ///  Both readings bracket one failed attempt,
    ///  so the retry checks whether that attempt changed anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// MergeState.now(index, gitDir, commonDir);
    /// ```
    fn now(
        index: &Path,
        git_dir: &Path,
        common_dir: Option<&Path>,
    ) -> MergeState {
        let references: &Path = common_dir.unwrap_or(git_dir);
        return MergeState {
            index: read_plain_file(index, MAX_FIXED_BYTES as u64).ok(),
            head_pointer: read_plain_file(git_dir.join(HEAD_REFERENCE).as_path(), GIT_FILE_LIMIT)
                .ok(),
            head_value: head_name(references, git_dir),
            orig_head: read_plain_file(git_dir.join("ORIG_HEAD").as_path(), GIT_FILE_LIMIT).ok(),
            merge_head: read_plain_file(git_dir.join("MERGE_HEAD").as_path(), GIT_FILE_LIMIT).ok(),
            merge_autostash: read_plain_file(
                git_dir.join(MERGE_AUTOSTASH_FILE).as_path(),
                GIT_FILE_LIMIT,
            )
            .ok(),
            stash: revision_name(references, STASH_REFERENCE),
        };
    }
}

/// What:
///  The common Git directory a repository shape names.
/// Why:
///  `refs/stash` and the branch reference live in the common directory when a linked worktree has its own Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commonDirectoryOf(identity) // Path | undefined
/// ```
fn common_directory_of(identity: &WorktreeIdentity) -> Option<&Path> {
    return match identity {
        WorktreeIdentity::BareRepository {
            common_dir,
            ..
        }
        | WorktreeIdentity::MainWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            common_dir,
            ..
        } => Some(common_dir.as_path()),
        WorktreeIdentity::OutsideWorktree => None,
    };
}

/// What:
///  The object name `HEAD` resolves to,
///  read directly from the ref files.
/// Why:
///  A branch the merge moves changes `HEAD`'s value while its pointer stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// headName(commonDir, gitDir) // string | undefined
/// ```
fn head_name(
    common_dir: &Path,
    git_dir: &Path,
) -> Option<String> {
    for format in [ObjectFormat::Sha1, ObjectFormat::Sha256] {
        let refs: Refs = Refs::new(common_dir, format.hex_length());
        match refs.lookup_head(git_dir) {
            Some(RefValue::Direct(object)) => return Some(object),
            Some(RefValue::Symbolic(target)) => {
                if let Some(object) = refs.resolve(target.as_str()) {
                    return Some(object);
                }
            }
            None => {}
        }
    }
    return None;
}

/// What:
///  The object name `name` resolves to,
///  read directly from the ref files.
/// Why:
///  The autostash entry creates or removes `refs/stash`;
///  a changed stash value means the failed attempt changed something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// revisionName(commonDir, name) // string | undefined
/// ```
fn revision_name(
    common_dir: &Path,
    name: &str,
) -> Option<String> {
    for format in [ObjectFormat::Sha1, ObjectFormat::Sha256] {
        let refs: Refs = Refs::new(common_dir, format.hex_length());
        match refs.lookup(name) {
            Lookup::Found(RefValue::Direct(object)) => return Some(object),
            Lookup::Found(RefValue::Symbolic(target)) => {
                if let Some(object) = refs.resolve(target.as_str()) {
                    return Some(object);
                }
            }
            Lookup::Missing | Lookup::Unsure => {}
        }
    }
    return None;
}

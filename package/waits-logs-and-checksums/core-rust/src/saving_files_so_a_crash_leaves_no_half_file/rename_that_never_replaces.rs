//! What:
//!  The rename that never replaces a name,
//!  made as a job of the blocking pool,
//!  and the test for a filesystem that cannot do it.
//! Why:
//!  A name is moved to its current name by one step that is as exclusive as `create_new`,
//!  which lives with the private-file primitives in `private_storage.rs`:
//!  when the target exists the call fails and both names stay,
//! so no data is written over.
//!  The step that replaces a name a caller read a moment ago is the lift's own now,
//!  `rustix::fs::renameat_with` with `RENAME_EXCHANGE` in `package_repair_cargo_lock_never_replacing.rs`,
//!  so no file of this one exchanges two names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await renameNoReplace(from, to); // no Node API; the kernel call is renameat2(RENAME_NOREPLACE)
//! const moved = await renameNoReplaceOnTheBlockingPool(from, to); // the same rename, off a worker of the runtime
//! ```

/// The pool a rename of a user's file goes to,
/// so the directory write it makes never holds a worker of the runtime.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
/// One job of the blocking pool,
/// under the process's own bound on them.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// The rename that never replaces the name it lands on,
/// which the private-file primitives keep beside the rest of their publishing rules.
use crate::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::rename_noreplace;
/// A borrowed `Path`,
/// and an owned `PathBuf` for the job that outlives the caller's borrow.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What one rename that never replaces a name came to,
///  made as a job of the blocking pool.
/// Why:
///   A caller has to tell four outcomes apart:
/// the name is at the entry now,
/// another write took it (which a merge reports rather than fails),
/// the rename failed for another reason,
///  and the system gave the pool no thread,
/// where the rename did not run or may yet,
///  so no caller may read that as a refusal of the work itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheAnswerOfARename =
///   | { kind: 'renamed' }
///   | { kind: 'name-taken' }
///   | { kind: 'failed'; error: Error }
///   | { kind: 'no-thread'; refused: BlockingJobError };
/// ```
pub enum TheAnswerOfARename {
    /// The name was free,
    /// and the entry is at it now.
    Renamed,
    /// An entry stood at the name,
    /// so nothing moved and both names stay,
    /// with the error that says so.
    NameTaken(/** The error that names the entry already standing there. */ std::io::Error),
    /// The rename failed for another reason.
    Failed(/** The operating system error of the failed rename. */ std::io::Error),
    /// The system refused the pool a thread,
    /// so the rename did not run,
    /// or the pool ran it after all:
    /// the refusal says which.
    NoThreadToRunIt(/** The pool's refusal and whether the rename ran. */ BlockingJobError),
}

/// What:
///  Renames `from` to `to` without replacing a name,
///  as a job of the blocking pool.
/// Why:
///   A rename writes the directory the name lands in,
/// and that can wait on a disk,
/// a lock or a mount,
/// so a step that runs on a task hands the rename to the pool
///  (`doc/planning/git-policy-cli-full-tokio.md`,
/// "Blocking files,
/// fsync and the runtime's own shutdown"),
/// where it holds no worker of the runtime
///  that would end its wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved: TheAnswerOfARename = await renameNoReplaceOnTheBlockingPool(from, to);
/// ```
pub async fn rename_noreplace_on_the_blocking_pool(
    from: &Path,
    to: &Path,
) -> TheAnswerOfARename {
    let (source, landing): (PathBuf, PathBuf) = (from.to_path_buf(), to.to_path_buf());
    let moved: Result<std::io::Result<()>, BlockingJobError> =
        run_blocking_job_within_the_budget(move || {
            return rename_noreplace(source.as_path(), landing.as_path());
        })
        .await;
    return match moved {
        Ok(Ok(())) => TheAnswerOfARename::Renamed,
        // The name another write took is not a failure: the caller keeps both entries and names the one it moved aside.
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            TheAnswerOfARename::NameTaken(error)
        }
        Ok(Err(error)) => TheAnswerOfARename::Failed(error),
        Err(refused) => TheAnswerOfARename::NoThreadToRunIt(refused),
    };
}

/// Whether a failed rename without replacing means the filesystem cannot do one (renameat2(2):
/// `EINVAL`),
/// not that the lock exists or storage failed.
/// It is the answer for a refused exchange too,
/// where a caller asks it of a step that swaps two names (`ENOSYS`,
/// `EOPNOTSUPP`).
pub fn rename_unsupported(error: &std::io::Error) -> bool {
    if error.kind() == std::io::ErrorKind::Unsupported {
        return true;
    }
    #[cfg(unix)]
    {
        return matches!(error.raw_os_error(), Some(code) if code == libc::EINVAL || code == libc::ENOSYS || code == libc::EOPNOTSUPP);
    }
    #[cfg(not(unix))]
    {
        return false;
    }
}

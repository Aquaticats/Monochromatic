//! What:
//!  The paths a merge that writes or deletes them would discard.
//! Why:
//!  `git status` lists what changed in its own reading of a worktree:
//!  it compares the executable bit alone,
//!  and it never lists a file an ignore rule covers,
//! so an ignored untracked file is work it does not show,
//! and a merge that deletes or writes over one takes the only copy
//!  (a Kimi K3.1 Pro audit of `0.6.1-alpha.12`,
//! its second finding).
//!  A permission bit Git does not record is not work here:
//! real Git writes over such a file with the mode its entry and the umask give,
//!  and so does this command
//!  (`SPEC.md`,
//!  "Carry edits forward").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const paths = [...statusPaths, ...ignoredUntrackedAmong];
//! ```

/// One run of Git under the command's own configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The ignored untracked files of the person's that stand at the paths a merge writes,
/// which `git status` never lists.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_ignored_paths::ignored_untracked_among;
/// The failure a command hands back to native Git.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::Bail;
/// Names and sets of unsaved work.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::status_paths;
/// What a Git start wrote.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// Owned operating-system text (sibling `&OsStr` borrows it),
/// which a Git start's arguments are.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Every path whose worktree or index differs from the branch,
/// untracked files included,
/// and the ignored untracked files of the person's that stand at the paths the merge touches.
/// Why:
///   These are exactly the paths a merge that writes them would discard,
/// and the untracked ones are why native Git refuses a merge that adds a path a file already stands at.
///  `git status` never lists a file an ignore rule covers,
/// so those paths are read from Git's own list of the untracked files the
///  rules cover (`merge_isolation_ignored_paths.rs`);
/// the merge writes over the only copy of their bytes as it would over any other untracked file's.
///  A `chmod 0600` on a tracked `0644` file is work no reading here treats as the person's,
///  because Git records the executable bit alone and a merge writes the file with the mode its
///  entry and the umask give
///  (`SPEC.md`,
///  "Carry edits forward").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dirty = statusPaths(await git(['--no-optional-locks', 'status', '--porcelain=v1', '-z', '--untracked-files=all'])).concat(ignoredUntrackedAmong(context, root, touched, repository));
/// ```
pub(crate) fn dirty_paths(
    session: &Session,
    root: &Path,
    touched: &[Vec<u8>],
    repository: &[OsString],
) -> Result<Vec<Vec<u8>>, Bail> {
    let mut status: GitOutput = session.run(&[
        "--no-optional-locks",
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
    ])?;
    if !status.succeeded() {
        return Err(Bail::from(format!(
            "git status failed: {}",
            status.error_text()
        )));
    }
    if !status.stdout.is_empty() {
        // Git's untracked cache can keep a folder listed after its last
        // non-ignored file was deleted. A second look without the cache is
        // taken only when the first answer reports a change.
        let without_cache: GitOutput = session.run(&[
            "-c",
            "core.untrackedCache=false",
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ])?;
        if !without_cache.succeeded() {
            return Err(Bail::from(format!(
                "git status failed: {}",
                without_cache.error_text()
            )));
        }
        status = without_cache;
    }
    let mut paths: Vec<Vec<u8>> = status_paths(status.stdout.as_slice());
    for path in
        ignored_untracked_among(&session.context, root, touched, repository).map_err(Bail::from)?
    {
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    return Ok(paths);
}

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
//!  The status question names the merge's own paths,
//!  and every directory on the way to one that the worktree holds as a file,
//! so Git answers without walking the rest of the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const paths = [...statusPathsFor(touched), ...ignoredUntrackedAmong(context, root, touched, repository)];
//! ```

/// One run of Git under the command's own configuration.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// One path spelled for a Git argument.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::path_argument;
/// The ignored untracked files of the person's that stand at the paths a merge writes,
/// which `git status` never lists.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_ignored_paths::ignored_untracked_among;
/// The failure a command hands back to native Git.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::Bail;
/// A synchronous Git start whose arguments carry raw path bytes.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Names and sets of unsaved work.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::status_paths;
/// The bound one pathspec query's path text carries.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    IGNORED_PATHS_QUERY_BYTES,
    with_ancestors,
};
/// The worktree location of one path Git names.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::worktree_path;
/// What a Git start wrote.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitOutput,
    GitRequest,
};
/// Owned operating-system text (sibling `&OsStr` borrows it),
/// which a Git start's arguments are.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The `git status` command lines for `paths`,
/// split where one argument list would carry too much path text.
/// Why:
///   `git status` has no `--pathspec-from-file`,
/// so a long merge path list travels in several bounded starts,
/// and each start uses literal pathspecs so no path is read as a glob.
///  An empty path list asks nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commands = statusCommands(paths, extra); // one argv per byte-bounded batch
/// ```
pub(crate) fn status_commands(
    paths: &[Vec<u8>],
    extra: &[&str],
) -> Vec<Vec<OsString>> {
    let mut commands: Vec<Vec<OsString>> = Vec::new();
    if paths.is_empty() {
        return commands;
    }
    let mut head: Vec<OsString> = Vec::new();
    for token in [
        "--literal-pathspecs",
        "--no-optional-locks",
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=all",
    ] {
        head.push(OsString::from(token));
    }
    for token in extra {
        head.push(OsString::from(*token));
    }
    head.push(OsString::from("--"));
    let mut current: Vec<OsString> = head.clone();
    let mut carried: usize = 0;
    for path in paths {
        // What: whether this path would push the batch past the measured argument bound.
        // Why:  a batch keeps the whole path list under the bound Git may be started with.
        if carried > 0 && carried + path.len() > IGNORED_PATHS_QUERY_BYTES {
            commands.push(current);
            current = head.clone();
            carried = 0;
        }
        carried += path.len();
        current.push(path_argument(path.as_slice()));
    }
    commands.push(current);
    return commands;
}

/// What:
///  The merge's paths and each directory on the way to one that the worktree holds as a file.
/// Why:
///   A merge that adds `dir/file` replaces a file standing at `dir`,
/// and that file is not in the merge's diff,
/// while Git lists it only when asked about the ancestor itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askedPaths(root, touched) { return withAncestors(touched).filter((p) => touched.includes(p) || !isDirectory(join(root, p))); }
/// ```
fn asked_paths(
    root: &Path,
    touched: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let mut asked: Vec<Vec<u8>> = Vec::new();
    for path in with_ancestors(touched) {
        if touched.contains(&path) {
            asked.push(path);
            continue;
        }
        let location = worktree_path(root, path.as_slice());
        // What: whether a non-directory entry stands on the way to a path the merge writes.
        // Why:  only such an ancestor can be lost when the merge creates the directory above it.
        if let Ok(found) = std::fs::symlink_metadata(location.as_path())
            && !found.file_type().is_dir()
        {
            asked.push(path);
        }
    }
    return asked;
}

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
/// const dirty = statusPathsFor(root, repository, touched).concat(ignoredUntrackedAmong(context, root, asked, repository));
/// ```
pub(crate) fn dirty_paths(
    session: &Session,
    root: &Path,
    touched: &[Vec<u8>],
    repository: &[OsString],
) -> Result<Vec<Vec<u8>>, Bail> {
    let asked: Vec<Vec<u8>> = asked_paths(root, touched);
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for arguments in status_commands(asked.as_slice(), &[]) {
        let mut request: GitRequest = GitRequest::new::<&str>(root, &[]).own_pathspecs();
        request.without_prefix = true;
        request.repository_selection = repository.to_vec();
        request.arguments = arguments;
        let status: GitOutput = run_git(&session.context, &request)
            .map_err(|error| return format!("git status could not start: {error}"))?;
        if !status.succeeded() {
            return Err(Bail::from(format!(
                "git status failed: {}",
                status.error_text()
            )));
        }
        for path in status_paths(status.stdout.as_slice()) {
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    for path in ignored_untracked_among(&session.context, root, asked.as_slice(), repository)
        .map_err(Bail::from)?
    {
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    return Ok(paths);
}

/// The list the status and ignored questions are asked for.
#[cfg(test)]
#[path = "merge_isolation_dirty_paths_tests.rs"]
mod tests;

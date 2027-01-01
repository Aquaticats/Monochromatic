//! What:
//!  The checks that run on a merge tree after the version rises rewrite it:
//!  the raised tree itself,
//!  the open merge's unmerged paths,
//!  the special files,
//!  the dirty paths after the raise and the overlap they make.
//! Why:
//!  A merge on `main` raises package versions before its commit,
//!  and the paths it changes join the merge's own judgement;
//!  the checks stand in their own file so the round stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { raisedTree, overlap } = treeChecksAfterTheRises({ session, root, gitDir, commonDir, head, tree, touched, reference, writeCorrections, repository, openMerge });
//! ```

/// Owned operating-system text of the repository selection.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// The isolated merge's session over the repository.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The paths a merge would write over and the paths a status hides.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_dirty_paths::dirty_paths;
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_marks_the_status_hides::paths_the_status_hides;
/// The directory a merge would replace with a file,
/// and the sentence that stops the merge instead.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_a_directory_the_merge_replaces::{
    a_directory_the_merge_would_replace,
    a_file_the_merge_would_replace,
    the_file_line,
    the_line,
};
/// A named pipe,
/// a socket or a device at a path the merge writes or deletes,
/// and the sentence that stops the merge instead.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_a_special_file_the_merge_changes::{
    a_special_file_the_merge_changes,
    the_line as a_special_file_line,
};
/// The merge another command left open in this checkout,
/// and the refusal its unmerged paths make.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_open_merge::the_paths_the_open_merge_holds_refusal;
/// The version rises the merge applies to its tree before committing.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_version_rises::raise_changed_versions_on_merge;
/// The merge's ending forms,
/// the refused outcome,
/// and the staging callback it is handed.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    WriteTheCorrections,
    refused,
};
/// The two changed-path questions over one Git answer.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::{
    diff_paths,
    overlapping_paths,
};

/// What:
///  Everything the post-raise checks read from one round.
/// Why:
///  The helper takes one destructured object,
///  so the round passes its own values without a long argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTreeChecks = { session; root; gitDir; commonDir; head; tree; touched; reference; writeCorrections; repository; openMerge };
/// ```
pub(super) struct TheTreeChecks<'a> {
    /// The session over the repository.
    pub(super) session: &'a Session,
    /// The worktree top.
    pub(super) root: &'a Path,
    /// The Git directory.
    pub(super) git_dir: &'a Path,
    /// The common Git directory.
    pub(super) common_dir: &'a Path,
    /// The merge's first parent.
    pub(super) head: &'a str,
    /// The merge tree before the rises.
    pub(super) tree: &'a str,
    /// The paths the merge changes.
    pub(super) touched: &'a [Vec<u8>],
    /// The merge's reference word.
    pub(super) reference: &'a str,
    /// The private-index writer for the rises.
    pub(super) write_corrections: WriteTheCorrections<'a>,
    /// The repository's own Git selection.
    pub(super) repository: &'a [OsString],
    /// The merge another command left open in this checkout,
    ///  when one is open.
    pub(super) open_merge: Option<&'a AnOpenMerge>,
}

/// What:
///  The raised tree and the overlap of the person's dirty paths with the merge's paths.
/// Why:
///  The round hands both to its write step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeChecksAfterTheRises = { raisedTree: string; overlap: Uint8Array[] };
/// ```
pub(super) struct TreeChecksAfterTheRises {
    /// The merge tree after the version rises.
    pub(super) raised_tree: String,
    /// The dirty paths the merge's incoming paths overlap.
    pub(super) overlap: Vec<Vec<u8>>,
}

/// What:
///  Run the checks that follow the merge tree and its version rises.
/// Why:
///  Every refusal stops the merge before the first write,
///  naming the path and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeChecksAfterTheRises(input: TheTreeChecks): TreeChecksAfterTheRises
/// ```
pub(super) fn tree_checks_after_the_rises(
    input: &TheTreeChecks<'_>
) -> Result<TreeChecksAfterTheRises, Bail> {
    let session: &Session = input.session;
    let root: &Path = input.root;
    let incoming: Vec<Vec<u8>> = incoming_paths(session, input.head, input.tree)?;
    if let Some(open) = input.open_merge
        && let Some(line) =
            the_paths_the_open_merge_holds_refusal(input.reference, open, incoming.as_slice())
    {
        return Err(refused(2, line));
    }
    let special: Vec<Vec<u8>> = a_special_file_the_merge_changes(root, incoming.as_slice());
    if !special.is_empty() {
        return Err(refused(
            1,
            a_special_file_line(input.reference, special.as_slice()),
        ));
    }
    let raised_tree: String = match raise_changed_versions_on_merge(
        session,
        root,
        input.git_dir,
        input.common_dir,
        input.head,
        input.tree,
        input.touched,
        input.write_corrections,
    ) {
        Ok(rewritten) => rewritten,
        Err(message) => {
            return Err(refused(
                1,
                format!(
                    "monochromatic-git-policy-cli: git merge {}: {message}\n",
                    input.reference
                ),
            ));
        }
    };
    let incoming_after_raise: Vec<Vec<u8>> =
        incoming_paths(session, input.head, raised_tree.as_str())?;
    if let Some(found) = a_directory_the_merge_would_replace(
        &session.context,
        root,
        input.head,
        raised_tree.as_str(),
        incoming_after_raise.as_slice(),
    )
    .map_err(Bail::from)?
    {
        return Err(refused(1, the_line(input.reference, &found)));
    }
    if let Some(found) = a_file_the_merge_would_replace(root, incoming_after_raise.as_slice()) {
        return Err(refused(1, the_file_line(input.reference, found.as_slice())));
    }
    let mut final_dirty: Vec<Vec<u8>> = dirty_paths(
        session,
        root,
        incoming_after_raise.as_slice(),
        input.repository,
    )?;
    final_dirty.extend(paths_the_status_hides(
        &session.context,
        root,
        incoming_after_raise.as_slice(),
    )?);
    let overlap: Vec<Vec<u8>> =
        overlapping_paths(final_dirty.as_slice(), incoming_after_raise.as_slice());
    let special_after_raise: Vec<Vec<u8>> =
        a_special_file_the_merge_changes(root, incoming_after_raise.as_slice());
    if !special_after_raise.is_empty() {
        return Err(refused(
            1,
            a_special_file_line(input.reference, special_after_raise.as_slice()),
        ));
    }
    return Ok(TreeChecksAfterTheRises {
        raised_tree,
        overlap,
    });
}

/// What:
///  The paths a difference between `head` and one tree names.
/// Why:
///  Both the tree before the rises and the raised tree name their incoming paths the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = diffPaths(session.run(['diff-tree', '-r', '--name-only', '-z', '--no-renames', head, tree]).stdout);
/// ```
fn incoming_paths(
    session: &Session,
    head: &str,
    tree: &str,
) -> Result<Vec<Vec<u8>>, Bail> {
    return Ok(diff_paths(
        session
            .run(&[
                "diff-tree",
                "-r",
                "--name-only",
                "-z",
                "--no-renames",
                head,
                tree,
            ])?
            .stdout
            .as_slice(),
    ));
}

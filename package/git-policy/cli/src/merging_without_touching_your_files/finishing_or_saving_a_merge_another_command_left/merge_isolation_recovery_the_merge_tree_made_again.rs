//! What:
//!  The merge tree a later git command computes for a saved or parked merge,
//!  with built files rebuilt when the merge conflicts only on them.
//! Why:
//!  A parked merge that is tried again takes the same way as the merge that parked it:
//!  when only built files are left in conflict,
//!  the configured task builds them in a separate folder,
//!  and the rebuilt tree lets the merge land;
//!  a merge whose conflict is anything else stays where it was saved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tree = await theMergeTreeMadeAgain({ place, root, head, tip, parked });
//! ```

/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// Rebuilding the built files a merge conflicts on.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict::{
    BuiltFilesOutcome,
    resolve_built_file_conflicts,
};
/// The conflicts `git merge-tree` reports.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::conflicts_of_merge_tree;
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// The awaited start of a Git command.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// The request one Git command of this decision is written as.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
/// Owned operating-system text.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The variable that tells `merge-tree` to read `.gitattributes` from a commit rather than from the checkout.
/// Why:
///   This merge is worked out apart from the checkout,
///  and the first side's tip is the commit the branch now names,
///  so the rules are read from that commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATTRIBUTE_SOURCE_VARIABLE = 'GIT_ATTR_SOURCE';
/// ```
const ATTRIBUTE_SOURCE_VARIABLE: &str = "GIT_ATTR_SOURCE";

/// What:
///  The tree a merge of `tip` into `head` produces,
///  or nothing when it would conflict or could not be computed.
/// Why:
///  `git merge-tree --write-tree` writes objects only and never touches the index or the worktree,
///  which is the whole point of working the merge out apart from the checkout:
///  a conflict here starts nothing.
///  For a parked merge a conflict only on configured built files is rebuilt in a separate folder by the configured task,
///  so a later command can land the merge once the source conflict is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theMergeTreeMadeAgain({ place, root, head, tip, parked }): Promise<string | undefined>;
/// ```
pub(crate) async fn the_merge_tree_made_again_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    head: &str,
    tip: &str,
    parked: bool,
) -> Option<String> {
    // The command that computes a merge from objects and writes its tree, with `-z` for NUL separators
    // and `--no-messages` because only its status and its tree are read.
    let mut request: GitRequest =
        GitRequest::new(root, &["merge-tree", "--write-tree", "-z", "--no-messages"]);
    // The first side's tip, then the second side's; Git reads the first commit as "ours".
    request.arguments.push(OsString::from(head));
    request.arguments.push(OsString::from(tip));
    // The rules come from the first side's commit rather than from the checkout.
    request.environment.push((
        OsString::from(ATTRIBUTE_SOURCE_VARIABLE),
        OsString::from(head),
    ));
    // A command that did not start answers no question about the two branches.
    let found = match run_git_awaiting(&place.git, &request).await {
        Ok(output) => output,
        Err(_unstarted) => return None,
    };
    // Status 0 is a clean merge; status 1 is a merge with a conflict; any other status answers nothing.
    let conflicted: bool = found.code == Some(1);
    if !found.succeeded() && !conflicted {
        return None;
    }
    // The tree the merge produced and the paths it left conflicted, read from the NUL-separated output.
    let (tree, conflicts) = conflicts_of_merge_tree(&found.stdout);
    if tree.is_empty() {
        return None;
    }
    if !conflicted {
        if !conflicts.is_empty() {
            return None;
        }
        return Some(tree);
    }
    // A saved merge that is not parked keeps the ending it already had: a conflict leaves it saved.
    if !parked {
        return None;
    }
    // The build task looks for its scratch place in the environment this command inherited.
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    // The questions the built-file step asks Git use recovery's own real Git and its overlay.
    let session: Session = Session {
        context: place.git.clone(),
    };
    // `&[]` names no separate repository selection: recovery starts every Git command at the repository root.
    let built = resolve_built_file_conflicts(
        &session,
        root,
        environment.as_slice(),
        &[],
        tree.as_str(),
        conflicts.as_slice(),
    )
    .await;
    // Only a rebuilt tree lets the merge land; any other ending leaves the parked record for a later command.
    if let BuiltFilesOutcome::Resolved {
        tree: rebuilt_tree,
    } = built
    {
        return Some(rebuilt_tree);
    }
    return None;
}

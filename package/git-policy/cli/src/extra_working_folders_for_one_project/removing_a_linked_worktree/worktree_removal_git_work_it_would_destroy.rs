//! What:
//!  The one question a removal asks about the Git work its destroy would destroy,
//!  in the words a person reads:
//!  a commit or another object only the worktree's own state names,
//!  and an edit a mark hides from Git.
//! Why:
//!  Two readings answer it (`worktree_removal_keeps_git_work.rs` and `worktree_removal_hidden_edits.rs`),
//!  and a removal asks it in more than one place:
//!  the proof both landed routes make before they destroy anything,
//!  the moment the destroy is decided,
//!  and the person's own `git worktree remove`.
//!  Each of those sites asks the same two readings in the same order,
//!  so the sentences cannot drift apart between the route that keeps a worktree and the route that destroys it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = gitWorkItWouldDestroy(context, commonDir, target, admin); // the sentence, or undefined
//! ```

// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;` imports the record of the step a run is inside.
// Why:      A Git this question starts carries that record, so a step's bound and its announcement are read from the
//           context every face of the removal is handed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CurrentStepRecord } from '../current_step_record';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::GitContext;` imports how a Git is started.
// Why:      Both readings start Git, so the caller's context travels into them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext } from '../transaction/transaction_git';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_hidden_edits::hidden_edits_beneath;` imports the reading of the tracked files a
//           mark hides from Git.
// Why:      An edit no command of Git sees is Git work, and the destroy would delete its bytes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hidden_edits_beneath } from './worktree_removal_hidden_edits';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_hidden_edits::hidden_edits_beneath;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_keeps_git_work::{Taken, git_work_a_removal_would_strand,
//           the_worktrees_it_takes};` imports the reading of the objects only a dying name reaches, and the list of
//           worktrees a removal takes.
// Why:      A removal of an outer worktree takes the Git directories of the worktrees registered inside it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { git_work_a_removal_would_strand, the_worktrees_it_takes, type Taken } from './worktree_removal_keeps_git_work';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_keeps_git_work::{
    Taken,
    git_work_a_removal_would_strand,
    the_worktrees_it_takes,
};
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      The overlay a Git starts with is pairs of `OsString`, because a value may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; an environment value is bytes.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type.
// Why:      The worktree and its Git directory are lent to the question, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  Why a removal of `target` may not destroy anything now,
///  or nothing when the Git work it takes is all named by something that outlives it.
/// Why:
///  The two readings are asked of the same list of worktrees and in one order,
///  so the reason a person reads is the same whichever route asked,
///  and a reason that cannot be proven keeps the worktree rather than reading as clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasons = []; ... ; return reasons.length === 0 ? undefined : reasons.join('; ');
/// ```
pub(crate) fn git_work_it_would_destroy(
    context: &GitContext,
    common_dir: &Path,
    target: &Path,
    admin: &Path,
    remote_fetch_is_no_reason: bool,
) -> Option<String> {
    let taken: Vec<Taken> = match the_worktrees_it_takes(common_dir, target, admin) {
        Ok(found) => found,
        Err(reason) => {
            return Some(format!(
                "nothing proves which worktrees this removal takes, so nothing is removed: {reason}"
            ));
        }
    };
    let mut reasons: Vec<String> = match git_work_a_removal_would_strand(
        context,
        common_dir,
        taken.as_slice(),
        remote_fetch_is_no_reason,
    ) {
        Ok(stranded) => stranded,
        Err(reason) => vec![format!(
            "nothing proves no commit of this worktree is named by nothing: {reason}"
        )],
    };
    match hidden_edits_beneath(context, taken.as_slice(), common_dir) {
        Ok(mut edits) => reasons.append(&mut edits),
        Err(reason) => reasons.push(format!(
            "nothing proves no edit there is hidden from Git: {reason}"
        )),
    }
    if reasons.is_empty() {
        // What:     nothing of the person's is at stake, which is what lets the removal go on.
        // Why:      this is the ordinary case of a finished worktree whose commits a branch holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     the reasons, joined into the one sentence a kept worktree prints.
    // Why:      a person reads one line about their worktree, and each reason names the object or the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reasons.join('; ');
    // ```
    return Some(reasons.join("; "));
}

/// The prefix every report of this program carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREFIX = 'monochromatic-git-policy-cli: ';
/// ```
const PREFIX: &str = "monochromatic-git-policy-cli: ";

/// What:
///  The words a typed `git worktree remove` prints when it keeps the worktree,
///  naming the worktree,
///  what stands in the way,
///  and real Git's own forced command.
/// Why:
///  The person typed the removal and has to know how to go on:
///  `--force` is the one instruction Git itself answers by deleting what it would keep,
///  so a removal this program stands down for is the removal Git would have made anyway,
///  and nothing here invents a control of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typedRefusal(target, reason) // the sentences a refused typed removal prints
/// ```
pub(crate) fn typed_refusal(
    target: &Path,
    reason: &str,
) -> String {
    // The path is quoted where it enters the command the person copies: a path with a space, a quote, a dollar sign
    // or a line break otherwise turns that command into another one.
    let quoted: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(target.as_os_str().as_encoded_bytes());
    return format!(
        "{PREFIX}{} keeps Git work that a removal would destroy, so nothing was removed: {reason}. If it must go \
         anyway, `git worktree remove --force -- {quoted}` runs as real Git runs it and deletes all of it.",
        target.display()
    );
}

/// What:
///  The refusal of a typed `git worktree remove` whose destroy would leave Git work named by nothing,
///  or that would take a worktree this repository registers inside the one it names,
///  or nothing when Git may have the command.
/// Why:
///  The command the copy run does not carry out is handed to real Git as it stands,
///  and Git's own removal deletes a commit only the worktree's `HEAD` names and an edit a mark hides without a word.
///  The decision holds for the person's own command as it does for the two landed routes
///  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
///  "Same rule for both"),
///  so the question is asked here,
///  where every such command passes before it is forwarded.
///  A directory no registration names is no question:
///  Git words that refusal itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = aTypedRemovalOfGitWorkRefused(realGit, overlay, common, target); // string | undefined
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn a_typed_removal_of_git_work_refused(
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    common: &Path,
    target: &Path,
) -> Option<String> {
    let registration =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree(common, target).ok()?;
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: Some(common.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    // What:     the reason a removal of this worktree keeps it, the worktree inside first and the Git work second.
    // Why:      a removal that would take a registered worktree is refused by the words the planned route prints,
    //           and that reading costs no Git start, so the ordinary removal still pays nothing for the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = aWorktreeInsideKeepsTheOuterOne(common, target) ?? gitWorkItWouldDestroy(context, common, target, admin);
    // ```
    let reason: Option<String> = match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one(common, target)
        // What:     `or_else` runs the closure only when there is no reason yet.
        // Why:      this path hands the tree to real Git without walking it.
        .or_else(|| {
            return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::an_untold_worktree_below_a_tree_not_yet_walked(common, target);
        }) {
        Some(inside) => Some(inside),
        None => {
            let git: Option<String> =
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
                    &context,
                    common,
                    target,
                    registration.admin.as_path(),
                    false,
                );
            let trash: Option<String> =
                crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_kept_trash_files::why_written_trash_files_keep(
                    target,
                );
            match (git, trash) {
                (Some(first), Some(second)) => Some(format!("{first}; {second}")),
                (Some(found), None) | (None, Some(found)) => Some(found),
                (None, None) => None,
            }
        }
    };
    return Some(match reason {
        Some(found) => crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::typed_refusal(
            target,
            found.as_str(),
        ),
        None => crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_of_a_plain_worktree_old::old_half_removed_plain_worktree(
            &context,
            common,
            target,
            registration.admin.as_path(),
        )?,
    });
}

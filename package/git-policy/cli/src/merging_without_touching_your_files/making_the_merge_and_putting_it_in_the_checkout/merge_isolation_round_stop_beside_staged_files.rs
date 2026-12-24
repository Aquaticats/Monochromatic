//! What:
//!  The ending of a round whose conflict stops in the worktree beside staged files.
//! Why:
//!  Git's own status and words are the answer,
//! and every way the attempt can fail is turned into the round's ending here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! return stopAsGitDoes(input, context, places, ends, secondPass);
//! ```

/// The stopped merge made beside staged files.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_stopped_on_a_conflict_beside_staged_work::{
    StoppedMerge,
    TheMergeToStop,
    stop_beside_staged_work,
};
/// What the merge is run with,
/// how it ends and how a round stops early.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    IsolatedMergeInput,
    refused,
};
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// A borrowed filesystem path.
use std::path::Path;

/// What:
///  Make the stopped merge beside the staged files,
/// and turn its ending into the round's.
/// Why:
///  Git's own status and words are the answer,
/// as for a merge Git stopped itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function stopAsGitDoes(input, places, ends, secondPass): Promise<IsolatedMerge>; // throws Bail
/// ```
pub(crate) fn stop_as_git_does(
    input: &IsolatedMergeInput<'_>,
    context: &GitContext,
    places: (&Path, &Path, &Path),
    ends: (&str, &str, &str),
    second_pass: bool,
) -> Result<IsolatedMerge, Bail> {
    let (git_dir, root, common_dir): (&Path, &Path, &Path) = places;
    let (head, target, reference): (&str, &str, &str) = ends;
    let made: Result<StoppedMerge, String> = stop_beside_staged_work(&TheMergeToStop {
        context,
        git_dir,
        common_dir,
        root,
        head,
        target,
        reference,
        region: input.command.region(),
    });
    return match made {
        Ok(StoppedMerge::Stopped {
            code,
            stdout,
            stderr,
        }) => Ok(IsolatedMerge::Stopped {
            code,
            stdout,
            stderr,
            second_pass,
        }),
        Ok(StoppedMerge::BranchMoved) => Err(Bail::Again(String::from(
            "the branch or the checkout changed while the merge was being prepared",
        ))),
        Ok(StoppedMerge::NotMade(reason)) | Err(reason) => Err(refused(
            2,
            format!(
                "monochromatic-git-policy-cli: git merge {reference}: the conflict could not be recorded beside the staged files: {reason}\n"
            ),
        )),
    };
}

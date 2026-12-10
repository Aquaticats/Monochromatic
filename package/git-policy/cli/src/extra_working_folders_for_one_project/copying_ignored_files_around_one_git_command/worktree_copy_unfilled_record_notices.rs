//! What:
//! The line that names one worktree a copy gave up on,
//! and the sentence that says whether anything of this release tries that copy again.
//! Why:
//! One copy can leave records named after its journal and after its claim,
//! and each command that runs the recovery there prints one line about the worktree rather than one per file;
//! the words of that line belong to the record's meaning and to nothing else,
//! so they live beside the record and are written once.
//!
//! In TS you'd write (pseudocode):
//! ```ts `${shown} holds less than ${source} ignores:
//! the ignored-state copy ended before it finished (${reason}).` ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::{
    Ended,
    UnfilledCopy,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

/// What:
/// The line that names one worktree as one a copy gave up on,
/// with the way to have its ignored state made that loses nothing,
/// what a forced removal discards,
/// and the next command that tries the copy again when one does.
/// Why:
/// The person needs the worktree,
/// the source that still holds what is missing,
/// and what ended the copy;
/// a worktree Git moved stands at a path the record never wrote,
/// and every command run in that worktree must name the path it stands at now.
/// Reading the files back from the source changes nothing in either worktree,
/// so it comes before any removal:
/// `git worktree remove --force` discards every change not committed there and every file it does not track,
/// which is work of the person's the copy never touched.
/// A copy a command of this release will try again says so and names no removal at all,
/// because waiting costs nothing and the next command may succeed.
/// An add line with `-b` cannot be run again after a removal,
/// because the removal leaves the branch and the branch then exists:
/// so the line names one to add without `-b`,
/// rather than the same line again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unfilledNotice({ copy }); // `monochromatic-git-policy-cli: ${shown} holds less than ${source} ignores: the ignored-state copy ended before it finished (${reason}).`
/// ```
pub(crate) fn unfilled_notice(
    copy: &UnfilledCopy,
    worktree: &Path,
) -> String {
    let shown: String = quote(worktree.to_string_lossy().as_ref());
    let source: String = quote(copy.source.to_string_lossy().as_ref());
    let commands_destination: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
            worktree.as_os_str().as_bytes(),
        );
    let head: String = format!(
        "monochromatic-git-policy-cli: {shown} holds less than {source} ignores: the ignored-state copy ended before it finished ({}). Nothing in that worktree was changed by this command, and the files it did not receive are still in {source}.",
        copy.reason
    );
    // What: the sentence this record's own answer makes true.
    // Why: a copy nothing tries again needs a way that loses nothing, and one the next command tries again needs only
    // patience.
    return match copy.ended {
        Ended::TheNextCommandTriesIt => format!(
            "{head} The next command run in {shown} tries that copy again, so nothing has to be removed: copying what is missing from {source} into {shown} by hand loses nothing either, and this program never replaces a file you put there. This line comes again from every command run in that worktree until it holds that ignored state or is removed."
        ),
        Ended::NothingTriesItAgain | Ended::AnEarlierReleaseWroteIt => format!(
            "{head} Copying what is missing from {source} into {shown} by hand loses nothing, and this program never replaces a file you put there. {hand_off} `git worktree remove --force {commands_destination}` removes that worktree together with every change you have not committed there and every file it does not track, so copy anything you want to keep out of it first: the branch it was on is not removed, so add a worktree for that branch again with the same `git worktree add` line minus `-b`, which copies the ignored state afresh. This line comes again from every command run in that worktree until it is removed or replaced.",
            hand_off = hand_off_sentence(copy.ended)
        ),
    };
}

/// What:
/// The sentence that says whether anything of this release tries a copy again,
/// for the two records whose line speaks of a removal.
/// Why:
/// A record the ceiling stopped says why no attempt follows;
/// a record an earlier release wrote says why this release cannot finish it,
/// and a person who expects the next command to try would wait for a line that never changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = ended === 'nothing-tries-it-again' ? 'No later command of this program tries that copy again: a copy that could not finish within its ceiling would stop at the same bound.' : 'This record was written by an earlier release of this program, and no command of this one finishes the copy it names.';
/// ```
fn hand_off_sentence(ended: Ended) -> &'static str {
    // What: the sentence each of the two answers adds before the removal.
    // Why: the removal is the only way left in both, and the difference is what a reader would otherwise wait for.
    return match ended {
        Ended::NothingTriesItAgain => {
            "No later command of this program tries that copy again: one that could not finish within its ceiling would stop at the same bound."
        }
        Ended::AnEarlierReleaseWroteIt | Ended::TheNextCommandTriesIt => {
            "This record was written by an earlier release of this program, and no command of this one finishes the copy it names."
        }
    };
}

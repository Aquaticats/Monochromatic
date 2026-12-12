//! What:
//!  The answer for a `git worktree remove` whose worktree and registration are gone before Git is started for it,
//!  though this command planned the removal while the worktree stood.
//! Why:
//!  A landed worktree's removal is handed to the commit service,
//!  which removes it in its own round with Git,
//!  and another command of the repository can remove one too,
//!  so the worktree a removal was planned for can be gone by the time that removal would start Git.
//!  Git then answers `fatal: '<path>' is not a working tree` and exits 128,
//!  which is the failure of a removal that happened:
//!  issue 6648.
//!  A forwarded Git's standard error is the caller's own stream,
//!  so a line it wrote cannot be unsaid;
//!  the answer is therefore made before Git is started,
//!  and only where the state is the removal the person asked for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const served = theRemovalIsAlreadyTheState(facts); // undefined: Git runs as it did
//! ```

/// How one forwarded run ended,
/// and the two directories a repository's removals read.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// The facts a forwarded invocation carries,
/// whose remove plan says that this command is a `git worktree remove` the wrapper serves.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    CopyFacts,
    RemovePlan,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::common_directory;
/// What a served invocation answered,
/// and whether the caller still owes a look at the name a removal freed.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer;
/// The writing of one line to this command's standard error.
use std::io::Write;
/// A borrowed file-system path,
/// whose sibling `PathBuf` owns one.
use std::path::Path;

/// What:
///  Whether the name holds nothing at all,
///  told apart from a name whose state cannot be read.
/// Why:
///  `Path::exists` answers false for a name that cannot be read and for a link that dangles,
///  so a removal could be called finished over a folder that still stands;
///  only the kernel's own "no such file or directory" is the absence this answer rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsNothing(path: string): boolean { try { lstatSync(path); return false; } catch (e) { return e.code === 'ENOENT'; } }
/// ```
fn holds_nothing(path: &Path) -> bool {
    // `symlink_metadata` reads the name itself and follows no link, so a link that dangles is a name that stands.
    return match std::fs::symlink_metadata(path) {
        Ok(_something_stands) => false,
        // What: the reading's own answer, kept apart from "a name that cannot be read".
        // Why:  only "no such file or directory" proves the name free; every other failure leaves the removal to Git.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return e.code === 'ENOENT';
        // ```
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
}

/// What:
///  Whether this repository's list of registrations certainly holds no worktree at the target.
/// Why:
///  A list that cannot be read is no answer at all,
///  and answering "no registration" for it would let a removal be called finished over a registration that stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRegistrationNames(commonDir: string, target: string): boolean { return aRegistrationNamesExactly(commonDir, target) === false; }
/// ```
fn no_registration_names(
    common_dir: &Path,
    target: &Path,
) -> bool {
    // What: `matches!` asks whether the reading answered a certain "no", and nothing else.
    // Why:  `Ok(true)` and every `Err` are both "not certainly no", and each of them leaves the removal to Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return aRegistrationNamesExactly(commonDir, target) === false;
    // ```
    return matches!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::a_registration_names_exactly(common_dir, target),
        Ok(false)
    );
}

/// What:
///  The one line this command prints when the removal it was asked for had already happened.
/// Why:
///  The person asked for a removal and reads a success,
///  so the line has to say that this command removed nothing,
///  which worktree is gone,
///  and what took it,
///  or the success would read as this command's own walk of the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = `nothing was removed here: the worktree ${target} is gone ...`;
/// ```
pub(super) fn nothing_left_to_remove_notice(target: &Path) -> String {
    // What: `format!` builds the line, and `display()` writes the path as text a person can read.
    // Why:  one line, no newline of its own, because the command prints exactly this and one ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `monochromatic-git-policy-cli: nothing was removed here: the worktree ${target} ...`;
    // ```
    return format!(
        "monochromatic-git-policy-cli: nothing was removed here: the worktree {} is gone and this repository registers no worktree there, so the removal this command was asked for had already happened (the commit service of this repository removes a landed worktree in its own round, and another command of the repository can remove one sooner).",
        target.display()
    );
}

/// What:
///  The one notice an observed removal can give when another command took both the registration and the folder.
/// Why:
///  A broken link still occupies a name.
///  An unreadable registry or folder proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (noRegistrationNames(common, target) && absentEvenAsALink(target)) return notice(target);
/// ```
pub(super) fn notice_if_both_names_are_gone(
    common_dir: &Path,
    target: &Path,
) -> Option<String> {
    if !common_dir.is_dir() || !no_registration_names(common_dir, target) || !holds_nothing(target)
    {
        return None;
    }
    return Some(nothing_left_to_remove_notice(target));
}
/// What:
/// Check the two names only when the post-audit repository matches the one that held the worktree.
/// Why:
/// An absent repository or a changed one cannot confirm that this command's removal already happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (observed && observed.repository === common) return noticeIfBothNamesAreGone(common, observed.target);
/// ```
#[cfg(unix)]
pub(super) fn notice_after_the_audit(
    observed: Option<(std::path::PathBuf, std::path::PathBuf)>,
    common: Option<&Path>,
) -> Option<String> {
    let (repository, target) = observed?;
    if common? != repository.as_path() {
        return None;
    }
    return notice_if_both_names_are_gone(repository.as_path(), target.as_path());
}

/// What:
///  The answer for one removal whose worktree and registration are gone already,
///  or nothing when Git must run as it did.
/// Why:
///  The two conditions are the state Git's own removal calls finished:
///  no registration of this repository names the worktree,
///  and the name holds nothing.
///  A folder that still stands is not that state,
///  and neither is a registration that still stands:
///  Git empties such a registration itself and answers zero,
///  so an answer made here would leave a registration naming nothing for ever.
///  Neither condition is read as absent on a reading that failed:
///  a name or a registration list that cannot be read leaves the removal to Git,
///  whose own words say what it found.
///  The answer keeps the look at the freed name open,
///  because this step proved the name free once and a program of this wrapper may write it back after that,
///  which is the same look every removal Git performs is followed by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRemovalIsAlreadyTheState(facts: CopyFacts): ServedAnswer | undefined;
/// ```
pub(super) fn the_removal_is_already_the_state(facts: &CopyFacts) -> Option<ServedAnswer> {
    // What: `?` on `Option` returns from this function with nothing when the plan holds no removal.
    // Why:  every other forwarded command keeps the run it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = facts.removePlan; if (!plan) return undefined;
    // ```
    let plan: &RemovePlan = facts.remove_plan.as_ref()?;
    // What: the common directory of the repository this command runs in, or nothing for a command outside one.
    // Why:  the registrations are listed under it, and a command without it keeps the run it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonDir = commonDirectory(facts.identity); if (!commonDir) return undefined;
    // ```
    let common_dir: &Path = common_directory(&facts.identity)?;
    // Exact terminal output: the person asked for a removal that had already happened, and the one line says which
    // worktree is gone and that this command removed nothing.
    let notice: String = notice_if_both_names_are_gone(common_dir, plan.target.as_path())?;
    let _written = writeln!(std::io::stderr(), "{notice}");
    // What: the success of a removal that had already happened, marked as an answer that still owes the look at the
    //       name it freed, because Git did not look at it and a writer may have put something back.
    // Why:  the caller looks once and judges whatever stands there, as it does after every removal Git performed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withTheNameOpen({ kind: 'ran', code: 0 });
    // ```
    return Some(ServedAnswer::with_the_name_open(ForwardedRun::Ran(0)));
}

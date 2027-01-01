//! What:
//!     the record written before real Git removes a worktree a person named,
//!     and the ending after Git.
//! Why:
//!     Every typed removal that real Git carries out ends the same way:
//!     what Git left of the folder is deleted by the command that ran it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removal = beforeGit(commonDir, target);
//! const ran = runGit();
//! return afterGit(removal, ran);
//! ```

/// Import the record written before Git and the look after it.
/// What:
///     `before_git_removes` writes the record and `after_git_removed` deletes what Git left.
/// Why:
///     They are the same for a typed removal and the commit service's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as immediate from './finishesWhatGitLeft';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::{
    HandedToGit,
    WhatGitLeft,
    after_git_removed,
    before_git_removes,
    finished_line,
};
/// Import the exit status of a failure of the program's own work.
/// What:
///     `ENGINE_FAILURE_EXIT_CODE` is the status a command ends with when the program could not finish what it set out to do.
/// Why:
///     A removal that left something is not a success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENGINE_FAILURE_EXIT_CODE } from './anEngineFailureExitCode';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Import how a forwarded Git ended.
/// What:
///     `ForwardedRun` is the exit status,
/// signal or refusal of one forwarded command.
/// Why:
///     A removal that was finished here ends with success,
/// whatever Git answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ForwardedRun } from './finishedCommand';
/// ```
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Import the trait that lets `writeln!` write to a stream.
/// What:
///     `Write` is the standard library's interface of everything bytes can be written to.
/// Why:
///     The lines go to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stderr.write
/// ```
use std::io::Write;
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one (the siblings are `&str` and `String`).
/// Why:
///     A repository and a worktree are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     one typed removal Git is about to carry out:
///     the repository and the record.
///     `PathBuf` and not `&Path`:
///     the value outlives the borrow of the command's facts.
/// Why:
///     The look after Git needs both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TypedRemoval = { commonDir: string; handed: HandedToGit };
/// ```
pub(super) struct TypedRemoval {
    /// The repository's common Git directory.
    common_dir: PathBuf,
    /// The record on disk.
    handed: HandedToGit,
}

/// What:
///     write the record where the command names a repository and a worktree.
///     `Option<&Path>` is a borrowed path that may be absent;
///     the answer is absent where there is nothing to remember.
/// Why:
///     It must be on disk before Git can end the registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeGit(commonDir?: string, target?: string): TypedRemoval | undefined
/// ```
pub(super) fn before_a_typed_removal(
    common_dir: Option<&Path>,
    target: Option<&Path>,
) -> Option<TypedRemoval> {
    // What:     `?` returns `None` at once when the value before it is absent.
    // Why:      A command that names no worktree removes none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (commonDir === undefined || target === undefined) return undefined;
    // ```
    let common: &Path = common_dir?;
    let handed: HandedToGit = before_git_removes(common, target?)?;
    // What:     `Some(..)` is the present form of `Option`; `.to_path_buf()` copies the borrowed path into an owned one.
    // Why:      The record travels past the run of Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { commonDir, handed };
    // ```
    return Some(TypedRemoval {
        common_dir: common.to_path_buf(),
        handed,
    });
}

/// What:
///     delete what Git left,
///     say what happened,
///     and answer how the command ends.
/// Why:
///     A removal finished here succeeded;
///     one that left something ends with a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterGit(removal: TypedRemoval | undefined, ran: ForwardedRun): ForwardedRun
/// ```
pub(super) fn after_a_typed_removal(
    removal: Option<TypedRemoval>,
    ran: ForwardedRun,
) -> ForwardedRun {
    // What:     `let Some(..) = .. else` takes the present value or leaves through the `else` branch.
    // Why:      With nothing recorded there is nothing to look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (removal === undefined) return ran;
    // ```
    let Some(under_way) = removal else {
        return ran;
    };
    // `match` picks the words and the status for what was found.
    return match after_git_removed(under_way.common_dir.as_path(), &under_way.handed) {
        WhatGitLeft::Nothing => ran,
        WhatGitLeft::Finished => {
            let _written = writeln!(
                std::io::stderr(),
                "{}",
                finished_line(under_way.handed.target.as_path())
            );
            ForwardedRun::Ran(0)
        }
        WhatGitLeft::Stays(report) => {
            let _written = writeln!(std::io::stderr(), "{report}");
            // What:     `match` on the status Git ended with; `ForwardedRun::Ran(0)` is success and every other value is
            //           already a failure of its own.
            // Why:      A removal that left something is no success, whatever Git answered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ran.status === 0 ? { status: ENGINE_FAILURE_EXIT_CODE } : ran;
            // ```
            match ran {
                ForwardedRun::Ran(0) => ForwardedRun::Ran(ENGINE_FAILURE_EXIT_CODE),
                failed => failed,
            }
        }
    };
}

/// The ending's tests stay out of the release executable.
#[cfg(test)]
#[path = "a_typed_removal_and_what_git_leaves_of_it_tests.rs"]
mod tests;

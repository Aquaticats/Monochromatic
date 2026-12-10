//! What:
//!  The two commands a message prints for a worktree an interrupted `git worktree add` left:
//!  the one that finishes
//!  its checkout and the one that removes it.
//! Why:
//!  Both the settlement of an interrupted add and the placement ladder that could not complete a
//!  checkout print them,
//!  and one owner keeps the two messages saying the same thing.
//!  `git reset --hard` alone does not run there:
//!  a
//!  worktree whose checkout never ran reads as a worktree holding uncommitted changes,
//!  so
//!  `linked-worktree-only` refuses a hard reset in it and the person who pasted the printed line was
//!  refused again.
//!  The finish command therefore names that policy's hatch,
//!  and it carries `--no-recurse-submodules` exactly as the ladder's own checkout does
//!  (`worktree_ladder_finish.rs`):
//!  with `submodule.recurse` set,
//! Git's reset of a worktree that never ran its checkout stops at
//!  "fatal:
//! gitfile does not point to a valid repository:
//! .git"
//!  and leaves the checkout half done.
//!  The sentence says what the
//!  reset discards.
//!  The path is quoted the way a shell reads it back,
//!  because the person pastes the line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finishAndRemove('/tmp/half') => ['git -C /tmp/half reset --no-enforce-worktree --hard --no-recurse-submodules',
//! //   'git worktree remove --force /tmp/half']
//! ```

use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::WORKTREE_ENFORCEMENT_ESCAPE_HATCH;
/// `as_bytes` on an `OsStr`,
/// which the shell quoting reads.
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// What:
///  The command that completes the checkout,
///  and the one that removes the worktree,
///  each already quoted for the shell.
/// Why:
///   A control runs the printed text,
///  so the words and the messages come from one place.
///  The reset is the ladder's own checkout step
///  (`reset --hard --no-recurse-submodules`) with the guard's hatch after the subcommand,
///  because a setting of the person's that makes Git recurse into submodules
///  fails the checkout of a worktree whose submodules were never initialized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishAndRemove(destination: string): [string, string];
/// ```
pub fn finish_and_remove(destination: &Path) -> (String, String) {
    // The path is read by the person's shell, so it is quoted the way a shell reads a word back, not the way JSON
    // spells a string: `$bucket` and a backquote inside double quotes would be expanded by the shell that runs `rm`.
    let shown: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(destination.as_os_str().as_bytes());
    // `--no-recurse-submodules` is the ladder's own checkout step (`worktree_ladder_finish.rs`): with `submodule.recurse`
    // set, Git's reset of a worktree whose checkout never ran dies in "could not reset submodule index" and leaves staged
    // deletions behind, which is the failure of the remedy this command is.
    let finish: String = format!(
        "git -C {shown} reset {WORKTREE_ENFORCEMENT_ESCAPE_HATCH} --hard --no-recurse-submodules"
    );
    // What: the removal's operand part: the word that ends Git's options and then the path as a shell reads it back.
    // Why:  a worktree folder may begin with a dash, and Git reads such a word as an option without the mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operand = operandAfterTheEndOfOptions(destination);
    // ```
    let operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        destination.as_os_str().as_bytes(),
    );
    let remove: String = format!("git worktree remove --force {operand}");
    return (finish, remove);
}

/// What:
///  The sentence both messages print after their own words.
/// Why:
///   It says what finishes the checkout,
///  what that discards,
///  why the guard has to be told,
///  and what removes
///  the worktree instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finishOrRemoveSentence('/tmp/half');
/// // '`git -C /tmp/half reset --no-enforce-worktree --hard --no-recurse-submodules` completes its checkout, ...'
/// ```
pub fn finish_or_remove_sentence(destination: &Path) -> String {
    let (finish, remove): (String, String) = finish_and_remove(destination);
    return format!(
        "`{finish}` completes its checkout, discarding whatever that worktree holds (the wrapper's worktree guard \
         refuses a hard reset in a worktree that holds uncommitted changes, which a checkout that never ran reads as, \
         unless {WORKTREE_ENFORCEMENT_ESCAPE_HATCH} is given), and `{remove}` removes it with everything in it, \
         so copy out anything you wrote there first."
    );
}

/// The words and the quoting of both commands,
/// and what the sentence says they do.
#[cfg(test)]
#[path = "worktree_finish_commands_tests.rs"]
mod tests;

/// The control that proves the removal sentence's quotation with a real Git,
/// which runs the command this file prints and reads back the worktree it removed.
#[cfg(test)]
#[path = "a_real_git_removes_the_worktree_the_mark_names_tests.rs"]
mod a_real_git_removes_the_worktree_the_mark_names_tests;

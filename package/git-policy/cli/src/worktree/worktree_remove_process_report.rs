//! What:
//!  The report of a removal refused because a process is working in the worktree.
//! Why:
//!  A person has to know which program to stop before the folder it stands in goes,
//!  and this command's own process is one of the answers:
//!  a removal typed from inside the worktree keeps that worktree too,
//!  because this release reads the command's own process like every other one
//!  (`worktree_process_inside.rs`).
//!  It lives apart from the other reports because that file reached the repository's line ceiling
//!  with it in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! aProcessWorkingInTheWorktreeReport('/x', 'process 4242 is working in it') // the refusal's words
//! ```

use std::path::Path;

/// What:
///  The report of a removal refused because a process is working in the worktree.
/// Why:
///   A person has to know which program to stop before the folder it stands in goes,
///  and this command's own process is one of the answers:
///  a removal typed from inside the worktree keeps that worktree too,
///  because this release reads the command's own process like every other one
///  (`worktree_process_inside.rs`).
///   The way on names the force,
///  which is the same decision a person makes when they pass it to real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aProcessWorkingInTheWorktreeReport('/x', 'process 4242 is working in it') // the refusal's words
/// ```
pub(crate) fn a_process_working_in_the_worktree_report(
    target: &Path,
    why: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: refusing to remove the worktree {target}: {why}, so the removal would delete \
         the folder that program is working in and the program would fail the moment it opened a file. Nothing was \
         removed. Stop that program, or run the command from a folder outside the worktree, and run it again; a removal \
         that must take the folder anyway passes `--force`, which deletes the worktree whatever it holds, exactly as \
         real Git does.",
        target = target.display(),
        why = why
    );
}

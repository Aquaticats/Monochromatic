//! What:
//!  The report of a removal refused because a process is working in the worktree.
//! Why:
//!  A person has to know which program to stop before the folder it stands in goes,
//!  and this command's own process is one of the answers:
//!  a removal typed from inside the worktree keeps that worktree too,
//!  because this release reads the command's own process like every other one
//!  (`worktree_process_inside.rs`).
//!  It lives apart from the other reports because that file reached the repository's line ceiling with it in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! aProcessWorkingInTheWorktreeReport('/x', 'process 4242 is working in it') // the refusal's words
//! ```

use std::path::Path;

/// What:
///  The report of a removal refused because one or more processes are working in the worktree,
///  said about the one when one keeps it and about the several when several do.
/// Why:
///   A person has to know which program to stop before the folder it stands in goes,
///  and this command's own process is one of the answers:
///  a removal typed from inside the worktree keeps that worktree too,
///  because this release reads the command's own process like every other one
///  (`worktree_process_inside.rs`).
///   The words around the reason agree with the number of processes the reason names,
///  which is why `how_many` is a parameter:
///  `why` already names each of them,
///  and a singular sentence beside five numbers would read as one program.
///   The way on names the force,
///  which is the same decision a person makes when they pass it to real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aProcessWorkingInTheWorktreeReport('/x', 'process 4242 is working in it', 1) // the refusal's words
/// ```
pub(crate) fn a_process_working_in_the_worktree_report(
    target: &Path,
    why: &str,
    how_many: usize,
) -> String {
    // What: the words one process is described by, which are the words a person read before several were named.
    // Why:  one process is the usual state, and its sentence is the one every control of this refusal asserts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (howMany === 1) return `monochromatic-git-policy-cli: refusing to remove the worktree ${target}: ${why}, ...`;
    // ```
    if how_many == 1 {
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
    // What: the same sentence about several processes.
    // Why:  a person reads several number in the reason, so every noun and verb beside them has to agree with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `monochromatic-git-policy-cli: refusing to remove the worktree ${target}: ${why}, so the removal would delete ...`;
    // ```
    return format!(
        "monochromatic-git-policy-cli: refusing to remove the worktree {target}: {why}, so the removal would delete \
         the folders those programs are working in and they would fail the moment they opened a file. Nothing was \
         removed. Stop those programs, or run the command from a folder outside the worktree, and run it again; a removal \
         that must take the folder anyway passes `--force`, which deletes the worktree whatever it holds, exactly as \
         real Git does.",
        target = target.display(),
        why = why
    );
}

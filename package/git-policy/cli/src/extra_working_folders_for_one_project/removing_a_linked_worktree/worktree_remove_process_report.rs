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
///  `why` names them or counts them,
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
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside_answers::a_process_working_in_the_worktree_report(
        target,
        why,
        how_many,
    );
}

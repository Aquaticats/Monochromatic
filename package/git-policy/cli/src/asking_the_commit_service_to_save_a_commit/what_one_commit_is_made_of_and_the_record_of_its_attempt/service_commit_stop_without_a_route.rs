//! What:
//!  The stop a commit gives when its worktree has no route to the commit service.
//! Why:
//!  The route's absence is decided in `service_route.rs` and this is what a person reads of each cause,
//!  and it sits in a file of its own because the steps of a service commit's command line are at the line limit the
//!  repository linter enforces (`rust/max-lines`).
//!  Each cause is a different thing a person does next,
//!  and none of them is about a service manager:
//!  a session that names neither a runtime directory nor a home has nowhere of its own to put an address,
//!  a Git directory that cannot be resolved (a link to a drive that is not mounted) names no service instance,
//!  and a program that is not a file starts no server.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stop = refusalWithoutRoute({ kind: 'no-runtime-directory' }, gitDir, program);
//! ```

/// Import the stop a command ends with.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::NoRoute;
/// Import the cause the route names,
/// and the one reader of a Git directory that cannot be resolved.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::try_instance_of;
/// Import the borrowed path a Git directory and a program are named with.
use std::path::Path;

/// What:
///  The stop for a worktree that has no route to a service.
/// Why:
///  Each cause is named in its own words,
///  because each is a different thing a person does next:
///  a session that names neither a runtime directory nor a home has nowhere of its own to put an address,
///  a Git directory that cannot be resolved (a link to a drive that is not mounted) names no service instance,
///  and a program that is not a file starts no server.
///  A session that has a place of its own and a program always has a route,
///  because the wrapper starts the server itself,
///  so no absence here is a statement about a service manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = refusalWithoutRoute(reason, gitDir, program);
/// ```
pub(crate) fn refusal_without_route(
    reason: NoRoute,
    git_dir: &Path,
    program: Option<&Path>,
) -> TransactionStop {
    return match reason {
        NoRoute::GitDirectoryUnresolvable => TransactionStop::Message(format!(
            "{}, so this commit was not made and nothing was written. If the repository is on a drive that is not mounted, \
             mount it and run the commit again.",
            try_instance_of(git_dir).err().map_or_else(
                || {
                    return String::from("the worktree's Git directory cannot be resolved");
                },
                |unreachable| {
                    return unreachable.to_string();
                }
            )
        )),
        // What: No program of this command's own is a file, so the service cannot be started from it.
        // Why:  A person reads which program, so a wrapper that was deleted, replaced or copied to a path that is not a
        //       file is named rather than mistaken for an account without user services.
        NoRoute::ProgramIsNoFile => TransactionStop::Message(format!(
            "the program this command runs is not a file that can be started ({}), so the commit service of this worktree \
             cannot be started and this commit was not made. Run the commit again from the path the wrapper is installed at.",
            program.map_or_else(
                || {
                    return String::from("no program was remembered");
                },
                |named| {
                    return named.display().to_string();
                }
            )
        )),
        // What: A session with no runtime directory and no home has nowhere of its own to put an address.
        // Why:  The sentence names the two places a person can give the command and never a service manager, because a
        //       manager is no condition of a service this wrapper starts itself.
        NoRoute::NoRuntimeDirectory => TransactionStop::Message(String::from(
            "this session names neither a runtime directory nor a home directory, so the commit service of this worktree \
             has nowhere of its own to keep its socket and this commit was not made. Set XDG_RUNTIME_DIR to a directory \
             this account can write, or run the commit as an account with a home directory, and run it again.",
        )),
    };
}

/// Controls of the stop for a worktree without a route.
#[cfg(test)]
#[path = "service_commit_stop_without_a_route_tests.rs"]
mod tests;

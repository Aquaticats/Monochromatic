//! What:
//!  The push of a merge that integrated a lost race:
//!  the command it is,
//!  built for the top level to plan and run.
//! Why:
//!  The merge push must pass every gate a typed `git push` passes,
//! so the policies read the integrated result.
//!  An earlier version started the wrapper's own executable with a marker variable to get those gates;
//! the wrapper
//!  never starts itself,
//! so the same planning (`plan_invocation`) runs in this process,
//! with the marker set only
//!  in the environment handed to the planner,
//! never in the process environment.
//!  Only the top level runs a command,
//!  so this file builds the command and hands it up,
//!  and the marker stops that planned push from stacking again
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const command = { arguments: ['push', ...tokens, remote, `${mergeOid}:${ref}`], environment: { ...env, CLI_GIT_PUSHED_FOR_A_MERGE: '1' } };
//! return command; // the top level plans and runs it
//! ```

/// The command a step hands the top level to run next.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_command_to_run_next::NextCommand;
/// Where the merge is published.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination;
/// The coordinator's Git and its error type.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The pushes run as children.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::typed_push_that_lost_a_race::STACKED_PUSH_MARKER;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;

/// What:
///  The environment handed to the planner:
/// the coordinator's complete environment with the stacking marker set once.
/// Why:
///   A marker the caller already had must not appear twice,
/// because the first entry would win a lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ ...environment, CLI_GIT_PUSHED_FOR_A_MERGE: '1' })
/// ```
fn marked_environment(environment: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    let mut marked: Vec<(OsString, OsString)> = Vec::new();
    for pair in environment {
        if pair.0.as_os_str() != STACKED_PUSH_MARKER {
            marked.push(pair.clone());
        }
    }
    marked.push((OsString::from(STACKED_PUSH_MARKER), OsString::from("1")));
    return marked;
}

/// What:
///  The command that pushes a merge through the push gates of this process:
///  Git's own word,
///  the person's push options,
///  then the remote and the merge's refspec,
///  with the stacking marker in the environment.
/// Why:
///   The status of that push is what the stacking loop reads,
/// which is Git's own output and status,
///  and it is the top level that runs the command,
///  so nothing of this file plans or starts anything.
///  The start directory is not carried here:
///  the top level reads this process's own fact for the command it runs,
///  as it does for every command a step hands up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatedMergePush(git, globalPrefix, tokens, destination, mergeOid): NextCommand
/// ```
pub(crate) fn gated_merge_push(
    git: &PushGit,
    global_prefix: &[OsString],
    tokens: &[OsString],
    destination: &Destination,
    merge_oid: &str,
) -> NextCommand {
    let mut arguments: Vec<OsString> = global_prefix.to_vec();
    arguments.push(OsString::from("push"));
    arguments.extend(tokens.iter().cloned());
    arguments.push(OsString::from(destination.remote.as_str()));
    arguments.push(OsString::from(format!(
        "{merge_oid}:{}",
        destination.merge_ref
    )));
    let environment: Vec<(OsString, OsString)> = marked_environment(git.environment.as_slice());
    return NextCommand {
        arguments,
        environment,
    };
}

//! What:
//!  The action one invocation planned, performed:
//!  become Git,
//!  run Git as a child,
//!  hand a step up,
//!  or write a report and end.
//! Why:
//!  `entry.rs` decides what an invocation is;
//!  this file makes that decision happen,
//!  and it is the only place that does,
//!  so a command a step hands up is performed by the same arms a person's command is
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runTheAction(action: Action, how: HowItRuns): Ending
//! ```

/// The second measurement of an abort or a skip,
/// owed immediately before Git starts.
use crate::abort_recheck::recheck_before_the_command;
/// What the executable must do for one invocation.
use crate::action::{
    Action,
    REJECTED_EXIT_CODE,
};
/// The status a usage, configuration or wrapper failure ends with.
use crate::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// The report a command that stops without running its request writes.
use crate::exit_report_written::write_exit;
/// Beginning a real Git as this process, with the arguments and the overlay given.
use crate::forwarding::replace_process_with_real_git;
/// The coordinated run,
/// which is a step of its own.
use crate::index_writer_forward_step::a_coordinated_run_started;
/// The steps a forwarded, settled and announced command end in,
/// and the one writer every diagnostic line of this file goes through.
use crate::invocation::entry_run_forwarded_actions::{
    finish_forwarded,
    run_announced,
    write_stream,
};
/// The marker a push of an integrated merge carries,
/// which Git and its hooks see.
use crate::push_stacking::STACKED_PUSH_MARKER;
/// The push that may stack,
/// which is a step of its own.
use crate::the_stacking_of_a_failed_push::StackingState;
/// What a step answers the loop with,
/// and how a command it handed up is run.
use crate::what_the_top_level_does_next::what_a_step_answers::{
    Ending,
    HowItRuns,
    Pending,
};
/// A settled or plain run of the forwarded command,
/// and how it ended.
use crate::worktree_copy_forward::{
    ForwardedRun,
    run_forwarded_git,
};
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
use std::path::Path;

/// What:
///  The status of a forwarded run a step handed up:
///  the child's own code,
///  the code of a death by a signal,
///  or the code of a failure after its message is written.
/// Why:
///   The step that handed the command up reads this status and cannot see the run,
///  so a death by a signal is a status here and not the wrapper's own ending:
///  a merge push killed by a signal leaves the stacking loop to report it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusOfForwarded(run: ForwardedRun): number
/// ```
fn status_of_forwarded(run: ForwardedRun) -> i32 {
    return match run {
        ForwardedRun::Ran(code) => code,
        // A push the person's Git was killed in keeps a status of its own here: what the stacked run needs is whether the
        //  push failed, and a shell's report of the death is 128 + the signal.
        ForwardedRun::Killed(signal) => crate::forwarding::SIGNAL_EXIT_BASE + signal,
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            code
        }
    };
}

/// What:
///  The overlay a command a step handed up runs with:
///  what the planner asked for and the marker of a push of an integrated merge.
/// Why:
///   Git and its hooks must see the marker, as they did when the merge push was a separate process,
///  and the child inherits this process's environment rather than the marked one the planner read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overlay = [...askedFor, [CLI_GIT_STACKED_PUSH, '1']];
/// ```
fn overlay_with_the_marker(mut overlay: Vec<(OsString, OsString)>) -> Vec<(OsString, OsString)> {
    overlay.push((OsString::from(STACKED_PUSH_MARKER), OsString::from("1")));
    return overlay;
}

/// What:
///  Become real Git,
///  or report why this process could not.
/// Why:
///   A plain forward is the process replacement a person's command has always been,
///  and a Git that cannot be started is one report in every arm that starts one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeGit(realGit, arguments, overlay): number { try { exec(realGit, arguments, overlay); } catch (e) { report(e); } return ENGINE_FAILURE_EXIT_CODE; }
/// ```
fn become_git(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> i32 {
    let error: std::io::Error = replace_process_with_real_git(real_git, arguments, overlay);
    write_stream(
        &mut std::io::stderr(),
        format!(
            "monochromatic-git-policy-cli: cannot start {}: {error}. Hint: if you moved or upgraded Git, check that the file exists and is executable with `ls -l {}`, \
             then reinstall Git or the wrapper; no Git command ran.\n",
            real_git.display(),
            real_git.display()
        )
        .as_str(),
    );
    return ENGINE_FAILURE_EXIT_CODE;
}

/// What:
///  Perform the action one invocation planned,
///  and say whether it ended or handed a step up.
/// Why:
///   Every arm is the one a person's own command takes,
///  and the only difference the loop's two ways of running a command make is in a plain forward:
///  keeping the wrapper alive means running it as a child and answering its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheAction(action: Action, how: HowItRuns): Ending
/// ```
pub(crate) fn run_the_action(
    action: Action,
    how: HowItRuns,
) -> Ending {
    return match action {
        Action::Forward {
            real_git,
            arguments,
            overlay,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            if how == HowItRuns::KeepingTheWrapperAlive {
                return Ending::Done(status_of_forwarded(run_forwarded_git(
                    real_git.as_path(),
                    arguments.as_slice(),
                    overlay_with_the_marker(overlay).as_slice(),
                    None,
                )));
            }
            // The second measurement of an abort or a skip, immediately before the command the person typed:
            //  work that appeared after the policy pass stops the command here, and nothing was changed.
            let refusal: Option<String> = recheck_before_the_command();
            if let Some(text) = refusal.as_deref() {
                write_stream(&mut std::io::stderr(), text);
                return Ending::Done(REJECTED_EXIT_CODE);
            }
            // What: A typed network command whose remote ssh carries relays Git's error stream and names the next step
            //       after a refusal; every other command keeps the process replacement it has today.
            // Why:  Only a command ssh carries is relayed
            //       (`doc/decision/cli-git-typed-network-command-relays-at-a-new-host-key.md`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relayed = relayWhenSshCarries(git, argv, env, 'person');
            // if (relayed?.ran !== undefined) return relayed.ran; if (relayed?.error) return reportCannotStart(relayed.error);
            // ```
            #[cfg(unix)]
            match crate::typed_network_command_relay::relay_when_ssh_carries(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
                crate::hooks_off::StartOwner::Person,
            ) {
                Some(Ok(ending)) => return Ending::Done(ending.exit_code()),
                Some(Err(error)) => return Ending::Done(become_report(real_git.as_path(), &error)),
                None => {}
            }
            Ending::Done(become_git(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
            ))
        }
        Action::ForwardCoordinated {
            forward,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            // What: the coordinated run is a step, so what follows its command waits for the top level to run each command.
            // Why:  A finish of a stopped operation makes commands only the top level runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { handed: { coordinated: aCoordinatedRunStarted(forward) } };
            // ```
            Ending::Handed(Pending::Coordinated(a_coordinated_run_started(forward)))
        }
        Action::ForwardAnnounced {
            real_git,
            arguments,
            overlay,
            announcement,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            Ending::Done(run_announced(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
                announcement.as_str(),
            ))
        }
        Action::ForwardSettled {
            real_git,
            arguments,
            overlay,
            copy,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            let copy_facts = Some(&*copy);
            if how == HowItRuns::KeepingTheWrapperAlive {
                return Ending::Done(status_of_forwarded(run_forwarded_git(
                    real_git.as_path(),
                    arguments.as_slice(),
                    overlay_with_the_marker(overlay).as_slice(),
                    copy_facts,
                )));
            }
            Ending::Done(finish_forwarded(run_forwarded_git(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
                copy_facts,
            )))
        }
        Action::ForwardPush {
            forward,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            Ending::Handed(Pending::Stacking(Box::new(
                StackingState::TheCommandItself(forward),
            )))
        }
        Action::Exit {
            code,
            stdout,
            stderr,
        } => Ending::Done(write_exit(code, stdout.as_bytes(), stderr.as_bytes())),
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => Ending::Done(write_exit(code, stdout.as_slice(), stderr.as_slice())),
    };
}

/// What:
///  The one report a Git that could not be started gets,
///  whichever way this process tried to start it.
/// Why:
///   The relayed start and the process replacement fail for the same reasons,
///  and one refusal must not be worded two ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportCannotStart(git, error): number
/// ```
fn become_report(
    real_git: &Path,
    error: &std::io::Error,
) -> i32 {
    write_stream(
        &mut std::io::stderr(),
        format!(
            "monochromatic-git-policy-cli: cannot start {}: {error}. Hint: if you moved or upgraded Git, check that the file exists and is executable with `ls -l {}`, \
             then reinstall Git or the wrapper; no Git command ran.\n",
            real_git.display(),
            real_git.display()
        )
        .as_str(),
    );
    return ENGINE_FAILURE_EXIT_CODE;
}

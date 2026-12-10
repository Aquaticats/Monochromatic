//! What:
//!  Runs a forwarded index writer again when real Git lost the race for the index to the commit service,
//! instead of showing the
//!  person Git's refusal.
//! Why:
//!  The wait for the service's hold ends when the hold is released,
//! but the service may take the index again for the next
//!  landing before the writer's own Git has started (a burst of commits lands one batch after another),
//! and Git then ends with
//!  its refusal to create the index lock.
//! For the few commands that take that lock before they change anything and read no
//!  standard input,
//! running them again once the service lets go is the same command the person typed.
//! The refusal is kept in
//!  a file while this can happen and is shown only when it is final,
//! so a transient loss is never printed.
//! Every other
//!  command,
//! and a lock that a foreign program holds,
//! keep the behavior of native Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (let attempt = 0; attempt < ATTEMPTS; attempt++) { const run = await runCapturingStderr(git); if (!lostToService(run)) return show(run); await waitForServiceHold(); }
//! ```

use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::scratch_file;
/// The names the scratch places are made under,
///  which this program states and the library spells none of.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::{
    exit_code,
    git_command,
    run_real_git,
};
/// Who a real-Git start runs for:
/// this step reruns the command the person typed.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::waiting_for_the_services_hold::{
    Waited,
    foreign_holds,
    wait_for_service_hold_within,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SERVICE_HOLD_CEILING;
use std::ffi::OsString;
use std::io::{
    Read,
    Seek,
    SeekFrom,
    Write,
};
use std::path::Path;
use std::process::Stdio;

/// How many times the command is started at most while the service keeps taking the index first.
pub const ATTEMPTS: usize = 50;

/// What Git's refusal to create the index lock always names.
const LOCK_REFUSAL: &str = "index.lock";

/// The status Git dies with,
/// which is also the status of its refusal to create a lock.
const DIE_STATUS: i32 = 128;

/// Options of `git add` that change nothing about its input and read no standard input.
const ADD_OPTIONS: &[&str] = &[
    "-v",
    "-n",
    "-f",
    "-A",
    "-u",
    "-N",
    "-q",
    "--verbose",
    "--dry-run",
    "--force",
    "--all",
    "--update",
    "--intent-to-add",
    "--ignore-errors",
    "--refresh",
    "--renormalize",
    "--no-all",
    "--ignore-removal",
    "--sparse",
    "--no-warn-embedded-repo",
];

/// Options of `git rm` that read no standard input.
const REMOVE_OPTIONS: &[&str] = &[
    "-f",
    "-n",
    "-q",
    "-r",
    "--cached",
    "--force",
    "--dry-run",
    "--quiet",
    "--ignore-unmatch",
    "--sparse",
];

/// Options of `git mv` that read no standard input.
const MOVE_OPTIONS: &[&str] = &[
    "-f",
    "-k",
    "-n",
    "-v",
    "--force",
    "--dry-run",
    "--verbose",
    "--sparse",
];

/// What:
///  Whether the command is one that may be run again after it lost the index:
/// it takes the index lock before it changes
///  anything,
/// reads no standard input,
/// asks the person nothing,
/// and every option it has is one this list knows.
/// Why:
///   An unknown option,
/// an interactive form or a pathspec file could make a second run differ from the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mayRunAgain('add', ['-A', '--', 'a.txt'])
/// ```
pub fn may_run_again(
    word: &[u8],
    after_word: &[OsString],
) -> bool {
    let known: &[&str] = match word {
        b"add" => ADD_OPTIONS,
        b"rm" => REMOVE_OPTIONS,
        b"mv" => MOVE_OPTIONS,
        _ => return false,
    };
    for argument in after_word {
        let Some(text) = argument.to_str() else {
            return false;
        };
        if text == "--" {
            break;
        }
        if text.starts_with('-') && text != "-" && !known.contains(&text) {
            return false;
        }
    }
    return true;
}

/// What:
///  Starts Git once with its standard error in `captured`.
/// Why:
///   The end is kept whole and not as a status:
/// a Git that a signal ended has to stay that,
/// so the caller can end
///  the wrapper the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runOnce(argv, capturedFd) // { exited: n } | { signaled: n }
/// ```
fn run_once(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    captured: std::fs::File,
) -> std::io::Result<ChildOutcome> {
    let mut command = git_command(real_git, arguments, overlay, StartOwner::Person);
    command.stderr(Stdio::from(captured));
    let mut child: std::process::Child = command.spawn_retrying()?;
    // The repository's record names this Git, so a lock it takes is explainable after this process is gone.
    crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::note_child_started(child.id());
    let status: std::process::ExitStatus = child.wait()?;
    return Ok(outcome_of(status));
}

/// The command with every stream inherited,
/// as a forwarded command runs when nothing needs to be kept.
fn run_plainly(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> ForwardedRun {
    // What: A typed network command whose remote ssh carries relays Git's error stream here too, on the attempt that follows a
    //       lock the service held.
    // Why:  This is a fifth place a typed command reaches Git, and a `pull` that takes the index lock passes through it, so a
    //       relay that skipped it would name no next step for the command that matters most.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relayed = relayWhenSshCarries(git, argv, env, 'person'); if (relayed?.value) return forwardedRun(relayed.value);
    // ```
    #[cfg(unix)]
    match crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::relay_when_ssh_carries(
        real_git,
        arguments,
        overlay,
        StartOwner::Person,
    ) {
        Some(Ok(
            crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::TypedNetworkCommandEnding::Ran(code),
        )) => {
            return ForwardedRun::Ran(code);
        }
        Some(Ok(
            crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::TypedNetworkCommandEnding::Signalled(
                signal,
            ),
        )) => return ForwardedRun::Killed(signal),
        Some(Err(error)) => {
            return ForwardedRun::Failed {
                stderr: format!(
                    "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                    real_git.display()
                ),
                code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            };
        }
        None => {}
    }
    return match run_real_git(real_git, arguments, overlay, StartOwner::Person) {
        Ok(ChildOutcome::Exited(code)) => ForwardedRun::Ran(code),
        Ok(ChildOutcome::Signaled(signal)) => ForwardedRun::Killed(signal),
        Err(error) => ForwardedRun::Failed {
            stderr: format!(
                "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                real_git.display()
            ),
            code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
        },
    };
}

/// What:
///  Runs the command,
/// again while it ends with Git's refusal to create the index lock and the commit service has the index
///  (or has just let it go),
/// and shows the last attempt's standard error.
/// Why:
///   The final attempt's words are Git's own;
/// an attempt that is run again shows nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runAgainWhileServiceHoldsIndex({ realGit, arguments, overlay, environment, realIndex, name })
/// ```
pub fn run_again_while_service_holds(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    environment: &[(OsString, OsString)],
    real_index: &Path,
    name: &str,
    shown: &mut dyn Write,
) -> ForwardedRun {
    return run_again_within(
        real_git,
        arguments,
        overlay,
        environment,
        real_index,
        name,
        SERVICE_HOLD_CEILING,
        shown,
    );
}

/// `run_again_while_service_holds` whose whole series of reruns and waits ends after `ceiling`,
/// whatever the count:
/// the last
///  attempt's words are shown and its status is the command's.
pub fn run_again_within(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    environment: &[(OsString, OsString)],
    real_index: &Path,
    name: &str,
    ceiling: std::time::Duration,
    shown: &mut dyn Write,
) -> ForwardedRun {
    let began: std::time::Instant = std::time::Instant::now();
    for attempt in 1..=ATTEMPTS {
        // Without a place to keep the output the command runs as it always did, and its refusal, if any, is Git's own.
        let Ok(mut file) = scratch_file(environment, SCRATCH_PLACES) else {
            return run_plainly(real_git, arguments, overlay);
        };
        let Ok(for_child) = file.try_clone() else {
            return run_plainly(real_git, arguments, overlay);
        };
        let outcome: ChildOutcome = match run_once(real_git, arguments, overlay, for_child) {
            Ok(outcome) => outcome,
            Err(error) => {
                return ForwardedRun::Failed {
                    stderr: format!(
                        "monochromatic-git-policy-cli: cannot start {}: {error}\n",
                        real_git.display()
                    ),
                    code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
                };
            }
        };
        let code: i32 = exit_code(outcome);
        let mut said: Vec<u8> = Vec::new();
        // The output is read back only when the file could be rewound.
        let read_back: std::io::Result<usize> = match file.seek(SeekFrom::Start(0)) {
            Ok(_start) => file.read_to_end(&mut said),
            Err(error) => Err(error),
        };
        let lost_to_service: bool = code == DIE_STATUS
            && read_back.is_ok()
            && String::from_utf8_lossy(said.as_slice()).contains(LOCK_REFUSAL)
            && !foreign_holds(real_index);
        if lost_to_service && attempt < ATTEMPTS && began.elapsed() < ceiling {
            // What: The wait's own answer decides whether another run can succeed.
            // Why:  A hold that was proven a dead service's leftover, or that outlasted its ceiling, is still there when the
            //       command ends: running Git again would meet the same lock, print the same notice, and burn the attempts
            //       (fifty runs and fifty notices in 110 ms, the second audit of alpha.14, finding F5). One notice and one
            //       attempt are what the person gets, and the lock's own diagnostic already said what to do.
            let waited: Waited = wait_for_service_hold_within(
                real_index,
                name,
                ceiling.saturating_sub(began.elapsed()),
                Cadence::from_environment(
                    crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
                ),
                &mut std::io::stderr(),
            );
            if !matches!(waited, Waited::Released | Waited::NotHeld) {
                return showed(shown, outcome, code, said.as_slice());
            }
            continue;
        }
        return showed(shown, outcome, code, said.as_slice());
    }
    return ForwardedRun::Ran(DIE_STATUS);
}

/// What:
///  Show one attempt's standard error and report how Git ended,
///  keeping a death by a signal whole.
/// Why:
///   The ending of the attempt that is reported is the command's,
///  whether it lost the index once,
///  lost it to a hold that never ended,
///  or never lost it at all.
///   A Git this run's last attempt was ended by a signal has to reach the caller as that death,
///  not as the status a shell
///  prints for it (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
///  finding 4 of the round-1 review).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showed(stream, outcome, code, text) { stream.write(text); return outcome.signaled ?? outcome.exited }
/// ```
fn showed(
    shown: &mut dyn Write,
    outcome: ChildOutcome,
    code: i32,
    said: &[u8],
) -> ForwardedRun {
    // A closed terminal is not a reason to stop the command the person asked for.
    if shown.write_all(said).is_ok() {
        let _flushed = shown.flush();
    }
    return match outcome {
        ChildOutcome::Exited(_) => ForwardedRun::Ran(code),
        ChildOutcome::Signaled(signal) => ForwardedRun::Killed(signal),
    };
}

/// The retry is controlled in the test module.
#[cfg(test)]
#[path = "service_hold_retry_tests.rs"]
mod tests;

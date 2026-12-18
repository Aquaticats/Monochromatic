//! What:
//!  The one stop an earlier release's retirement makes:
//!  the manager's own client,
//!  one call of it per socket unit of this worktree,
//!  each child given what is left of one bound.
//! Why:
//!  A loaded socket unit of an earlier release keeps this worktree's address bound,
//!  so no server of this release can own it,
//!  and the stop is the whole of what frees the name now.
//!  It sits in a file of its own because the retirement's own file is at the repository linter's line bound
//!  (`rust/max-lines`),
//!  and because the decision about who may be asked is the retirement's while the asking is this file's.
//!  The program is the manager's own client and never a bus client of this crate's,
//!  which is what the decision allows
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:180`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stopUnitsWith('systemctl', '3f9a', endAndReap) // ['cli-git@3f9a.socket', 'cli-git.socket']
//! ```

/// What:
///  The pair of unit name spellings this release writes and the earlier releases wrote.
/// Why:
///  One service's pair is the earlier release's alone,
///  and this file names it through that pair instead of spelling the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_UNIT } from '../foundation/wrapper_names_old_and_new.js';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
/// What:
///  Starting a child through the retry a shortage of processes rides out.
/// Why:
///  A fork the system refuses for lack of processes fails here for good,
///  while the next attempt would have worked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RetryStart } from './start_retry.js';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// What:
///  The names an earlier release gave one worktree's socket unit and the one every worktree shared.
/// Why:
///  The stop names units and never files,
///  and the earlier release's instance name is this worktree's instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { earlierSocketUnitInstance } from './service_instance.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::earlier_socket_unit_instance;
/// What:
///  The most a look at a manager may take before that manager is one this command does without.
/// Why:
///  The whole stop costs at most this bound,
///  which is the same bound the start's probe of a manager pays,
///  so a manager that answers nothing never holds a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROBE_WAIT } from './service_server_start_through_the_manager.js';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_through_the_manager::PROBE_WAIT;
/// What:
///  `Path` is a borrowed file path,
///  and `PathBuf` owns one.
/// Why:
///  The client is found on the search path and handed to a start that borrows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Child` is a program this command started and has not yet reaped.
/// Why:
///  The manager's client is such a child for the length of one stop,
///  and a client the bound ended is handed to a thread of its own as this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// What:
///  Stops the socket units of this worktree through the manager's own client,
///  one call of that client per unit,
///  and answers the units it reported stopped.
/// Why:
///  A loaded socket unit keeps the name bound,
/// so no server of this release can own it.
///  One call per unit is what the manager's own client needs:
///  measured on 2026-12-04 in a container whose init is a manager,
///  one call naming a unit the manager does not hold is refused whole
///  (`Failed to stop monochromatic-git-policy-cli@3f9a.socket: Unit ... not loaded.`,
///  exit status 5),
///  and the units named after it are never enqueued,
///  so a command whose own socket unit was never loaded and whose earlier release's unit is loaded would free nothing.
///  Each child is given what is left of one bound,
///  which starts when the first unit is asked for,
///  so the whole stop costs at most that bound and never one bound per unit.
///  A child the bound ended is ended and reaped on a thread of its own,
/// never here:
///  a client inside an uninterruptible call cannot be ended by a signal until that call returns,
///  and waiting for such a child on this path is a commit that waits for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopUnitsWith(client, instance, endAndReap) // ['cli-git@3f9a.socket', ...]: the units the client reported stopped
/// ```
pub(crate) fn stop_units_with(
    client: &Path,
    instance: &str,
    end_and_reap: Box<dyn FnOnce(Child) + Send>,
) -> Vec<String> {
    let deadline: std::time::Instant = std::time::Instant::now() + PROBE_WAIT;
    let mut stopped: Vec<String> = Vec::new();
    let mut hand_back: Option<Box<dyn FnOnce(Child) + Send>> = Some(end_and_reap);
    for name in stop_unit_names(instance) {
        let remaining: std::time::Duration =
            deadline.saturating_duration_since(std::time::Instant::now());
        // What: A bound that is already spent asks nothing more, and the names it did not reach are left to the next command.
        // Why:  A unit asked for after the bound would be a child started with no time to answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (remaining <= 0) break;
        // ```
        if remaining.is_zero() {
            break;
        }
        match ask_one_unit(client, name.as_str(), deadline) {
            Asked::Stopped => stopped.push(name),
            // What: A client the bound ended is handed to the ending the caller gave, once, and the rest of the stop goes on without it.
            // Why:  The client of a unit the manager answers slowly cannot be ended by a signal, and the other units are still worth asking for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ran-out': { const hand = endAndReap; endAndReap = () => {}; thread(() => hand(child)); break; }
            // ```
            // What: The first child the bound ended goes to the ending the caller gave, and a later one to this file's own.
            // Why:  The caller's ending is one function and may be called once, and the second child of a stop that ran out
            //       twice must still be ended and reaped; a child nobody ends outlives the commit that started it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ran-out': { const hand = handBack ?? endAndReapOffThePath; handBack = undefined; thread(() => hand(child)); break; }
            // ```
            Asked::RanOut(child) => {
                let hand: Box<dyn FnOnce(Child) + Send> = match hand_back.take() {
                    Some(hand) => hand,
                    None => Box::new(end_and_reap_off_the_path),
                };
                std::thread::spawn(move || {
                    hand(child);
                });
            }
            // What: A unit the manager refused, or a client that could not be started, leaves that unit where it is.
            // Why:  The files are already gone, so the next command reads the state again and asks once more.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'refused': case 'no-child': break;
            // ```
            Asked::Refused | Asked::NoChild => {}
        }
    }
    return stopped;
}

/// What one call of the manager's client came to.
/// Why:
///  The endings are told apart because only one of them leaves a child this command must still end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asked = 'stopped' | 'refused' | 'no-child' | { ranOut: ChildProcess };
/// ```
enum Asked {
    /// The manager's client answered that the unit is stopped.
    Stopped,
    /// The manager refused the unit,
    /// or the client answered nothing this command can read.
    Refused,
    /// The client could not be started at all.
    NoChild,
    /// The client was still running when the bound passed.
    RanOut(Child),
}

/// What:
///  Asks the manager's client to stop one unit,
///  and answers what the client's own exit came to.
/// Why:
///  The client exits when the manager has enqueued the stop,
///  so its status is the manager's answer and its words are nothing this command needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// askOneUnit(client, name, deadline) // 'stopped' | 'refused' | 'no-child' | { ranOut: child }
/// ```
fn ask_one_unit(
    client: &Path,
    name: &str,
    deadline: std::time::Instant,
) -> Asked {
    let mut command: std::process::Command = std::process::Command::new(client);
    command
        .args(["--user", "stop", name])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // What: The client is started through the retry a shortage of processes rides out.
    // Why:  A fork the system refuses for lack of processes fails here for good, while the next attempt would have worked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let child; try { child = spawnRetrying(command); } catch { return 'no-child'; }
    // ```
    let Ok(mut child) = RetryStart::spawn_retrying(&mut command) else {
        return Asked::NoChild;
    };
    // What: The loop asks the client's state again and again until it ends or the bound passes.
    // Why:  A client that answers at once answers at once, and one that does not is looked at until its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        match child.try_wait() {
            // What: An ended client's exit status is the manager's answer for this one unit.
            // Why:  Zero is the manager's yes, and every other status is its no.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ended': return status === 0 ? 'stopped' : 'refused';
            // ```
            Ok(Some(status)) => {
                return if status.success() {
                    Asked::Stopped
                } else {
                    Asked::Refused
                };
            }
            // What: A client still running at the bound is this command's to end, off its own path.
            // Why:  The child is handed back so the caller ends it, and no wait for it happens here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'running' && now() >= deadline: return { ranOut: child };
            // ```
            Ok(None) if std::time::Instant::now() >= deadline => return Asked::RanOut(child),
            // What: A client still running before the bound sleeps a little and asks again.
            // Why:  A loop that asked without pausing would spend the whole bound on processor time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'running': sleep(10); continue;
            // ```
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(10)),
            // What: A client whose state cannot be read answers nothing this command knows.
            // Why:  The address is what the caller looks at next either way.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'error': return 'refused';
            // ```
            Err(_unreadable) => return Asked::Refused,
        }
    }
}

/// What:
///  The socket units of this worktree,
///  in the order they are asked for:
///  the earlier release's own instance first,
///  then the one every worktree shared,
///  then this release's.
/// Why:
///  The earlier release's two are what can hold the address this command must take,
///  so they are asked for first;
///  this release's own socket unit is named last because a machine that never loaded it refuses that one ask
///  and nothing may depend on it.
///  An instance name is the same text in both releases:
///  both hash the real path of the worktree's own Git directory with the same constants,
///  so the earlier unit of one worktree is never the unit of another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopUnitNames('3f9a') // ['cli-git@3f9a.socket', 'cli-git.socket', 'monochromatic-git-policy-cli@3f9a.socket']
/// ```
pub(crate) fn stop_unit_names(instance: &str) -> Vec<String> {
    return vec![
        earlier_socket_unit_instance(instance),
        format!("{}.socket", SERVICE_UNIT.earlier),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance(instance),
    ];
}

/// What:
///  The manager's own client to stop a unit with,
///  or nothing when this command may ask no manager of this session.
/// Why:
///   The start already decided whether a manager of this session exists (`ServerToStart::manager`):
///  a manager is there only when the runtime directory is the one the environment named and the bus is this session's own,
///  so this function asks nothing of an account's manager for a command given a runtime directory of its own
///  (issue 6293).
///  A machine whose manager is there but whose client is not installed is a machine this command cannot stop a unit on,
///  and the files the retirement removed leave the next command to try again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopClientOfThisSession(manager) // pathOf('systemctl') | undefined
/// ```
pub(crate) fn stop_client_of_this_session(manager: Option<&Path>) -> Option<PathBuf> {
    // What: Nothing names a manager of this session, so nothing is asked and nothing is looked for.
    // Why:  A search of the search path is what a command given a runtime directory of its own must not need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manager === undefined) return undefined;
    // ```
    let _manager: &Path = manager?;
    return program_on_path("systemctl");
}

/// What:
///  The program of this name on `PATH`,
///  as this command has it.
/// Why:
///  The manager's client is found the way a person's shell finds it,
///  so a machine where it is not installed is a machine where nothing is stopped.
///  The name is spelled here as the program's own name and never held in a constant:
///  the guard that refuses a unit file and a start of the manager's program in release code
///  reads this stop as what it is
///  (`checking_the_source_tree_against_the_rules/no_start_at_login_tests.rs`),
///  and a stop that spelled the program through a constant would be a stop that guard could not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// programOnPath('systemctl') // PATH.split(':').map((d) => join(d, name)).find(isFile)
/// ```
fn program_on_path(name: &str) -> Option<PathBuf> {
    let path: std::ffi::OsString = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = directory.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    return None;
}

/// What:
///  What is done with the manager's client when the bound ended it,
///  on a thread of its own.
/// Why:
///  A child inside an uninterruptible read or write cannot be ended by a signal until that call returns,
///  and a wait for it on this path would wait for as long as that took.
///  So the ending and the reaping happen off the command's path,
///  which goes on without the client's answer.
///  A thread that waits for ever is the price of a child that cannot be ended;
///  it holds no lock and no descriptor of the command's,
///  and it dies with the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endAndReapOffThePath(child) { child.kill(); child.wait(); }
/// ```
pub(crate) fn end_and_reap_off_the_path(mut child: Child) {
    let _ended: std::io::Result<()> = child.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = child.wait();
}

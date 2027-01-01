//! What:
//!  Runs the gated command at the lowest priority with the caller's streams,
//!  forwards termination signals to its process group and reports its exit status.
//! Why:
//!  The gate process stays alive while its command runs because its claim names this process;
//!  after a forwarded signal it waits until the whole group has ended so a slot is not given back
//!  while a worker still runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runNicedCommand } from './gate-slot-command.ts';
//! ```

/// Import the supervisor's signal relay guard.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::passing_signals_to_the_child::SignalGuard;
/// Import the supervisor's relayed-child token.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::signal_relay_relayed_child::RelayedChild;
/// Import the supervisor's recorded forwarded stop.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::signal_relay_relayed_stop;
/// Import the supervisor's how-a-child-ended record and status converter.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
/// Import the supervisor's adopted-child wait wrapper.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// Import the constants of the nice program and statuses.
use crate::gate_slot_constants::{
    COMMAND_NOT_FOUND_STATUS,
    GROUP_LOOK_INTERVAL_MS,
    NICE_PROGRAM,
    SIGNAL_STATUS_BASE,
    SLOT_NICE_ADJUSTMENT,
};
/// Import the command and standard stream builders.
use std::process::{
    Command,
    Stdio,
};
/// Import the Unix process group setup method.
use std::os::unix::process::CommandExt;
/// Import rustix process group signal operations.
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
    test_kill_process_group,
};

/// What:
///  Tells whether a process group still has a process.
/// Why:
///  After a forwarded signal the gate waits for every worker of the command's group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// groupHasProcess(group);
/// ```
fn group_has_process(group: u32) -> bool {
    // What: Convert the numeric group id into rustix's process id type.
    // Why: A positive pid names the process group led by that command process.
    let pid: Pid = match i32::try_from(group).ok().and_then(Pid::from_raw) {
        Some(found) => found,
        None => return false,
    };
    // What: Test whether any process still belongs to the group.
    // Why: ESRCH means the kernel no longer knows the group.
    let tested = test_kill_process_group(pid);
    return match tested {
        Ok(()) => true,
        Err(rustix::io::Errno::SRCH) => false,
        Err(_) => true,
    };
}

/// What:
///  Waits until no process of the command's group is left.
/// Why:
///  A command that ended on its own is not held for background workers,
///  while a forwarded termination waits for the whole group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForGroupToEnd(4242);
/// ```
async fn wait_for_group_to_end(group: u32) {
    if !group_has_process(group) {
        return;
    }
    loop {
        tokio::time::sleep(std::time::Duration::from_millis(GROUP_LOOK_INTERVAL_MS)).await;
        if !group_has_process(group) {
            return;
        }
    }
}

/// What:
///  Sends one forwarded signal to the command's whole process group.
/// Why:
///  The supervisor relay reaches the direct child through its descriptor while workers share its process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(-group, signal);
/// ```
fn signal_group(
    group: u32,
    raw_signal: i32,
) {
    // What: Name the signal numbers the gate forwards.
    // Why: An unnamed signal cannot be sent to the group.
    let named: Signal = match Signal::from_named_raw(raw_signal) {
        Some(found) => found,
        None => return,
    };
    // What: Convert the group number into rustix's pid type.
    // Why: A positive pid names the process group led by the command process.
    let pid: Pid = match i32::try_from(group).ok().and_then(Pid::from_raw) {
        Some(found) => found,
        None => return,
    };
    // What: Send the signal to the whole group.
    // Why: The direct child already received the relay; its workers receive this copy.
    let _sent = kill_process_group(pid, named);
}

/// What:
///  Runs a command niced to the lowest priority and waits for it.
/// Why:
///  The command gets the caller's streams and its exit status,
///  128 plus the signal number when a signal ended it,
///  or 127 when it could not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await runNicedCommand({ command: ['pants', '--no-pantsd', 'run'] });
/// ```
pub async fn run_niced_command(command: &[String]) -> i32 {
    // What: Install the supervisor's signal relay for this gate process.
    // Why: SIGINT,
    //      SIGTERM and SIGHUP reach the command through the supervisor's descriptor.
    let guard: SignalGuard = match SignalGuard::install() {
        Ok(found) => found,
        Err(error) => {
            tracing::error!(
                tag = "gateSlotCommand",
                message = format!("{NICE_PROGRAM} could not run the command: {error}").as_str(),
            );
            return COMMAND_NOT_FOUND_STATUS;
        }
    };
    // What: Build the `nice` invocation with the caller's arguments.
    // Why: The command runs at the lowest priority without any shell string.
    let mut process: Command = Command::new(NICE_PROGRAM);
    process.arg(format!("--adjustment={SLOT_NICE_ADJUSTMENT}"));
    for argument in command {
        process.arg(argument.as_str());
    }
    process
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    // What: Put the command in a process group of its own.
    // Why: A forwarded termination can reach every worker of the command.
    process.process_group(0);
    // What: Start the child through the supervisor's relayed start.
    // Why: Signals sent to the gate process reach the child while the wait owns it.
    let mut relayed: RelayedChild = match guard.start_relayed_now(&mut process) {
        Ok(found) => found,
        Err(error) => {
            tracing::error!(
                tag = "gateSlotCommand",
                message = format!(
                    "{NICE_PROGRAM} could not run {}: {error}",
                    command.join(" ")
                )
                .as_str(),
            );
            return COMMAND_NOT_FOUND_STATUS;
        }
    };
    let child = match relayed.take_child() {
        Some(found) => found,
        None => return COMMAND_NOT_FOUND_STATUS,
    };
    // What: Read the child's process id before adopting it.
    // Why: The id is also the process group number for group signals and emptiness checks.
    let child_id: u32 = child.id();
    // What: Adopt the child so its wait uses the supervisor's pidfd wait.
    // Why: The wait can be cancelled and keeps the child's exit status faithfully.
    let mut owned: OwnedChild = adopt(child);
    let waited = owned.wait().await;
    // What: Drop the relay token after the child ended.
    // Why: Its descriptor no longer points at a reaped process number.
    drop(relayed);
    let status = match waited {
        Ok(found) => found,
        Err(error) => {
            tracing::error!(
                tag = "gateSlotCommand",
                message = format!(
                    "{NICE_PROGRAM} could not run {}: {error}",
                    command.join(" ")
                )
                .as_str(),
            );
            return COMMAND_NOT_FOUND_STATUS;
        }
    };
    // What: Read the supervisor's record of the last forwarded stop.
    // Why: A forwarded termination makes the gate wait for the command's whole group.
    let forwarded: Option<(i32, Option<i32>)> = signal_relay_relayed_stop::take();
    if let Some((raw_signal, _sender)) = forwarded {
        // What: Send the same signal to the whole process group.
        // Why: Workers that did not receive the descriptor relay still end with their command.
        signal_group(child_id, raw_signal);
        wait_for_group_to_end(child_id).await;
    }
    let outcome: ChildOutcome = outcome_of(status);
    return match outcome {
        ChildOutcome::Exited(code) => code,
        ChildOutcome::Signaled(signal) => SIGNAL_STATUS_BASE + signal,
    };
}

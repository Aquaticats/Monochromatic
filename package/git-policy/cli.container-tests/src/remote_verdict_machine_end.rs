//! What:
//!  The end of one machine of a gate call,
//!  and the line that says how long a step of the gate's end took.
//! Why:
//!  The gate ends its own machine and the checks machine through the same words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { finishTheMachine } from './remote_verdict_machine_end';
//! ```

/// Import the guest backend record that spells the machine's words for deleting a machine.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the guest facts record naming the guest and log folder the report reads for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the console trait the report prints its lines through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the machine operations trait and the destroy outcome record the report ends the machine with.
use crate::remote_verdict_machine_operations::{
    GateMachineDestroy,
    RemoteGateMachineOperations,
};
/// Import the delete command builder and the log file pull the report reads the machine's logs with.
use crate::remote_verdict_run::delete_request_of;

/// Keep or destroy the call's machine,
/// print what became of it,
/// and answer whether it may still bill.
pub fn finish_the_machine<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    keep_machine: bool,
    console: &mut dyn RemoteGateConsole,
) -> bool {
    let delete_command: String =
        delete_request_of(chosen.name.as_str(), backend.mvm_argument_words.as_slice());
    if keep_machine {
        console.stderr_line(
            format!(
                "git-policy rented gate: '{}' stands with its images and its build folder, so the next call compiles only what changed; delete it with: {delete_command}",
                chosen.name
            )
            .as_str(),
        );
        console.stderr_line(
            format!(
                "git-policy rented gate: --keep-machine kept '{}', and it is billed until it is destroyed; delete it with: {delete_command}",
                chosen.name
            )
            .as_str(),
        );
        return false;
    }
    let outcome: GateMachineDestroy = match machine.destroy_the_gate_machine(chosen, backend) {
        Ok(found) => found,
        Err(error) => GateMachineDestroy::Failed {
            reason: String::from(error.message()),
        },
    };
    return match outcome {
        GateMachineDestroy::Destroyed => {
            console.stderr_line(
                format!(
                    "git-policy rented gate: '{}' is destroyed and is no longer billed",
                    chosen.name
                )
                .as_str(),
            );
            false
        }
        GateMachineDestroy::AlreadyGone => {
            console.stderr_line(
                format!(
                    "git-policy rented gate: '{}' is already gone, so it counts as destroyed and nothing is billed",
                    chosen.name
                )
                .as_str(),
            );
            false
        }
        GateMachineDestroy::Failed {
            reason,
        } => {
            console.stderr_line(
                format!(
                    "git-policy rented gate: destroying '{}' failed: {reason}; the machine may still be billed, so this call ends nonzero even when the gate was green; delete it with: {delete_command}",
                    chosen.name
                )
                .as_str(),
            );
            true
        }
    };
}

/// What:
///  `elapsed_line` words how long one step of the gate's end took,
///  from two readings of the console's clock.
/// Why:
///  the minutes between the last stage and the end of the call can be read off the next run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const elapsedLine = (what: string, started: number, ended: number) => `git-policy rented gate: ${what} in ${Math.floor((ended - started) / 1000)} s`;
/// ```
pub fn elapsed_line(
    what: &str,
    started_milliseconds: i64,
    ended_milliseconds: i64,
) -> String {
    // `saturating_sub` stops at the smallest number instead of wrapping around.
    let seconds: i64 = ended_milliseconds.saturating_sub(started_milliseconds) / 1_000;
    return format!("git-policy rented gate: {what} in {seconds} s");
}

/// The end of one machine,
/// with the time it took.
pub fn finish_the_machine_timed<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    keep_machine: bool,
    console: &mut dyn RemoteGateConsole,
) -> bool {
    let started: i64 = console.now_milliseconds();
    let may_bill: bool = finish_the_machine(machine, chosen, backend, keep_machine, console);
    if !keep_machine {
        let ended: i64 = console.now_milliseconds();
        console.stderr_line(
            elapsed_line(
                format!("the destroy of '{}' returned", chosen.name).as_str(),
                started,
                ended,
            )
            .as_str(),
        );
    }
    return may_bill;
}

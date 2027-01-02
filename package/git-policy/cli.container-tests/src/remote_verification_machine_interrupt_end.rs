//! What:
//!  What an interrupt of a gate or checks call ends:
//!  its machine,
//!  and the checks call beside it with its machine.
//! Why:
//!  A call that is stopped costs no more money.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { endTheMachines } from './remote_verification_machine_interrupt_end';
//! ```

/// Import the sleeps and clock of the bounded waits.
use std::time::{
    Duration,
    Instant,
};

/// Import the signal enum that names the three terminating signals and converts a raw number to one.
use crate::guest_execution_live_steps::InterruptSignal;
/// Import the bound of a create and of a destroy.
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the guest facts record naming the guest the notice names.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the destroy of one machine and its outcomes.
use crate::remote_machine_destroy::{
    MachineDestroyOutcome,
    destroy_one_machine,
};
/// Import the shared line builder that spells the interrupt notice and its delete command.
use crate::remote_machine_interrupt_notice::delete_request_of;
/// Import the notice the watch keeps and the count of creates in flight.
use crate::remote_verification_machine_interrupt_watch::{
    Notice,
    creates_in_flight,
};
/// Import the runner the destroy's programs go through.
use git_policy_rented_try::remote_machine_program_runner::CliRemoteMachineProgramRunner;
/// Import the process signals and the wait for a child.
use rustix::process::{
    Pid,
    Signal,
    WaitOptions,
    kill_process_group,
    waitpid,
};

/// What:
///  `end_the_machines` destroys the call's machine,
///  unless it keeps it,
///  and ends the checks call beside it and its machine.
///  The two go at once,
///  each on a thread of its own.
/// Why:
///  an interrupted call costs no more money,
///  and whoever sent the signal may follow it with a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all([destroyMachine(), endChecksCall()]);
/// ```
pub(crate) fn end_the_machines(
    signal: InterruptSignal,
    notice: &Notice,
    keep_machine: bool,
) {
    let remove_words: &[String] = notice.backend.mvm_argument_words.as_slice();
    let kept: &str = if keep_machine { "keeps" } else { "destroys" };
    eprintln!(
        "git-policy rented machine: {} ended this call, so it {kept} '{}' before it ends; a machine that still stands afterwards is deleted with: {}",
        signal.name(),
        notice.name,
        delete_request_of(notice.name.as_str(), remove_words)
    );
    // The checks call is told first;
    // it destroys its own machine.
    let group: Option<Pid> = notice
        .checks
        .as_ref()
        .and_then(|checks| return checks.process_group)
        .and_then(Pid::from_raw);
    if let Some(found) = group {
        let _sent = kill_process_group(found, Signal::TERM);
    }
    // `scope` runs threads that may borrow this function's values,
    // and waits for them all before it returns.
    std::thread::scope(|scope| {
        if let Some(checks) = &notice.checks {
            let _checks_ended = scope.spawn(move || {
                if let Some(found) = group {
                    wait_for_the_end_of(found);
                }
                // By name too,
                // for a call that could not destroy its own.
                destroy_and_say(checks.name.as_str(), notice);
            });
        }
        if !keep_machine {
            wait_for_the_creates();
            destroy_and_say(notice.name.as_str(), notice);
        }
    });
}

/// Wait,
/// under the bound of a create,
/// until none is running.
fn wait_for_the_creates() {
    let started: Instant = Instant::now();
    while creates_in_flight() > 0
        && started.elapsed() < Duration::from_millis(RECIPE_STEP_TIMEOUT_MS.unsigned_abs())
    {
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Wait,
/// under the bound of a destroy,
/// until the child of this number ended.
fn wait_for_the_end_of(child: Pid) {
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_millis(RECIPE_STEP_TIMEOUT_MS.unsigned_abs()) {
        // `Ok(None)` is a child still running;
        // an error is a child the call's own thread already reaped.
        match waitpid(Some(child), WaitOptions::NOHANG) {
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            _ended => return,
        }
    }
}

/// Destroy one machine by name and print what became of it.
fn destroy_and_say(
    name: &str,
    notice: &Notice,
) {
    let chosen: GuestFacts = GuestFacts {
        name: name.to_string(),
        log_dir: notice.log_dir.clone(),
    };
    let mut runner: CliRemoteMachineProgramRunner = CliRemoteMachineProgramRunner::new();
    match destroy_one_machine(&mut runner, &chosen, &notice.backend) {
        MachineDestroyOutcome::Destroyed => {
            eprintln!("git-policy rented machine: '{name}' is destroyed and is no longer billed");
        }
        MachineDestroyOutcome::AlreadyGone => {
            eprintln!("git-policy rented machine: '{name}' is already gone, so nothing is billed");
        }
        MachineDestroyOutcome::Failed {
            reason,
        } => {
            eprintln!(
                "git-policy rented machine: destroying '{name}' failed: {reason}; it may still be billed; delete it with: {}",
                delete_request_of(name, notice.backend.mvm_argument_words.as_slice())
            );
        }
    }
}

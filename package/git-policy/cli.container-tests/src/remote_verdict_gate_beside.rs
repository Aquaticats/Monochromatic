//! What:
//!  What the gate does with the checks call that runs beside it:
//!  asks for it,
//!  ends it,
//!  and takes its answer into the verdict.
//! Why:
//!  Every way out of the gate has to end the second machine,
//!  and these steps are the ways.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { ChecksBeside } from './remote_verdict_gate_beside';
//! ```

/// Import the backend record.
/// What:
///  `GuestBackend` holds the provider's words.
/// Why:
///  the second machine is on the gate machine's provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestBackend, kindWord } from './guest_options_backend';
/// ```
use crate::guest_options_backend::{
    GuestBackend,
    kind_word,
};
/// Import the machine record.
/// What:
///  `GuestFacts` names one machine and the log folder of its call.
/// Why:
///  the second machine is destroyed by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestFacts } from './guest_options_guest_facts';
/// ```
use crate::guest_options_guest_facts::GuestFacts;
/// Import the console the gate prints to.
/// Import the reader that turns the timeline's step marks into report lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stepReportLinesOf } from './remote_prepare_steps_beside_each_other';
/// ```
use crate::remote_prepare_steps_beside_each_other::step_report_lines_of;
/// Import the words,
/// records and verdict of a checks call beside a gate.
use crate::remote_verdict_checks_machine::{
    BESIDE_GATE_WORD,
    COMMIT_WORD,
    ChecksCallEnd,
    ChecksMachineRequest,
    REMOTE_URL_WORD,
    RunningChecks,
    checks_machine_name_of,
};
/// Import the writer of the answer file the gate reads.
use crate::remote_verdict_checks_process::{
    ANSWER_LOG,
    write_checks_machine_file,
};
/// Import the console the gate prints to.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the end of one machine.
use crate::remote_verdict_machine_end::finish_the_machine;
/// Import the machine operations trait.
use crate::remote_verdict_machine_operations::RemoteGateMachineOperations;
/// Import what an interrupt is told,
/// the fetched or pushed source and the parsed step.
use crate::remote_verdict_machine_operations::RemoteGateWatch;
/// Import the copy of one log off a machine.
use crate::remote_verdict_run::pull_machine_log_file;
/// Import the checks log's path on a machine.
use crate::remote_verdict_script_constants::{
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_TIMELINE,
};
/// Import the reader of each check's own answer line.
use crate::remote_verdict_verdict::checks_answer_lines_of;
/// Import the fetched or pushed source of a call.
use crate::rented_commit_source::RentedCommitSource;
/// Import the commit the gate fetches.
use crate::rented_commit_source::RentedFetchedCommit;
/// Import the parsed words of the gate call.
use crate::rented_options_command_line::RentedGateOptions;
/// Import the JavaScript number text the seconds are written with.
use crate::rented_options_javascript_text::javascript_number_to_string;

/// The checks call that runs beside one gate.
pub struct ChecksBeside {
    /// The running call.
    /// `Box<dyn RunningChecks>` owns some value that implements the interface,
    /// as a TS variable of an interface type does.
    pub running: Box<dyn RunningChecks>,
    /// The second machine.
    pub chosen: GuestFacts,
    /// The commit both machines are held to.
    pub commit: String,
}

/// What:
///  `checks_request_of` builds the words of the checks call that runs beside this gate.
///  `&GuestFacts` and the other `&` arguments are lent,
///  not given away.
/// Why:
///  the call takes the gate's prefix,
///  provider,
///  size and deadline,
///  and the commit,
///  and never `--keep-machine`:
///  the second machine ends with its checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksRequestOf(chosen, backend, options, fetched): ChecksMachineRequest
/// ```
pub fn checks_request_of(
    chosen: &GuestFacts,
    backend: &GuestBackend,
    options: &RentedGateOptions,
    fetched: &RentedFetchedCommit,
) -> ChecksMachineRequest {
    let name: String = checks_machine_name_of(chosen.name.as_str());
    // `chars().take(3)` is the two letters and the hyphen,
    // which the name was already held to;
    // `collect` gathers them back into text.
    let prefix: String = chosen.name.chars().take(3).collect();
    // `vec!` builds the list;
    // `String::from` and `to_string` copy borrowed text into owned text.
    let mut words: Vec<String> = vec![
        String::from("--prefix"),
        prefix,
        String::from("--backend"),
        kind_word(backend.kind).to_string(),
        String::from("--checks-deadline-seconds"),
        javascript_number_to_string(options.checks_deadline_seconds),
    ];
    // `if let` runs only for a present flavor.
    if let Some(flavor) = &options.flavor {
        words.push(String::from("--flavor"));
        words.push(flavor.clone());
    }
    words.extend([
        String::from(BESIDE_GATE_WORD),
        chosen.name.clone(),
        String::from(COMMIT_WORD),
        fetched.commit.clone(),
        String::from(REMOTE_URL_WORD),
        fetched.remote_url.clone(),
        String::from("checks"),
        name.clone(),
    ]);
    return ChecksMachineRequest {
        name,
        log_dir: chosen.log_dir.clone(),
        words,
    };
}

/// What:
///  `end_the_checks_call` stops the call and destroys its machine by name,
///  and answers `true` when that machine may still be billed.
///  `ChecksBeside` is taken by value,
///  so it cannot be used afterwards.
/// Why:
///  a gate that goes on without the call,
///  or ends before it,
///  must not leave the second machine standing.
///  The destroy by name also covers a call that was killed before it could destroy its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheChecksCall(machine, beside, backend, console): boolean
/// ```
pub fn end_the_checks_call<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    mut beside: ChecksBeside,
    backend: &GuestBackend,
    console: &mut dyn RemoteGateConsole,
) -> bool {
    beside.running.stop();
    return finish_the_machine(machine, &beside.chosen, backend, false, console);
}

/// What:
///  `wait_for_the_checks_call` waits for the call,
///  prints everything it printed,
///  destroys its machine by name and returns how it ended.
/// Why:
///  the checks' output is the log somebody needs after a red run,
///  so it arrives whole in the gate's own output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheChecksCall(machine, beside, backend, console): { end: ChecksCallEnd; mayBill: boolean }
/// ```
pub fn wait_for_the_checks_call<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    mut beside: ChecksBeside,
    backend: &GuestBackend,
    console: &mut dyn RemoteGateConsole,
) -> (ChecksCallEnd, bool) {
    console.stderr_line(
        format!(
            "git-policy rented gate: waiting for the checks on '{}', whose whole output follows",
            beside.chosen.name
        )
        .as_str(),
    );
    let end: ChecksCallEnd = beside.running.wait_until_ended();
    for line in end.output.lines() {
        console.stderr_line(format!("checks machine: {line}").as_str());
    }
    let may_bill: bool = finish_the_machine(machine, &beside.chosen, backend, false, console);
    // `(a, b)` is a tuple,
    // TS's `[a, b] as const`.
    return (end, may_bill);
}

/// What:
///  `finish_the_checks_beside_a_gate` ends a checks call that runs beside a gate:
///  it copies the checks log off,
///  writes it whole for the gate,
///  and destroys the machine on every path.
/// Why:
///  the call's whole output already holds the checks' own,
///  so a failed copy is no reason to keep a billed machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishTheChecksBesideAGate(machine, chosen, backend, deadline, status, console): number
/// ```
pub fn finish_the_checks_beside_a_gate<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    checks_deadline_seconds: f64,
    status: i32,
    console: &mut dyn RemoteGateConsole,
) -> i32 {
    let pulled = pull_machine_log_file(machine, chosen, RENTED_GATE_CHECKS_LOG, backend);
    // `match` with a nested pattern:
    // only a copied log goes on to the gate.
    let passed: bool = match pulled {
        Ok(Some(text)) => {
            let answered = checks_answer_lines_of(text.as_str(), checks_deadline_seconds);
            for line in &answered.lines {
                console.stdout_line(line.as_str());
            }
            match write_checks_machine_file(
                chosen.log_dir.as_str(),
                chosen.name.as_str(),
                ANSWER_LOG,
                text.as_str(),
            ) {
                Ok(()) => answered.every_check_passed,
                Err(error) => {
                    console.stderr_line(
                        format!("git-policy rented gate: the checks log could not be written for the gate: {error}")
                            .as_str(),
                    );
                    false
                }
            }
        }
        _failed => {
            console.stderr_line(
                format!(
                    "git-policy rented gate: the checks log could not be copied off '{}', so the gate has no answer from it",
                    chosen.name
                )
                .as_str(),
            );
            false
        }
    };
    // What:     `if let Ok(Some(text))` runs the block only when the machine's timeline could be copied off.
    //           The lines go to standard output, which the gate prints after `checks machine: `.
    // Why:      The gate's reader sees what each step of this second machine took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timeline = await pull(RENTED_GATE_TIMELINE); for (const line of stepReportLinesOf(timeline ?? '')) say(line);
    // ```
    if let Ok(Some(text)) = pull_machine_log_file(machine, chosen, RENTED_GATE_TIMELINE, backend) {
        for line in step_report_lines_of(text.as_str()) {
            console.stdout_line(line.as_str());
        }
    }
    let may_bill: bool = finish_the_machine(machine, chosen, backend, false, console);
    // `&&` and `!` as in TS.
    if status == 0 && passed && !may_bill {
        return 0;
    }
    return 1;
}

/// What:
///  `start_the_checks_beside` asks for the checks call on a second machine,
///  and fills the slot when one starts.
///  `&mut Option<ChecksBeside>` lends the caller's empty slot to be written.
/// Why:
///  two machines are held to one commit,
///  so a call with none keeps to one machine and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheChecksBeside(..., slot: { checks?: ChecksBeside }): void
/// ```
pub(crate) fn start_the_checks_beside<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    options: &RentedGateOptions,
    source: &RentedCommitSource,
    watch: &dyn RemoteGateWatch,
    checks: &mut Option<ChecksBeside>,
    console: &mut dyn RemoteGateConsole,
) {
    // `let ... else` unwraps the fetched commit or takes the branch that returns.
    let RentedCommitSource::Fetch {
        fetched,
    } = source
    else {
        console.stderr_line(
            format!(
                "git-policy rented gate: no second machine: both would have to run one commit and this call has none to fetch, so the checks run beside the containers on '{}'",
                chosen.name
            )
            .as_str(),
        );
        return;
    };
    let request: ChecksMachineRequest = checks_request_of(chosen, backend, options, fetched);
    // `match` takes both outcomes of the start.
    match machine.start_the_checks_machine(&request) {
        Ok(running) => {
            watch.end_the_checks_on_interrupt(request.name.as_str(), running.process_group());
            console.stderr_line(
                format!(
                    "git-policy rented gate: the package's checks run on a second machine, '{}', beside the containers on '{}'",
                    request.name, chosen.name
                )
                .as_str(),
            );
            // `*checks =` writes into the lent slot.
            *checks = Some(ChecksBeside {
                running,
                chosen: GuestFacts {
                    name: request.name,
                    log_dir: request.log_dir,
                },
                commit: fetched.commit.clone(),
            });
        }
        Err(reason) => {
            console.stderr_line(
                format!(
                    "git-policy rented gate: the second machine cannot be had ({reason}), so the checks run beside the containers on '{}', as they did before there were two",
                    chosen.name
                )
                .as_str(),
            );
        }
    }
}

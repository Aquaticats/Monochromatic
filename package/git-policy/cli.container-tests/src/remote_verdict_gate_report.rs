//! Reading the files a rented gate call leaves,
//! printing every report line,
//! ending the call's machine and deciding the call's final verdict.

/// Import the guest backend record that spells the machine's words for deleting a machine.
use crate::guest_options_backend::GuestBackend;
/// Import the guest facts record naming the guest and log folder the report reads for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the POSIX path helpers that join a log path and take its base name.
use crate::guest_script_host_paths::{
    basename_posix,
    join_posix,
};
/// Import the console trait the report prints its lines through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the gate's refusal type the report returns when a log pull or machine end fails.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the evidence texts record,
/// the size-line builder and the tail line count of a failed gate.
use crate::remote_verdict_evidence::{
    FAILED_GATE_TAIL_LINES,
    GateEvidenceTexts,
    evidence_lines_of,
};
/// Import the machine operations trait and the destroy outcome record the report ends the machine with.
use crate::remote_verdict_machine_operations::{
    GateMachineDestroy,
    RemoteGateMachineOperations,
};
/// Import the delete command builder and the log file pull the report reads the machine's logs with.
use crate::remote_verdict_run::{
    delete_request_of,
    pull_machine_log_file,
};
/// Import the four evidence log names the report promises to read off the machine.
use crate::remote_verdict_script_constants::{
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
};
/// Import the checks call that runs beside the gate,
/// and the wait for it.
use crate::remote_verdict_gate_beside::{
    ChecksBeside,
    wait_for_the_checks_call,
};
/// Import the reading of a checks call's end into the check lines.
use crate::remote_verdict_checks_machine::checks_beside_answer_of;
/// Import the verdict readers that turn the checks log into the printed answer lines and the gate's final status.
use crate::remote_verdict_verdict::{
    ChecksAnswerLines,
    checks_answer_lines_of,
    gate_verdict_with_btrfs_not_run_of,
};
/// Import the summary readers that pick the stage,
/// control and failed-tail lines out of a log.
use crate::rented_options_summary::{
    btrfs_not_run_controls_of,
    btrfs_not_run_verdict_lines_of,
    gate_tail_of,
    not_run_control_lines_of,
    pid_namespace_control_lines_of,
    pid_namespace_controls_ran,
    stage_lines_of,
};

/// The log texts one call pulled from its machine.
struct CallLogs {
    /// The three files only a gate call writes,
    /// absent for a checks call.
    gate: Option<GateEvidenceTexts>,
    /// The checks' own log text,
    /// present for both steps.
    checks: String,
}

/// Which promised log could not be copied off the machine,
/// and why.
struct CallLogsFailure {
    /// The machine path of the log whose pull failed.
    path: String,
    /// The sentence about the failed pull or its missing host copy.
    detail: String,
}

/// The log paths one call promises to read off its machine.
fn promised_log_paths(
    read_gate_files: bool,
    read_checks_log: bool,
) -> Vec<&'static str> {
    let mut paths: Vec<&'static str> = Vec::new();
    if read_gate_files {
        paths.extend([
            RENTED_GATE_LOG,
            RENTED_GATE_SAMPLES_FILE,
            RENTED_GATE_TIMELINE,
        ]);
    }
    if read_checks_log {
        paths.push(RENTED_GATE_CHECKS_LOG);
    }
    return paths;
}

/// and name it when both tries fail.
fn read_one_log<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    path: &str,
) -> Result<String, CallLogsFailure> {
    let pulled: Result<Option<String>, RemoteVerdictError> =
        pull_machine_log_file(machine, chosen, path, backend);
    return match pulled {
        Ok(Some(text)) => Ok(text),
        Ok(None) => Err(CallLogsFailure {
            path: path.to_owned(),
            detail: String::from("the pull command exited nonzero"),
        }),
        Err(error) => Err(CallLogsFailure {
            path: path.to_owned(),
            detail: String::from(error.message()),
        }),
    };
}

/// Pull every log the call promises before the machine is allowed to go.
fn read_the_calls_logs<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    read_gate_files: bool,
    read_checks_log: bool,
) -> Result<CallLogs, CallLogsFailure> {
    let gate: Option<GateEvidenceTexts> = if read_gate_files {
        Some(GateEvidenceTexts {
            log: read_one_log(machine, chosen, backend, RENTED_GATE_LOG)?,
            samples: read_one_log(machine, chosen, backend, RENTED_GATE_SAMPLES_FILE)?,
            timeline: read_one_log(machine, chosen, backend, RENTED_GATE_TIMELINE)?,
        })
    } else {
        None
    };
    // The gate machine holds no checks log when its checks ran beside it.
    let checks: String = if read_checks_log {
        read_one_log(machine, chosen, backend, RENTED_GATE_CHECKS_LOG)?
    } else {
        String::new()
    };
    return Ok(CallLogs {
        gate,
        checks,
    });
}

/// Print why the logs stayed on the machine and every command that fetches and destroys it.
fn print_log_pull_failure(
    chosen: &GuestFacts,
    backend: &GuestBackend,
    read_gate_files: bool,
    read_checks_log: bool,
    failure: &CallLogsFailure,
    console: &mut dyn RemoteGateConsole,
) {
    console.stderr_line(
        format!(
            "git-policy rented gate: pulling {} from '{}' failed after two tries ({}), so '{}' is kept because it holds the only copy of its logs",
            failure.path, chosen.name, failure.detail, chosen.name
        )
        .as_str(),
    );
    let backend_words: String = backend.mvm_argument_words.join(" ");
    for path in promised_log_paths(read_gate_files, read_checks_log) {
        let local_path: String = join_posix(&[
            chosen.log_dir.clone(),
            basename_posix(path),
        ]);
        console.stderr_line(
            format!(
                "git-policy rented gate: fetch {path} with: mvm {backend_words} pull {} {path} {local_path}",
                chosen.name
            )
            .as_str(),
        );
    }
    console.stderr_line(
        format!(
            "git-policy rented gate: '{}' is kept because its logs could not be copied off, and it is billed until it is destroyed; delete it with: {}",
            chosen.name,
            delete_request_of(chosen.name.as_str(), backend.mvm_argument_words.as_slice())
        )
        .as_str(),
    );
}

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
fn elapsed_line(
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
fn finish_the_machine_timed<Machine: RemoteGateMachineOperations + ?Sized>(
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
            elapsed_line(format!("the destroy of '{}' returned", chosen.name).as_str(), started, ended)
                .as_str(),
        );
    }
    return may_bill;
}

/// Read the call's files,
/// print its report,
/// end its machine and return its final verdict.
pub fn finish_rented_gate_call<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    checks_deadline_seconds: f64,
    read_gate_files: bool,
    keep_machine: bool,
    status: i32,
    beside: Option<ChecksBeside>,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    // `is_none` asks whether the optional is absent.
    let read_checks_log: bool = beside.is_none();
    let pull_started: i64 = console.now_milliseconds();
    let mut logs: CallLogs =
        match read_the_calls_logs(machine, chosen, backend, read_gate_files, read_checks_log) {
            Ok(found) => found,
            Err(failure) => {
                print_log_pull_failure(
                    chosen,
                    backend,
                    read_gate_files,
                    read_checks_log,
                    &failure,
                    console,
                );
                // The checks still finish and print,
                // and their machine still ends.
                if let Some(running) = beside {
                    let _waited = wait_for_the_checks_call(machine, running, backend, console);
                }
                return Ok(1);
            }
        };
    let pulled_at: i64 = console.now_milliseconds();
    console.stderr_line(
        elapsed_line(format!("the logs were copied off '{}'", chosen.name).as_str(), pull_started, pulled_at)
            .as_str(),
    );
    // With the checks on a machine of their own,
    // this machine has nothing left to give,
    // so it ends before the wait for them.
    let mut machine_may_bill: bool = false;
    let mut answered_beside: Option<ChecksAnswerLines> = None;
    if let Some(running) = beside {
        machine_may_bill = finish_the_machine_timed(machine, chosen, backend, keep_machine, console);
        let checks_machine: String = running.chosen.name.clone();
        let commit: String = running.commit.clone();
        let (end, checks_machine_may_bill) =
            wait_for_the_checks_call(machine, running, backend, console);
        // `||` keeps either machine's doubt.
        machine_may_bill = machine_may_bill || checks_machine_may_bill;
        answered_beside = Some(checks_beside_answer_of(
            &end,
            checks_machine.as_str(),
            commit.as_str(),
            checks_deadline_seconds,
        ));
        logs.checks = end.answer.unwrap_or_default();
        // The gate's log held the checks' log at its end when both ran on one machine,
        // and the lines about controls that did not run are read from the whole.
        if let Some(files) = &mut logs.gate {
            files.log.push_str(logs.checks.as_str());
        }
    }
    let waited_beside: bool = answered_beside.is_some();
    let gate: Option<GateEvidenceTexts> = logs.gate;
    let checks_text: String = logs.checks;
    for line in evidence_lines_of(checks_text.as_str(), gate.as_ref()) {
        console.stderr_line(line.as_str());
    }
    if let Some(files) = &gate {
        for line in stage_lines_of(
            files.log.as_str(),
            files.samples.as_str(),
            files.timeline.as_str(),
        ) {
            console.stdout_line(line.as_str());
        }
        for line in pid_namespace_control_lines_of(files.log.as_str()) {
            console.stdout_line(line.as_str());
        }
        for line in not_run_control_lines_of(files.log.as_str()) {
            console.stdout_line(line.as_str());
        }
        for line in btrfs_not_run_verdict_lines_of(files.log.as_str()) {
            console.stdout_line(line.as_str());
        }
    }
    // `unwrap_or_else` reads the checks of this machine only when none ran beside it.
    let checks: ChecksAnswerLines = answered_beside.unwrap_or_else(|| {
        return checks_answer_lines_of(checks_text.as_str(), checks_deadline_seconds);
    });
    for line in &checks.lines {
        console.stdout_line(line.as_str());
    }
    if status != 0
        && let Some(files) = &gate
    {
        for line in gate_tail_of(files.log.as_str(), FAILED_GATE_TAIL_LINES) {
            console.stderr_line(format!("gate log: {line}").as_str());
        }
    }
    let final_status: i32 = match &gate {
        Some(files) => gate_verdict_with_btrfs_not_run_of(
            status,
            pid_namespace_controls_ran(files.log.as_str()),
            checks.every_check_passed,
            btrfs_not_run_controls_of(files.log.as_str()).unacknowledged_controls,
        ),
        None => {
            if status == 0 && checks.every_check_passed {
                0
            } else {
                1
            }
        }
    };
    if !waited_beside {
        machine_may_bill = finish_the_machine_timed(machine, chosen, backend, keep_machine, console);
    }
    if machine_may_bill && final_status == 0 {
        return Ok(1);
    }
    return Ok(final_status);
}

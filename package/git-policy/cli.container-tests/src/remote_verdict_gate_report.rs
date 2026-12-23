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
/// Import the verdict readers that turn the checks log into the printed answer lines and the gate's final status.
use crate::remote_verdict_verdict::{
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
fn promised_log_paths(read_gate_files: bool) -> Vec<&'static str> {
    if read_gate_files {
        return vec![
            RENTED_GATE_LOG,
            RENTED_GATE_SAMPLES_FILE,
            RENTED_GATE_TIMELINE,
            RENTED_GATE_CHECKS_LOG,
        ];
    }
    return vec![RENTED_GATE_CHECKS_LOG];
}

/// Pull one promised log,
/// trying again once,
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
    let checks: String = read_one_log(machine, chosen, backend, RENTED_GATE_CHECKS_LOG)?;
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
    for path in promised_log_paths(read_gate_files) {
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
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    let logs: CallLogs =
        match read_the_calls_logs(machine, chosen, backend, read_gate_files) {
            Ok(found) => found,
            Err(failure) => {
                print_log_pull_failure(
                    chosen,
                    backend,
                    read_gate_files,
                    &failure,
                    console,
                );
                return Ok(1);
            }
        };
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
    let checks = checks_answer_lines_of(checks_text.as_str(), checks_deadline_seconds);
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
    let machine_may_bill: bool =
        finish_the_machine(machine, chosen, backend, keep_machine, console);
    if machine_may_bill && final_status == 0 {
        return Ok(1);
    }
    return Ok(final_status);
}

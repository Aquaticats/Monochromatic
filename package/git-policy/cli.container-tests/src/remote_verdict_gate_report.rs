//! Reading the files a rented gate call leaves, printing every report line,
//! and deciding the call's final verdict.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_verdict_console::RemoteGateConsole;
use crate::remote_verdict_error::RemoteVerdictError;
use crate::remote_verdict_evidence::{
    FAILED_GATE_TAIL_LINES,
    GateEvidenceTexts,
    evidence_lines_of,
};
use crate::remote_verdict_machine_operations::RemoteGateMachineOperations;
use crate::remote_verdict_run::{
    delete_request_of,
    read_machine_file,
};
use crate::remote_verdict_script_constants::{
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
};
use crate::remote_verdict_verdict::{
    checks_answer_lines_of,
    gate_verdict_of,
};
use crate::rented_options_summary::{
    gate_tail_of,
    not_run_control_lines_of,
    pid_namespace_control_lines_of,
    pid_namespace_controls_ran,
    stage_lines_of,
};

/// Read the call's files, print its report and return its final verdict.
pub fn finish_rented_gate_call<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    checks_deadline_seconds: f64,
    read_gate_files: bool,
    status: i32,
    console: &mut dyn RemoteGateConsole,
) -> Result<i32, RemoteVerdictError> {
    let gate: Option<GateEvidenceTexts> = if read_gate_files {
        Some(GateEvidenceTexts {
            log: read_machine_file(machine, chosen, RENTED_GATE_LOG, backend)?,
            samples: read_machine_file(machine, chosen, RENTED_GATE_SAMPLES_FILE, backend)?,
            timeline: read_machine_file(machine, chosen, RENTED_GATE_TIMELINE, backend)?,
        })
    } else {
        None
    };
    let checks_text: String =
        read_machine_file(machine, chosen, RENTED_GATE_CHECKS_LOG, backend)?;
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
    console.stderr_line(
        format!(
            "git-policy rented gate: '{}' stands with its images and its build folder, so the next call compiles only what changed; delete it with: {}",
            chosen.name,
            delete_request_of(chosen.name.as_str(), backend.mvm_argument_words.as_slice())
        )
        .as_str(),
    );
    let Some(files) = &gate else {
        return Ok(if status == 0 && checks.every_check_passed {
            0
        } else {
            1
        });
    };
    return Ok(gate_verdict_of(
        status,
        pid_namespace_controls_ran(files.log.as_str()),
        checks.every_check_passed,
    ));
}

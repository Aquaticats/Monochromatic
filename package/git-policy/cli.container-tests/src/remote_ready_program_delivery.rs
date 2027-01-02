//! What the gate does with the program built here:
//! waits for it,
//! copies it to the machine,
//! and prints where the time went.

/// Import the copy words of a backend.
use crate::guest_execution_guest_cli_hooks::execution_backend_words_of;
/// Import the backend record,
/// which names the machine tool's words and the shared folder.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the bound of one host command.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the machine's name and log folder.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the build's answer and the program's name.
use crate::remote_ready_program_build::{
    PROGRAM_NAME,
    ReadyProgram,
};
/// Import the running build.
use crate::remote_ready_program_thread::RunningProgramBuild;
/// Import the console the gate prints and reads its clock through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the machine operations and the host command records.
use crate::remote_verdict_machine_operations::{
    HostCommandAnswer,
    HostCommandRequest,
    RemoteGateMachineOperations,
};
/// Import the reader of the timeline's stamped lines.
use crate::rented_options_log_lines::timed_lines_of;

/// The words every line starts with that says the machine builds the program itself.
pub const MACHINE_BUILDS_MARK: &str =
    "git-policy rented gate: the machine builds the gate program itself, because";

/// The timeline mark set when the machine starts to see to the program.
pub const PROGRAM_START_MARK: &str = "program-start";

/// What became of the program built here,
/// and what it cost the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramDelivery {
    /// Where the copy lies for the machine,
    /// absent when it builds its own.
    pub guest_path: Option<String>,
    /// How long the build here took.
    pub build_seconds: u64,
    /// How long the gate waited for that build once the machine was ready.
    pub waited_seconds: i64,
    /// How long the copy took,
    /// absent when nothing was copied.
    pub copy_seconds: Option<i64>,
}

/// Wait for the build and copy the program to the machine.
pub fn deliver_the_program<Machine: RemoteGateMachineOperations + ?Sized>(
    machine: &Machine,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    mut running: Box<dyn RunningProgramBuild>,
    console: &mut dyn RemoteGateConsole,
) -> ProgramDelivery {
    let ready_at: i64 = console.now_milliseconds();
    let outcome: ReadyProgram = running.wait();
    let built_at: i64 = console.now_milliseconds();
    let mut delivery: ProgramDelivery = ProgramDelivery {
        guest_path: None,
        build_seconds: 0,
        waited_seconds: built_at.saturating_sub(ready_at) / 1_000,
        copy_seconds: None,
    };
    let (path, build_seconds) = match outcome {
        ReadyProgram::Built {
            path,
            build_seconds,
        } => (path, build_seconds),
        ReadyProgram::NotBuilt {
            reason,
            build_seconds,
        } => {
            delivery.build_seconds = build_seconds;
            console.stderr_line(format!("{MACHINE_BUILDS_MARK} {reason}").as_str());
            return delivery;
        }
    };
    delivery.build_seconds = build_seconds;
    let words = execution_backend_words_of(backend);
    let mut args: Vec<String> = words.mvm_argument_words.clone();
    args.extend([
        String::from("push"),
        chosen.name.clone(),
        path.to_string_lossy().into_owned(),
        words.push_destination_of(PROGRAM_NAME),
    ]);
    let answer: HostCommandAnswer = machine.host_command(&HostCommandRequest {
        command: String::from("mvm"),
        args,
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    });
    delivery.copy_seconds = Some(console.now_milliseconds().saturating_sub(built_at) / 1_000);
    if answer.status != 0 {
        console.stderr_line(
            format!(
                "{MACHINE_BUILDS_MARK} copying it there failed with status {}: {}",
                answer.status,
                answer.stderr.trim().replace('\n', " | ")
            )
            .as_str(),
        );
        return delivery;
    }
    delivery.guest_path = Some(format!("{}/{PROGRAM_NAME}", backend.guest_shared_folder));
    return delivery;
}

/// When the timeline set one mark,
/// in milliseconds.
fn marked_at(
    timeline: &str,
    mark: &str,
) -> Option<f64> {
    for line in timed_lines_of(timeline) {
        if line.text == mark {
            return Some(line.at_milliseconds);
        }
    }
    return None;
}

/// The seconds between the program's mark and the first stage's on the machine.
fn seconds_on_the_machine(timeline: &str) -> Option<i64> {
    let started: f64 = marked_at(timeline, PROGRAM_START_MARK)?;
    let ran: f64 = marked_at(timeline, "gate-start")?;
    return Some(((ran - started) / 1_000.0) as i64);
}

/// The report's lines about the program:
/// what the build here took,
/// what the copy took and what the first stage waited.
pub fn program_lines_of(
    delivery: &ProgramDelivery,
    gate_log: &str,
    timeline: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // The machine's own line, when the copy did not start there.
    for line in timed_lines_of(gate_log) {
        if line.text.starts_with(MACHINE_BUILDS_MARK) {
            lines.push(line.text.clone());
        }
    }
    lines.push(format!(
        "gate program: the build here took {} s",
        delivery.build_seconds
    ));
    lines.push(match delivery.copy_seconds {
        Some(seconds) => format!("gate program: the copy to the machine took {seconds} s"),
        None => String::from("gate program: nothing was copied to the machine"),
    });
    let copied: i64 = delivery.copy_seconds.unwrap_or(0);
    lines.push(match seconds_on_the_machine(timeline) {
        Some(there) => format!(
            "gate program: the first stage waited {} s for it: {} s for the build here to end, {copied} s for the copy, {there} s on the machine",
            delivery.waited_seconds + copied + there,
            delivery.waited_seconds
        ),
        None => format!(
            "gate program: the first stage's wait is not shown by this run, whose timeline lacks a mark; {} s went on waiting for the build here and {copied} s on the copy",
            delivery.waited_seconds
        ),
    });
    return lines;
}

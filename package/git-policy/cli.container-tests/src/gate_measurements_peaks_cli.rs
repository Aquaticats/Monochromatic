//! What:
//!  The command line of `native-gate-container-peaks`,
//!  its options and the sentence it prints after recording.
//! Why:
//!  A measurement of the gate's own containers runs this command with a gate log,
//!  an output file and polling bounds,
//!  and reads the closing line naming the samples and the still-running roles.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! native-gate-container-peaks --log <gate log> --out <jsonl> [--interval-ms <count>]
//! ```

/// Import clap's parser trait for the typed command line.
use clap::Parser;
/// Import the refusal type a bad command line answers with.
use crate::gate_verdict_error::NativeGateError;
/// Import the memory poll interval default.
use crate::gate_measurements_memory::GATE_MEMORY_POLL_MILLISECONDS;
/// Import the process poll interval default.
use crate::gate_measurements_processes::GATE_PROCESS_POLL_MILLISECONDS;
/// Import the recording type and recorder.
use crate::gate_measurements_peaks_recording::record_gate_container_peaks;
/// Import the recorded peak samples that the command fills,
/// counts and writes to its output file.
use crate::gate_measurements_peaks_types::GatePeakRecording;
/// Import the container role type for printed role lists.
use crate::gate_measurements_types::GateContainerRole;
/// Import path type for the log and output paths.
use std::path::PathBuf;

/// How the command is called,
/// printed by a refusal that reads the command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native-gate-container-peaks --log <gate log> --out <jsonl> [--interval-ms <count>] [--process-interval-ms <count>] [--deadline-seconds <count>]';
/// ```
pub const USAGE: &str = "usage: native-gate-container-peaks --log <gate log> --out <jsonl> [--interval-ms <count>] [--process-interval-ms <count>] [--deadline-seconds <count>]";
/// The deadline in seconds this command falls back to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultDeadlineSeconds = 5_400;
/// ```
pub const DEFAULT_DEADLINE_SECONDS: u64 = 5_400;
/// Milliseconds in one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const millisecondsPerSecond = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// The typed command-line arguments of the peak recorder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { log: string; out: string; intervalMs?: number; processIntervalMs?: number; deadlineSeconds?: number }
/// ```
#[derive(Debug, Parser)]
#[command(name = "native-gate-container-peaks", disable_version_flag = true, disable_help_flag = true)]
pub struct PeakCliArguments {
    /// The gate log this command follows.
    #[arg(long = "log")]
    pub log: Option<String>,
    /// The file one JSON line per sample is written to.
    #[arg(long = "out")]
    pub out: Option<String>,
    /// Milliseconds between two samples of one container.
    #[arg(long = "interval-ms")]
    pub interval_ms: Option<u64>,
    /// Milliseconds between two reads of a container's processes.
    #[arg(long = "process-interval-ms")]
    pub process_interval_ms: Option<u64>,
    /// Seconds before recording stops even while a container runs.
    #[arg(long = "deadline-seconds")]
    pub deadline_seconds: Option<u64>,
}

/// Join role words with commas in the order given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// roles.join(', ')
/// ```
fn joined_roles(roles: &[GateContainerRole]) -> String {
    let mut words: Vec<&'static str> = Vec::new();
    for role in roles {
        words.push(role.as_str());
    }
    return words.join(", ");
}

/// Record one gate run's containers and answer the line to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// main()
/// ```
pub fn run_peaks_cli(arguments: &[String]) -> Result<String, NativeGateError> {
    let mut parser_arguments: Vec<String> = Vec::new();
    parser_arguments.push(String::from("native-gate-container-peaks"));
    parser_arguments.extend(arguments.iter().cloned());
    let parsed: PeakCliArguments = match PeakCliArguments::try_parse_from(parser_arguments) {
        Ok(found) => found,
        Err(error) => {
            return Err(NativeGateError::new(format!("{error}\n{USAGE}")));
        }
    };
    let log_path: String = match parsed.log {
        Some(found) => found,
        None => return Err(NativeGateError::new(USAGE)),
    };
    let out_path: String = match parsed.out {
        Some(found) => found,
        None => return Err(NativeGateError::new(USAGE)),
    };
    let interval_milliseconds: u64 = parsed
        .interval_ms
        .unwrap_or(GATE_MEMORY_POLL_MILLISECONDS);
    let process_interval_milliseconds: u64 = parsed
        .process_interval_ms
        .unwrap_or(GATE_PROCESS_POLL_MILLISECONDS);
    let deadline_seconds: u64 = parsed
        .deadline_seconds
        .unwrap_or(DEFAULT_DEADLINE_SECONDS);
    let recording: GatePeakRecording = GatePeakRecording {
        log_path: PathBuf::from(log_path),
        out_path: PathBuf::from(out_path),
        root: None,
        user_id: None,
        interval_milliseconds: Some(interval_milliseconds),
        process_interval_milliseconds: Some(process_interval_milliseconds),
        deadline_milliseconds: deadline_seconds.saturating_mul(MILLISECONDS_PER_SECOND),
        roles: None,
    };
    let outcome = match record_gate_container_peaks(&recording) {
        Ok(found) => found,
        Err(error) => return Err(NativeGateError::new(error.to_string())),
    };
    let read_text: String = if outcome.roles_read.is_empty() {
        String::from("no container")
    } else {
        joined_roles(outcome.roles_read.as_slice())
    };
    let ending: String = if outcome.roles_still_running.is_empty() {
        String::from("every container ended")
    } else {
        format!(
            "the deadline came with {} still running",
            joined_roles(outcome.roles_still_running.as_slice())
        )
    };
    return Ok(format!(
        "{} samples of {} written to {}; {}",
        outcome.samples,
        read_text,
        recording.out_path.to_string_lossy(),
        ending
    ));
}

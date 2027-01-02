//! What:
//!  Run one fuzz target in a mount-free container and keep its logs,
//!  corpus and artifacts as evidence.
//! Why:
//!  A target may print on every execution,
//!  so both streams go straight to files instead of a captured buffer,
//!  and the final statistics line decides whether the target really executed inputs.
//!  Captured from `package/git-policy/cli.fuzz/bin/fuzz-run.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const { failure } = await fuzzTarget({ target, evidence, secondsPerTarget });
//! ```

/// Import the campaign's rendered container bounds.
use crate::fuzz_command_bounds::FuzzCommandBounds;
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import container creation,
/// removal,
/// attached start and command execution.
use crate::fuzz_command_process::{
    AttachedOutcome,
    CaptureMode,
    NO_DEADLINE,
    create_container,
    remove_container,
    run_command,
    start_attached_to_files,
};
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import the pair of image names.
use crate::fuzz_options_images::{
    FuzzImages,
    MAX_INPUT_BYTES,
};
/// Import the target record type.
use crate::fuzz_options_targets::FuzzTarget;
/// Import the JavaScript digit-run number parser and number text formatter.
use git_policy_rented_try::rented_options_javascript_text::{
    javascript_number_to_string,
    parse_digit_run_as_number,
};
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import serialization for the exit record.
use serde::Serialize;
/// Import filesystem calls for logs and evidence directories.
use std::fs;
/// Import file reading traits.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import borrowed path type.
use std::path::Path;
/// Import duration for the attached-start ceiling.
use std::time::Duration;

/// What:
///  How much of the end of each stream is searched for final statistics:
///  256 KiB.
/// Why:
///  A long campaign log never loads whole;
///  only its tail carries the final count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statisticsTailBytes = 262_144;
/// ```
const STATISTICS_TAIL_BYTES: u64 = 262_144;
/// What:
///  The line libFuzzer prints before the executed-unit count.
/// Why:
///  The runner reads the first occurrence and the digits after its leading whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statisticsMarker = 'stat::number_of_executed_units:';
/// ```
const STATISTICS_MARKER: &str = "stat::number_of_executed_units:";
/// What:
///  Seconds one fuzz unit may run before libFuzzer reports a timeout: 60.
/// Why:
///  The target container argument carries this bound and the attach ceiling derives from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitTimeoutSeconds = 60;
/// ```
const UNIT_TIMEOUT_SECONDS: u64 = 60;

/// What:
///  `FuzzOutcome` is what one target run found wrong,
///  or no failure when it ran and executed inputs.
/// Why:
///  The campaign records each failure and continues with later targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzOutcome = { readonly failure?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzOutcome {
    /// Failure sentence when the target did not execute inputs or exited nonzero.
    pub failure: Option<String>,
}

/// What:
///  Read the executed-unit count libFuzzer prints at the end of a run.
/// Why:
///  Exit zero alone is not evidence:
///  a setup failure also ends quickly without executing an input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function executedUnitsIn(text: string): number
/// ```
pub fn executed_units_in(text: &str) -> f64 {
    let marker_at: Option<usize> = text.find(STATISTICS_MARKER);
    let Some(marker_index) = marker_at else {
        return 0.0;
    };
    let after_marker: &str = &text[marker_index + STATISTICS_MARKER.len()..];
    let trimmed_both: &str = trim_javascript_whitespace(after_marker);
    let start_offset: usize = if trimmed_both.is_empty() {
        after_marker.len()
    } else {
        after_marker
            .find(trimmed_both)
            .unwrap_or(after_marker.len())
    };
    let after_space: &str = &after_marker[start_offset..];
    if after_space.len() == after_marker.len() {
        return 0.0;
    }
    let bytes: &[u8] = after_space.as_bytes();
    let mut digit_count: usize = 0;
    while digit_count < bytes.len() && bytes[digit_count].is_ascii_digit() {
        digit_count += 1;
    }
    if digit_count == 0 {
        return 0.0;
    }
    return parse_digit_run_as_number(&after_space[..digit_count]);
}

/// What:
///  Read at most the last 256 KiB of one evidence log.
/// Why:
///  The statistics search stays bounded even when a campaign log is very large.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readTail(file: string): Promise<string>
/// ```
fn read_tail(file: &Path) -> Result<String, FuzzCommandError> {
    let mut handle = fs::File::open(file).map_err(|error| {
        return FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        };
    })?;
    let size: u64 = handle
        .metadata()
        .map_err(|error| {
            return FuzzCommandError::Named {
                name: String::from("Error"),
                message: error.to_string(),
            };
        })?
        .len();
    let length: u64 = size.min(STATISTICS_TAIL_BYTES);
    let start: u64 = size - length;
    handle.seek(SeekFrom::Start(start)).map_err(|error| {
        return FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        };
    })?;
    let mut buffer: Vec<u8> = Vec::<u8>::new();
    handle.read_to_end(&mut buffer).map_err(|error| {
        return FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        };
    })?;
    return Ok(String::from_utf8_lossy(buffer.as_slice()).into_owned());
}

/// What:
///  Turn the executed-unit number into the JSON value JavaScript would serialize.
/// Why:
///  `JSON.stringify({ executedUnits: 7 })` writes `7`,
///  and a non-finite value becomes `null`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(executedUnits);
/// ```
fn executed_units_json(number: f64) -> serde_json::Value {
    if !number.is_finite() {
        return serde_json::Value::Null;
    }
    if number.fract() == 0.0 && number >= 0.0 && number <= (u64::MAX as f64) {
        return serde_json::Value::from(number as u64);
    }
    return match serde_json::Number::from_f64(number) {
        Some(serialized) => serde_json::Value::Number(serialized),
        None => serde_json::Value::Null,
    };
}

/// What:
///  One fuzz run's exit record written to `exit.json`.
/// Why:
///  The record keeps exit status,
///  signal and verified executions for later inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: child.exitCode, signal: child.signalCode, executedUnits }
/// ```
#[derive(Serialize)]
struct ExitRecord {
    /// Exit code when the attached start exited by itself.
    status: Option<i32>,
    /// Signal name when a signal ended the attached start.
    signal: Option<String>,
    /// Verified executed-unit count.
    #[serde(rename = "executedUnits")]
    executed_units: serde_json::Value,
}

/// What:
///  Format the exit code the way `String(child.exitCode)` does.
/// Why:
///  A signal-ended process prints `null` in the captured message and exit record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(child.exitCode);
/// ```
fn exit_code_text(status: Option<i32>) -> String {
    return match status {
        Some(code) => code.to_string(),
        None => String::from("null"),
    };
}

/// What:
///  Derive the attached-start deadline from the target's time and unit timeout.
/// Why:
///  libFuzzer ends at its own total time;
///  the ceiling adds the unit timeout and introduces no new number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // podman start --attach has no deadline; libFuzzer ends at -max_total_time.
/// ```
fn attached_deadline(seconds_per_target: u32) -> Duration {
    return Duration::from_secs(u64::from(seconds_per_target).saturating_add(UNIT_TIMEOUT_SECONDS));
}

/// What:
///  Write the exit record to evidence and report one target's verdict.
/// Why:
///  The stdout line and failure sentence both name the exit code and verified executions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(directory, 'exit.json'), `${JSON.stringify({ status, signal, executedUnits })}\n`);
/// if ((child.exitCode !== 0) || (executedUnits < 1)) { ... }
/// ```
fn record_outcome(
    runtime: &mut FuzzCommandRuntime<'_>,
    target: &FuzzTarget,
    directory: &Path,
    attached: &AttachedOutcome,
    executed_units: f64,
) -> Result<FuzzOutcome, FuzzCommandError> {
    let record = ExitRecord {
        status: attached.status,
        signal: attached.signal.clone(),
        executed_units: executed_units_json(executed_units),
    };
    let serialized: String = serde_json::to_string(&record).map_err(|error| {
        return FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        };
    })?;
    let record_text: String = format!("{serialized}\n");
    fs::write(directory.join("exit.json"), record_text.as_bytes()).map_err(|error| {
        return FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        };
    })?;
    let units_text: String = javascript_number_to_string(executed_units);
    let evidence_text: String = directory.to_string_lossy().into_owned();
    if attached.status != Some(0) || executed_units < 1.0 {
        let code_text: String = exit_code_text(attached.status);
        let line: String = format!(
            "{}: FAILED, exit {code_text}, {units_text} executions; evidence {evidence_text}",
            target.name
        );
        crate::fuzz_command_output::stdout_line(runtime.output, line.as_str());
        return Ok(FuzzOutcome {
            failure: Some(format!(
                "{} exited {code_text} after {units_text} verified executions",
                target.name
            )),
        });
    }
    let line: String = format!(
        "{}: {units_text} executions, exit 0; evidence {evidence_text}",
        target.name
    );
    crate::fuzz_command_output::stdout_line(runtime.output, line.as_str());
    return Ok(FuzzOutcome {
        failure: None,
    });
}

/// What:
///  Run the fuzzer inside one created container and copy its corpus and artifacts out.
/// Why:
///  Logs go straight to files and both browser streams are tailed for the final statistics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn('podman', ['start', '--attach', container.id], { stdio: ['ignore', stdoutFile.fd, stderrFile.fd] });
/// await once(child, 'close');
/// await runCommand({ command: 'podman', args: ['cp', `${container.id}:/fuzz/corpus/${target.name}`, join(directory, 'corpus')] });
/// await runCommand({ command: 'podman', args: ['cp', `${container.id}:/fuzz/artifacts/${target.name}`, join(directory, 'artifacts')] });
/// ```
fn fuzz_in_created_container(
    runtime: &mut FuzzCommandRuntime<'_>,
    container_id: &str,
    target: &FuzzTarget,
    evidence: &Path,
    seconds_per_target: u32,
) -> Result<FuzzOutcome, FuzzCommandError> {
    let directory = evidence.join(target.name);
    fs::create_dir_all(&directory).map_err(|error| {
        return FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        };
    })?;
    let stdout_log = directory.join("stdout.log");
    let stderr_log = directory.join("stderr.log");
    let attached: AttachedOutcome = start_attached_to_files(
        runtime,
        container_id,
        stdout_log.as_path(),
        stderr_log.as_path(),
        attached_deadline(seconds_per_target),
    )?;
    let corpus_arguments: Vec<String> = vec![
        String::from("cp"),
        format!("{container_id}:/fuzz/corpus/{}", target.name),
        directory.join("corpus").to_string_lossy().into_owned(),
    ];
    let _corpus = run_command(
        runtime,
        "podman",
        corpus_arguments.as_slice(),
        CaptureMode::Forward,
        false,
        NO_DEADLINE,
    )?;
    let artifact_arguments: Vec<String> = vec![
        String::from("cp"),
        format!("{container_id}:/fuzz/artifacts/{}", target.name),
        directory.join("artifacts").to_string_lossy().into_owned(),
    ];
    let _artifacts = run_command(
        runtime,
        "podman",
        artifact_arguments.as_slice(),
        CaptureMode::Forward,
        false,
        NO_DEADLINE,
    )?;
    let stdout_tail: String = read_tail(stdout_log.as_path())?;
    let stderr_tail: String = read_tail(stderr_log.as_path())?;
    let combined: String = format!("{stdout_tail}\n{stderr_tail}");
    let executed_units: f64 = executed_units_in(combined.as_str());
    return record_outcome(
        runtime,
        target,
        directory.as_path(),
        &attached,
        executed_units,
    );
}

/// What:
///  Fuzz one target to its time limit and always force-remove its container.
/// Why:
///  A failed target still retains its logs and artifacts,
///  and the container is removed whether the target passed or failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fuzzTarget({ target, evidence, secondsPerTarget }): Promise<FuzzOutcome>
/// ```
pub fn fuzz_target(
    runtime: &mut FuzzCommandRuntime<'_>,
    target: &FuzzTarget,
    evidence: &Path,
    seconds_per_target: u32,
    bounds: &FuzzCommandBounds,
    images: &FuzzImages,
) -> Result<FuzzOutcome, FuzzCommandError> {
    let mut arguments: Vec<String> = vec![String::from("create")];
    arguments.extend(bounds.run_limits.clone());
    arguments.extend([
        images.run_image.clone(),
        format!("/fuzz/bin/{}", target.name),
        format!("/fuzz/corpus/{}", target.name),
        format!("-max_total_time={seconds_per_target}"),
        format!("-max_len={MAX_INPUT_BYTES}"),
        String::from("-rss_limit_mb=1536"),
        format!("-timeout={UNIT_TIMEOUT_SECONDS}"),
        String::from("-print_final_stats=1"),
        format!("-artifact_prefix=/fuzz/artifacts/{}/", target.name),
        format!("-dict=/fuzz/dictionary/{}", target.dictionary),
    ]);
    let container_id: String = create_container(runtime, arguments.as_slice())?;
    let body_result = fuzz_in_created_container(
        runtime,
        container_id.as_str(),
        target,
        evidence,
        seconds_per_target,
    );
    let cleanup_result = remove_container(runtime, container_id.as_str());
    return match body_result {
        Err(error) => Err(error),
        Ok(outcome) => {
            cleanup_result?;
            Ok(outcome)
        }
    };
}

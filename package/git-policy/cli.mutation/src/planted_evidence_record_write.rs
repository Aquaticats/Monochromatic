//! Atomic writing of the planted-controls record and its sync step.
//!
//! What:
//!  Writes a sibling temporary file exclusively,
//!  syncs it through GNU coreutils with a bounded wait,
//!  renames it over the destination and removes the temporary on every failure.
//! Why:
//!  A reader sees all of a record or none,
//!  and a crash leaves no torn record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-record.ts: writeFileAtomically, writePlantedControlsRecord
//! ```

/// Import the shared pretty JSON writer that adds the final newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(record, null, 2)}\n`
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// Import the shared evidence JSON renderer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, null, 2) + '\n'
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::evidence_json;
/// Import the planted controls record file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(evidence, plantedControlsRecordName)
/// ```
use crate::planted_evidence_record::PLANTED_CONTROLS_RECORD_NAME;
/// Import the planted evidence refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NativeVerificationError
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the bounded one-shot program runner from the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCommand({ command: 'sync', args: ['--data', '--', path], deadlineMilliseconds })
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import file creation and write calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, rename, rm } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
/// `OpenOptions` opens one file with explicit create and append flags;
/// its sibling `std::fs::write` would truncate an existing proof file.
/// Why:
/// the record writer creates its temporary proof file through this builder.
use std::fs::OpenOptions;
/// Import the writer trait for writing the temporary text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await file.writeFile(text)
/// ```
use std::io::Write;
/// Import the owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string paths
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the atomic counter for distinct sibling temporary names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// randomUUID()
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Import monotonic time text for a unique temporary suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now()
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};
/// Import the shared process supervisor command type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ChildProcess
/// ```
use std::process::Command;
/// Import the deadline duration type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// number milliseconds
/// ```
use std::time::Duration;

/// Sync stall bound sized against recorded write-and-sync readings.
///
/// What:
///  `u64` milliseconds because deadlines and process waits use millisecond counts.
/// Why:
///  The captured bound leaves room beyond the largest observed sync time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SYNC_DEADLINE_MILLISECONDS: number = 60_000;
/// ```
pub const SYNC_DEADLINE_MILLISECONDS: u64 = 60_000;

/// Counter that makes temporary suffixes unique within this process.
///
/// What:
///  An atomic unsigned counter;
///  its siblings a mutex or random identifier would cost more.
/// Why:
///  Two writers in one process never choose the same sibling path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let temporaryCounter = 0;
/// ```
static TEMPORARY_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Build the temporary sibling path of one destination.
///
/// What:
///  Joins the destination text with process id,
///  nanosecond reading and counter,
///  ending in `.tmp`.
/// Why:
///  A reader looking for the destination name never sees a partial write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${file}.${process.pid}.${randomUUID()}.tmp`
/// ```
fn temporary_path_of(file: &Path) -> PathBuf {
    let file_text: String = file.to_string_lossy().into_owned();
    let pid: u32 = std::process::id();
    let counter: u64 = TEMPORARY_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_nanos(),
        Err(_error) => 0,
    };
    return PathBuf::from(format!("{file_text}.{pid}.{nanos}-{counter}.tmp"));
}

/// Build the GNU coreutils sync command for one temporary path.
///
/// What:
///  Uses the direct argument array `sync --data -- <path>`.
/// Why:
///  Tests can inspect the program and arguments without starting a shell or a stand-in program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command: 'sync', args: ['--data', '--', path] }
/// ```
pub fn sync_command_for(path: &Path) -> Command {
    let mut command: Command = Command::new("sync");
    command.args(["--data", "--"]);
    command.arg(path.as_os_str());
    return command;
}

/// Run the default sync for one written temporary path under its deadline.
///
/// What:
///  Runs the GNU coreutils command through the bounded supervisor and formats refusals as NativeVerificationError details.
/// Why:
///  A failed or stalled sync must stop publication before rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runSync({ command: 'sync', args: ['--data', '--', path], deadlineMilliseconds: 60_000 })
/// ```
fn run_default_sync(path: &Path, deadline_milliseconds: u64) -> Result<(), PlantedEvidenceError> {
    let mut command: Command = sync_command_for(path);
    let output: std::process::Output = match output_of_within_bound(
        &mut command,
        Duration::from_millis(deadline_milliseconds),
    ) {
        Ok(finished) => finished,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::TimedOut {
                return Err(PlantedEvidenceError::verification(format!(
                    "sync --data was still running after {deadline_milliseconds} ms, the bound it is given, so it and everything it started were stopped."
                )));
            }
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(PlantedEvidenceError::verification(
                    "sync --data could not start or its output could not be read. spawn sync ENOENT"
                        .to_string(),
                ));
            }
            return Err(PlantedEvidenceError::verification(format!(
                "sync --data could not start or its output could not be read. spawn sync {error}"
            )));
        }
    };
    if output.status.success() {
        return Ok(());
    }
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let status_text: String = match output.status.code() {
        Some(code) => format!("status {code}, signal none"),
        None => "status none, signal a terminating signal".to_string(),
    };
    return Err(PlantedEvidenceError::verification(format!(
        "sync --data failed ({status_text}). {stderr_text}"
    )));
}

/// Remove a temporary path after a failed write or sync,
/// ignoring absence.
///
/// What:
///  Deletes one path and ignores only `NotFound`.
/// Why:
///  A failed publication must not leave a temporary record behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(temporary, { force: true })
/// ```
fn remove_temporary(path: &Path) {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return;
            }
        }
    }
}

/// Write text to a fresh temporary sibling and return its path.
///
/// What:
///  Uses create-new file creation,
///  writing the bytes exclusively.
/// Why:
///  An existing stale path must never be overwritten before publication.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(temporary, text, { flag: 'wx', encoding: 'utf8' })
/// ```
fn write_temporary(file: &Path, text: &str) -> Result<PathBuf, PlantedEvidenceError> {
    let mut attempt: u32 = 0;
    loop {
        attempt += 1;
        let temporary: PathBuf = temporary_path_of(file);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(temporary.as_path())
        {
            Ok(mut handle) => {
                match handle.write_all(text.as_bytes()) {
                    Ok(()) => return Ok(temporary),
                    Err(error) => {
                        drop(handle);
                        remove_temporary(temporary.as_path());
                        return Err(PlantedEvidenceError::from_io(&error));
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && attempt < 8 => {
                continue;
            }
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        }
    }
}

/// Write one file so a reader sees all of it or none.
///
/// What:
///  Writes a sibling temporary file,
///  syncs it through the injected sync callback,
///  then renames it over the destination,
///  cleaning up on any failure.
/// Why:
///  Tests inject the sync result while production uses GNU coreutils.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileAtomically({ file, text, runSync })
/// ```
pub fn write_file_atomically_with_sync(
    file: &Path,
    text: &str,
    run_sync: &mut dyn FnMut(&Path, u64) -> Result<(), PlantedEvidenceError>,
) -> Result<(), PlantedEvidenceError> {
    let temporary: PathBuf = write_temporary(file, text)?;
    let sync_result: Result<(), PlantedEvidenceError> =
        run_sync(temporary.as_path(), SYNC_DEADLINE_MILLISECONDS);
    if let Err(error) = sync_result {
        remove_temporary(temporary.as_path());
        let detail: String = error.js_string();
        return Err(PlantedEvidenceError::verification(format!(
            "Cannot sync {} with GNU coreutils: {detail}",
            temporary.display()
        )));
    }
    match fs::rename(temporary.as_path(), file) {
        Ok(()) => return Ok(()),
        Err(error) => {
            remove_temporary(temporary.as_path());
            return Err(PlantedEvidenceError::from_io(&error));
        }
    }
}

/// Write one file atomically using the production GNU coreutils sync.
///
/// What:
///  Calls `write_file_atomically_with_sync` with `run_default_sync`.
/// Why:
///  The exported writer uses the recorded 60 second sync bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileAtomically({ file, text })
/// ```
pub fn write_file_atomically(file: &Path, text: &str) -> Result<(), PlantedEvidenceError> {
    return write_file_atomically_with_sync(file, text, &mut run_default_sync);
}

/// Write the planted-controls passed record into an evidence directory.
///
/// What:
///  Joins the fixed record name,
///  renders pretty JSON with one final newline and writes it atomically.
/// Why:
///  The proof reader in either implementation finds the same path and bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePlantedControlsRecord({ evidence, record }): Promise<string>
/// ```
pub fn write_planted_controls_record(
    evidence: &Path,
    record: &JsValue,
) -> Result<PathBuf, PlantedEvidenceError> {
    let file: PathBuf = evidence.join(PLANTED_CONTROLS_RECORD_NAME);
    let text: String = evidence_json(record);
    write_file_atomically(file.as_path(), text.as_str())?;
    return Ok(file);
}

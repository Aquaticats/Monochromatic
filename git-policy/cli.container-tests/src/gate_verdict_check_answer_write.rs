//! Writing one gate's answer records atomically beside its log.
//!
//! Each record is written to a partial file of its own and renamed into place,
//! so a reader sees the record as it stood before or after one write.

/// Import the JSON serialization derive.
///
/// What:
///     `Serialize` makes a struct write as a JSON object in field declaration order;
///     its sibling a `serde_json::Value` map would sort keys and break the fixture's bytes.
/// Why:
///     the answer records have a fixed key order captured by the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(record, null, 2)
/// ```
use serde::Serialize;
/// Import `Path` to join record file names into the answers folder.
///
/// What:
///     `Path` is Rust's borrowed filesystem path;
///     the `PathBuf` sibling owns its buffer and is built by `join`.
/// Why:
///     joining names with `Path` gives the same separators as the platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;
/// Import the atomic counter that keeps partial file names unique.
///
/// What:
///     `AtomicU64` is a thread-safe counter and `Ordering` selects its memory ordering;
///     a `Mutex<u64>` sibling would lock on every write.
/// Why:
///     two concurrent writers in one process must never share a partial file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let counter = 0;
/// ```
use std::sync::atomic::AtomicU64;
/// Import the relaxed ordering that is enough for a unique suffix.
///
/// What:
///     `Ordering::Relaxed` orders only the counter operation itself.
/// Why:
///     the suffix only needs to differ between writers,
///     not publish other data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// counter += 1;
/// ```
use std::sync::atomic::Ordering;

/// Import the record naming functions this writer's file names come from.
///
/// What:
///     `answer_file_name_of`,
///     `ended_answer_file_name` and `started_answer_file_name` name the three record files.
/// Why:
///     reader and writer share one naming rule for each record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerFileNameOf, endedAnswerFileName, startedAnswerFileName } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_names::{
    answer_file_name_of,
    ended_answer_file_name,
    started_answer_file_name,
};
/// Import the answer record types written by this module.
///
/// What:
///     `CheckAnswer` and `NamedCheck` are the caller's values.
/// Why:
///     the writers serialize one answer and the start record's check list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckAnswer, NamedCheck } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_types::{
    CheckAnswer,
    NamedCheck,
};
/// Import the schema version constant every record carries.
///
/// What:
///     `CHECK_ANSWERS_SCHEMA_VERSION` is the number readers of a later shape use.
/// Why:
///     every record writer stamps the same version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkAnswersSchemaVersion } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_constants::CHECK_ANSWERS_SCHEMA_VERSION;
/// Import the refusal type a write failure returns.
///
/// What:
///     `NativeGateError` is the gate command's refusal error.
/// Why:
///     a record that cannot be written is reported through the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// Counter that makes every partial file name unique within one process.
///
/// What:
///     a process-wide `AtomicU64` starts at zero and increments per write.
/// Why:
///     the partial file name includes it beside the process id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // randomUUID() makes each partial unique.
/// ```
static PARTIAL_COUNTER: AtomicU64 = AtomicU64::new(0);

/// One started record's serialized shape.
///
/// What:
///     `StartedRecord` borrows the start fields and the checks for one write.
/// Why:
///     serde writes its fields in the TypeScript record's key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, gate, unit, commit, worktree, checks }
/// ```
#[derive(Serialize)]
struct StartedRecord<'a> {
    /// The record schema version.
    #[serde(rename = "schemaVersion")]
    schema_version: u64,
    /// The gate unit the answers belong to.
    gate: &'a str,
    /// The unit the checks run as.
    unit: &'a str,
    /// The commit the gate was moved to.
    commit: &'a str,
    /// The worktree the checks ran in.
    worktree: &'a str,
    /// The checks the run started.
    checks: Vec<NamedCheckRecord<'a>>,
}

/// One check entry in a started record.
///
/// What:
///     `NamedCheckRecord` borrows a task and its label.
/// Why:
///     serde writes `task` before `label` as the fixture shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { task, label }
/// ```
#[derive(Serialize)]
struct NamedCheckRecord<'a> {
    /// The task as the command line named it.
    task: &'a str,
    /// The label its answer file carries.
    label: &'a str,
}

/// One answer record's serialized shape.
///
/// What:
///     `AnswerRecord` borrows one check answer for one write.
/// Why:
///     serde writes `schemaVersion`,
///     then the answer fields in the fixture order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, ...answer }
/// ```
#[derive(Serialize)]
struct AnswerRecord<'a> {
    /// The record schema version.
    #[serde(rename = "schemaVersion")]
    schema_version: u64,
    /// The task as the run named it.
    task: &'a str,
    /// The scope the check ran in.
    scope: &'a str,
    /// Whether the run counts the check as passed.
    passed: bool,
    /// The lines the check printed.
    lines: &'a [String],
}

/// One ended record's serialized shape.
///
/// What:
///     `EndedRecord` carries the schema version and the whole-number status.
/// Why:
///     serde writes `schemaVersion` before `status` as the fixture shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, status }
/// ```
#[derive(Serialize)]
struct EndedRecord {
    /// The record schema version.
    #[serde(rename = "schemaVersion")]
    schema_version: u64,
    /// The status the checks run ended with.
    status: i64,
}

/// Write one text record into the answers folder and move it into place.
///
/// What:
///     creates the folder,
///     writes a uniquely named partial file,
///     and renames it over the final name;
///     any failure is a refusal naming the record.
/// Why:
///     a reader sees the previous record or the new one,
///     never a half-written file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeRecord({ directory, fileName, record }) {
///   await mkdir(directory, { recursive: true });
///   const partial = join(directory, `${fileName}.${process.pid}.${randomUUID()}.partial`);
///   await writeFile(partial, JSON.stringify(record, null, 2) + '\n', 'utf8');
///   await rename(partial, join(directory, fileName));
/// }
/// ```
fn write_record(
    directory: &str,
    file_name: &str,
    text: &str,
) -> Result<(), NativeGateError> {
    if let Err(error) = std::fs::create_dir_all(directory) {
        return Err(NativeGateError::new(format!(
            "the record {} could not be written in {}: {}",
            file_name, directory, error
        )));
    }
    let counter: u64 = PARTIAL_COUNTER.fetch_add(1, Ordering::Relaxed);
    let time_part: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration.as_nanos(),
        Err(_error) => 0,
    };
    let partial_name: String = format!(
        "{}.{}.{}.{}.partial",
        file_name,
        std::process::id(),
        counter,
        time_part
    );
    let partial_path = Path::new(directory).join(partial_name);
    let final_path = Path::new(directory).join(file_name);
    if let Err(error) = std::fs::write(partial_path.as_path(), text) {
        return Err(NativeGateError::new(format!(
            "the record {} could not be written: {}",
            final_path.display(),
            error
        )));
    }
    if let Err(error) = std::fs::rename(partial_path.as_path(), final_path.as_path()) {
        return Err(NativeGateError::new(format!(
            "the record {} could not be moved into place: {}",
            final_path.display(),
            error
        )));
    }
    return Ok(());
}

/// Serialize one record to pretty JSON with a trailing newline.
///
/// What:
///     converts a `Serialize` value through `serde_json::to_string_pretty`,
///     appends one line feed,
///     or returns a refusal naming the record.
/// Why:
///     the fixture holds the exact bytes `JSON.stringify(record, null, 2) + '\n'` writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(record, null, 2)}\n`
/// ```
fn record_text<T: Serialize>(
    record: &T,
    file_name: &str,
) -> Result<String, NativeGateError> {
    match serde_json::to_string_pretty(record) {
        Ok(text) => {
            return Ok(format!("{}\n", text));
        }
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the record {} could not be turned into JSON: {}",
                file_name, error
            )));
        }
    }
}

/// Write the record that says a gate's checks were started,
/// and by which run.
///
/// What:
///     serializes the gate,
///     unit,
///     commit,
///     worktree and checks into `started.json`.
/// Why:
///     an answer folder without a start record is read as nothing started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeAnswersStarted({ directory, gate, unit, commit, worktree, checks });
/// ```
pub fn write_answers_started(
    directory: &str,
    gate: &str,
    unit: &str,
    commit: &str,
    worktree: &str,
    checks: &[NamedCheck],
) -> Result<(), NativeGateError> {
    let mut check_records: Vec<NamedCheckRecord<'_>> = Vec::new();
    for check in checks {
        check_records.push(NamedCheckRecord {
            task: check.task.as_str(),
            label: check.label.as_str(),
        });
    }
    let record = StartedRecord {
        schema_version: CHECK_ANSWERS_SCHEMA_VERSION,
        gate,
        unit,
        commit,
        worktree,
        checks: check_records,
    };
    let file_name: &str = started_answer_file_name();
    let text: String = record_text(&record, file_name)?;
    return write_record(directory, file_name, text.as_str());
}

/// Write one check's answer as the check ends.
///
/// What:
///     serializes the answer into the file its label names.
/// Why:
///     the verdict reader finds each answer by the label the start record has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeCheckAnswerFile({ directory, label, answer });
/// ```
pub fn write_check_answer_file(
    directory: &str,
    label: &str,
    answer: &CheckAnswer,
) -> Result<(), NativeGateError> {
    let record = AnswerRecord {
        schema_version: CHECK_ANSWERS_SCHEMA_VERSION,
        task: answer.task.as_str(),
        scope: answer.scope.as_str(),
        passed: answer.passed,
        lines: answer.lines.as_slice(),
    };
    let file_name: String = answer_file_name_of(label);
    let text: String = record_text(&record, file_name.as_str())?;
    return write_record(directory, file_name.as_str(), text.as_str());
}

/// Write the record of how the run of a gate's checks ended.
///
/// What:
///     serializes the whole-number status into `ended.json`.
/// Why:
///     a missing answer with an end record is one the run never answered for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeAnswersEnded({ directory, status });
/// ```
pub fn write_answers_ended(
    directory: &str,
    status: i64,
) -> Result<(), NativeGateError> {
    let record = EndedRecord {
        schema_version: CHECK_ANSWERS_SCHEMA_VERSION,
        status,
    };
    let file_name: &str = ended_answer_file_name();
    let text: String = record_text(&record, file_name)?;
    return write_record(directory, file_name, text.as_str());
}

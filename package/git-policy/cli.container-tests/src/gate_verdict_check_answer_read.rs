//! Reading one gate's answer records back from the folder its log path names.
//!
//! A record that is missing is a distinct case from a record that is there and cannot be read;
//! the latter is a refusal naming the file,
//! because an answer nobody can read is not an answer nobody gave.

/// Import the JSON map and value types the record parser walks.
///
/// What:
///     `Map` is serde_json's JSON object and `Value` one parsed JSON value.
/// Why:
///     a record is checked field by field with its own refusal sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as Record<string, unknown>
/// ```
use serde_json::Map;
/// Import the JSON value type the parsed record fields hold.
///
/// What:
///     `Value` is one parsed JSON value (its siblings `serde_json::Number`,
///     `String` and `Object` are the variants this reader matches on).
/// Why:
///     each record field is read and type-checked through this enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonValue = string | number | boolean | null | JsonValue[] | { [k: string]: JsonValue };
/// ```
use serde_json::Value;
/// Import `BTreeMap` to store answers by task name.
///
/// What:
///     `BTreeMap` is an ordered map;
///     `HashMap` would not order keys and no ordering is promised by the TypeScript Map either.
/// Why:
///     the reader returns one answer per started check task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, CheckAnswer>()
/// ```
use std::collections::BTreeMap;
/// Import `Path` to join record file names into the answers folder.
///
/// What:
///     `Path` is Rust's borrowed filesystem path;
///     `PathBuf` owns a joined path.
/// Why:
///     the reader follows the same path-joining rule as the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import the schema-independent record naming functions.
///
/// What:
///     `answer_file_name_of`,
///     `answers_directory_of`,
///     `ended_answer_file_name` and `started_answer_file_name` derive every record path.
/// Why:
///     the reader never searches for the newest folder;
///     it derives this gate's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerFileNameOf, answersDirectoryOf, endedAnswerFileName, startedAnswerFileName } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_names::{
    answer_file_name_of,
    answers_directory_of,
    ended_answer_file_name,
    started_answer_file_name,
};
/// Import the record model the reader builds.
///
/// What:
///     `AnswersEnd`,
///     `CheckAnswer`,
///     `GateCheckAnswers` and `NamedCheck` are the shapes `read_gate_check_answers` returns.
/// Why:
///     callers read these typed records rather than raw JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AnswersEnd, CheckAnswer, GateCheckAnswers, NamedCheck } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_types::{
    AnswersEnd,
    CheckAnswer,
    GateCheckAnswers,
    NamedCheck,
};
/// Import the refusal type every malformed or unreadable record raises.
///
/// What:
///     `NativeGateError` is the gate command's refusal error.
/// Why:
///     a record that is there and cannot be read is a refusal naming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// What reading one record's file found:
/// its text,
/// or absence.
///
/// What:
///     `RecordText` is `Missing` or `Read` with owned text.
///     Its sibling an `Option<String>` would collapse absence into a nullish value.
/// Why:
///     each caller says in its own words what a missing record means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordText = { kind: 'missing' } | { kind: 'read'; text: string };
/// ```
enum RecordText {
    /// Nothing has written this record yet.
    Missing,
    /// The record is there and holds this text.
    Read(
        /// What:
        ///     `String` is the owned UTF-8 text the file held (its `&str` sibling
        ///     would borrow the read buffer that is already gone).
        /// Why:
        ///     parsing and refusal messages read the text after the read call returns.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// { kind: 'read', text: string }
        /// ```
        String,
    ),
}

/// Read one record's file,
/// or answer that it is not there.
///
/// What:
///     reads bytes as lossy UTF-8,
///     maps `NotFound` to `Missing`,
///     and refuses every other failure naming the path.
/// Why:
///     a missing answer is a valid state while a present unreadable one is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return { kind: 'read', text: await readFile(path, 'utf8') }; }
/// catch (error) {
///   if (isMissingPathError({ error })) return { kind: 'missing' };
///   throw new NativeGateError(`the record ${path} is there and could not be read: ${String(error)}`);
/// }
/// ```
fn read_record_text(path: &str) -> Result<RecordText, NativeGateError> {
    match std::fs::read(path) {
        Ok(bytes) => {
            return Ok(RecordText::Read(
                String::from_utf8_lossy(&bytes).into_owned(),
            ));
        }
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(RecordText::Missing);
            }
            return Err(NativeGateError::new(format!(
                "the record {} is there and could not be read: {}",
                path, error
            )));
        }
    }
}

/// Parse one record's text as a JSON object.
///
/// What:
///     parses with serde_json,
///     refuses invalid JSON naming the path and the parser's message,
///     and refuses any non-object value naming the path.
/// Why:
///     every record this reader accepts is a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = JSON.parse(text);
/// if (!isObjectRecord(parsed)) throw new NativeGateError(`the record ${path} is not a JSON object, so what it says cannot be read.`);
/// ```
fn parse_record(
    text: &str,
    path: &str,
) -> Result<Map<String, Value>, NativeGateError> {
    match serde_json::from_str::<Value>(text) {
        Ok(value) => match value {
            Value::Object(record) => {
                return Ok(record);
            }
            _other => {
                return Err(NativeGateError::new(format!(
                    "the record {} is not a JSON object, so what it says cannot be read.",
                    path
                )));
            }
        },
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the record {} is not JSON, so what it says cannot be read: {}",
                path, error
            )));
        }
    }
}

/// Read one text field of a record.
///
/// What:
///     looks up `name` and returns it only when it is a JSON string.
/// Why:
///     a missing or non-text field is refused with a sentence naming the field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = record[name];
/// if (typeof value !== 'string') throw new NativeGateError(`the record ${path} holds no text in its "${name}" field, so what it says cannot be read.`);
/// return value;
/// ```
fn text_field_of(
    record: &Map<String, Value>,
    name: &str,
    path: &str,
) -> Result<String, NativeGateError> {
    match record.get(name) {
        Some(Value::String(text)) => {
            return Ok(text.clone());
        }
        _other => {
            return Err(NativeGateError::new(format!(
                "the record {} holds no text in its \"{}\" field, so what it says cannot be read.",
                path, name
            )));
        }
    }
}

/// Read the checks a start record names.
///
/// What:
///     requires a `checks` array and reads each entry's `task` and `label`.
/// Why:
///     the start record is what ties an answer folder to one gate and run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = record.checks;
/// if (!Array.isArray(value)) throw new NativeGateError(`the record ${path} names no list of checks, so which checks it started cannot be read.`);
/// return value.map(...);
/// ```
fn checks_field_of(
    record: &Map<String, Value>,
    path: &str,
) -> Result<Vec<NamedCheck>, NativeGateError> {
    match record.get("checks") {
        Some(Value::Array(entries)) => {
            let mut checks: Vec<NamedCheck> = Vec::new();
            for entry in entries {
                match entry {
                    Value::Object(fields) => {
                        let task: String = text_field_of(fields, "task", path)?;
                        let label: String = text_field_of(fields, "label", path)?;
                        checks.push(NamedCheck {
                            task,
                            label,
                        });
                    }
                    _other => {
                        return Err(NativeGateError::new(format!(
                            "the record {} names a check that is not an object, so what it started cannot be read.",
                            path
                        )));
                    }
                }
            }
            return Ok(checks);
        }
        _other => {
            return Err(NativeGateError::new(format!(
                "the record {} names no list of checks, so which checks it started cannot be read.",
                path
            )));
        }
    }
}

/// Read whether a whole-number status is present.
///
/// What:
///     accepts an integer JSON number,
///     including a float with no fractional part
///     as JavaScript's `Number.isInteger` does;
///     `None` otherwise.
/// Why:
///     the ended record's status is a whole number or the record is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof status === 'number' && Number.isInteger(status) ? status : undefined
/// ```
fn whole_number_status(record: &Map<String, Value>) -> Option<i64> {
    match record.get("status") {
        Some(Value::Number(number)) => {
            if let Some(value) = number.as_i64() {
                return Some(value);
            }
            if let Some(value) = number.as_u64() {
                return i64::try_from(value).ok();
            }
            match number.as_f64() {
                Some(value) => {
                    if value.fract() == 0.0 && value >= i64::MIN as f64 && value <= i64::MAX as f64
                    {
                        return Some(value as i64);
                    }
                    return None;
                }
                None => {
                    return None;
                }
            }
        }
        _other => {
            return None;
        }
    }
}

/// Read how the run of a gate's checks ended,
/// once it has an end record.
///
/// What:
///     a missing `ended.json` means running;
///     a present one must hold a whole-number status.
/// Why:
///     a missing answer with an ended run is told from one still working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endedOf({ path }) {
///   const recordText = await readRecordText({ path });
///   if (recordText.kind === 'missing') return { kind: 'running' };
///   const record = parseRecord({ text: recordText.text, path });
///   if (typeof record.status !== 'number' || !Number.isInteger(record.status))
///     throw new NativeGateError(`the record ${path} holds no whole-number status, so how the run ended cannot be read.`);
///   return { kind: 'ended', status: record.status };
/// }
/// ```
fn ended_of(path: &str) -> Result<AnswersEnd, NativeGateError> {
    match read_record_text(path)? {
        RecordText::Missing => {
            return Ok(AnswersEnd::Running);
        }
        RecordText::Read(text) => {
            let record: Map<String, Value> = parse_record(text.as_str(), path)?;
            match whole_number_status(&record) {
                Some(status) => {
                    return Ok(AnswersEnd::Ended {
                        status,
                    });
                }
                None => {
                    return Err(NativeGateError::new(format!(
                        "the record {} holds no whole-number status, so how the run ended cannot be read.",
                        path
                    )));
                }
            }
        }
    }
}

/// Read one check's answer,
/// or answer that the check has not answered.
///
/// What:
///     a missing answer file means no answer yet;
///     a present one must hold a boolean `passed`,
///     an array of text `lines`,
///     and text `task` and `scope`.
/// Why:
///     a malformed answer is a refusal rather than a silently missing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerAt({ path }) {
///   const recordText = await readRecordText({ path });
///   if (recordText.kind === 'missing') return { kind: 'missing' };
///   const record = parseRecord({ text: recordText.text, path });
///   if (typeof record.passed !== 'boolean') throw new NativeGateError(...);
///   if (!Array.isArray(record.lines) || !record.lines.every((line) => typeof line === 'string'))
///     throw new NativeGateError(...);
///   return { kind: 'answered', answer: { task: textFieldOf(...), scope: textFieldOf(...), passed, lines } };
/// }
/// ```
fn answer_at(path: &str) -> Result<Option<CheckAnswer>, NativeGateError> {
    match read_record_text(path)? {
        RecordText::Missing => {
            return Ok(None);
        }
        RecordText::Read(text) => {
            let record: Map<String, Value> = parse_record(text.as_str(), path)?;
            let passed: bool = match record.get("passed") {
                Some(Value::Bool(value)) => *value,
                _other => {
                    return Err(NativeGateError::new(format!(
                        "the answer {} holds no true or false in its \"passed\" field, so whether the check passed cannot be read.",
                        path
                    )));
                }
            };
            let mut lines: Vec<String> = Vec::new();
            match record.get("lines") {
                Some(Value::Array(entries)) => {
                    for entry in entries {
                        match entry {
                            Value::String(line) => {
                                lines.push(line.clone());
                            }
                            _other => {
                                return Err(NativeGateError::new(format!(
                                    "the answer {} holds no list of lines, so what the check printed cannot be read.",
                                    path
                                )));
                            }
                        }
                    }
                }
                _other => {
                    return Err(NativeGateError::new(format!(
                        "the answer {} holds no list of lines, so what the check printed cannot be read.",
                        path
                    )));
                }
            }
            let task: String = text_field_of(&record, "task", path)?;
            let scope: String = text_field_of(&record, "scope", path)?;
            return Ok(Some(CheckAnswer {
                task,
                scope,
                passed,
                lines,
            }));
        }
    }
}

/// Read what one gate's checks left behind,
/// from the folder its log path names.
///
/// What:
///     reads `started.json`,
///     derives every answer path from its check labels,
///     reads the present answers,
///     reads the gate fields and `ended.json`,
///     and returns the started record or that nothing was started.
/// Why:
///     the verdict prints these answers beside the gate's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readGateCheckAnswers({ logPath });
/// ```
pub fn read_gate_check_answers(log_path: &str) -> Result<GateCheckAnswers, NativeGateError> {
    let directory: String = answers_directory_of(log_path);
    let started_path: String = Path::new(&directory)
        .join(started_answer_file_name())
        .to_string_lossy()
        .into_owned();
    let started_text: String = match read_record_text(started_path.as_str())? {
        RecordText::Missing => {
            return Ok(GateCheckAnswers::NotStarted);
        }
        RecordText::Read(text) => text,
    };
    let started: Map<String, Value> = parse_record(started_text.as_str(), started_path.as_str())?;
    let checks: Vec<NamedCheck> = checks_field_of(&started, started_path.as_str())?;
    let mut answers: BTreeMap<String, CheckAnswer> = BTreeMap::new();
    for check in &checks {
        let answer_path: String = Path::new(&directory)
            .join(answer_file_name_of(check.label.as_str()))
            .to_string_lossy()
            .into_owned();
        match answer_at(answer_path.as_str())? {
            Some(answer) => {
                answers.insert(check.task.clone(), answer);
            }
            None => {
                continue;
            }
        }
    }
    let gate: String = text_field_of(&started, "gate", started_path.as_str())?;
    let unit: String = text_field_of(&started, "unit", started_path.as_str())?;
    let commit: String = text_field_of(&started, "commit", started_path.as_str())?;
    let worktree: String = text_field_of(&started, "worktree", started_path.as_str())?;
    let ended_path: String = Path::new(&directory)
        .join(ended_answer_file_name())
        .to_string_lossy()
        .into_owned();
    let end: AnswersEnd = ended_of(ended_path.as_str())?;
    return Ok(GateCheckAnswers::Started {
        gate,
        unit,
        commit,
        worktree,
        checks,
        end,
        answers,
    });
}

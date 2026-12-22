//! What:
//!  The answer-file reader,
//!  call recorder and standard-stream writers shared by the shutdown-unmount
//!  fixture stand-ins.
//! Why:
//!  Every inert stand-in records the same call shape and reads one fixture's
//!  answers file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args, env }) + '\n');
//! ```

/// Import the call-record serializer.
/// What:
///     `Serialize` writes one recorded invocation as a JSON object.
/// Why:
///     Tests compare the recorded call list with the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ program, args, env });
/// ```
use serde::Serialize;

/// Import the parsed JSON answer type.
/// What:
///     `Value` reads the fixture's answers object,
///     its strings and numbers.
/// Why:
///     Each stand-in verb reads its answer from the case's own answer file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde_json::Value;

/// Import the sorted map used for the recorded node environment.
/// What:
///     `BTreeMap` keys variable names deterministically,
///     with a `None` value recorded as JSON null.
/// Why:
///     The captured node invocation record holds the named home and XDG
///     variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env: Record<string, string | null> = {};
/// ```
use std::collections::BTreeMap;

/// Import filesystem and standard I/O operations.
/// What:
///     `OpenOptions` appends call records,
///     `read_to_string` reads the answers file,
///     and `Write` writes calls and streams.
/// Why:
///     The stand-ins answer and record without spawning any real tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
};
use std::io::{
    self,
    Write,
};

/// Import the borrowed path type.
/// What:
///     `Path` begins the optional answer-file path.
/// Why:
///     A fixture may omit the answers file for a case that needs no special
///     answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = process.env.CAPTURE_ANSWERS;
/// ```
use std::path::PathBuf;

/// What:
///  One recorded stand-in invocation.
/// Why:
///  The fixture compares the exact program,
///  argument array and,
///  for the recipe child only,
///  the selected environment record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { program, args, ...(env ? { env } : {}) }
/// ```
#[derive(Debug, Serialize)]
pub(crate) struct RecordedCall {
    /// What:
    ///  The stand-in program name,
    ///  such as `mvm`,
    ///  `node` or `tar`.
    /// Why:
    ///  A case checks which programs the driver invoked and in what order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// program: 'mvm';
    /// ```
    pub program: &'static str,
    /// What:
    ///  The complete argument words the driver passed to that program.
    /// Why:
    ///  The captured cases pin every option,
    ///  log path and guest command line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// args: [...process.argv.slice(2)];
    /// ```
    pub args: Vec<String>,
    /// What:
    ///  The named environment record for a `node` recipe call,
    ///  or absent for the other programs.
    /// Why:
    ///  The check-home behavior is observed through the recipe child's
    ///  environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// env: { HOME, TMPDIR, TMP, XDG_RUNTIME_DIR, DBUS_SESSION_BUS_ADDRESS };
    /// ```
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<BTreeMap<String, Option<String>>>,
}

/// What:
///  Read one optional integer answer field.
/// Why:
///  Status fields in the answers file are JSON numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof answer.status === 'number' ? answer.status : undefined;
/// ```
pub(crate) fn integer_answer(
    object: &Value,
    key: &str,
) -> Option<i32> {
    return object
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|number| return i32::try_from(number).ok());
}

/// What:
///  Read one optional text answer field.
/// Why:
///  The listing answer prints its captured stdout and stderr text straight to
///  the command's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof answer.stdout === 'string' ? answer.stdout : '';
/// ```
pub(crate) fn text_answer<'answer>(
    object: &'answer Value,
    key: &str,
) -> &'answer str {
    return object.get(key).and_then(Value::as_str).unwrap_or("");
}

/// What:
///  Read one optional answer object field.
/// Why:
///  The listing answer is one object and the recipe failures are another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answers[key];
/// ```
pub(crate) fn answer_value<'answer>(
    answers: &'answer Value,
    key: &str,
) -> Option<&'answer Value> {
    return answers.get(key);
}

/// What:
///  Read one environment variable required by a fixture stand-in.
/// Why:
///  Every case names its own call record and answers file rather than using
///  process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CAPTURE_ANSWERS;
/// ```
pub(crate) fn required_environment(name: &str) -> Result<String, String> {
    return match std::env::var(name) {
        Ok(value) => Ok(value),
        Err(error) => Err(format!(
            "stand-in environment {name} is unreadable: {error}"
        )),
    };
}

/// What:
///  Read one optional environment variable that names a file path.
/// Why:
///  A missing optional answer file is an empty answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CAPTURE_ANSWERS;
/// ```
fn optional_path(name: &str) -> Option<PathBuf> {
    return match std::env::var(name) {
        Ok(value) if !value.is_empty() => Some(PathBuf::from(value)),
        Ok(_empty) => None,
        Err(_absent) => None,
    };
}

/// What:
///  Parse the case's answers file,
///  or answer an empty value when none exists.
/// Why:
///  Cases that need no special answer may omit the answers file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
pub(crate) fn read_answers() -> Result<Value, String> {
    let answers_path: Option<PathBuf> = optional_path("CAPTURE_ANSWERS");
    let Some(path) = answers_path else {
        return Ok(Value::Null);
    };
    let text: String = match read_to_string(path.as_path()) {
        Ok(found) => found,
        Err(error) => return Err(format!("the answers file could not be read: {error}")),
    };
    return match serde_json::from_str(text.as_str()) {
        Ok(parsed) => Ok(parsed),
        Err(error) => Err(format!("the answers file is not JSON: {error}")),
    };
}

/// What:
///  Append one invocation record as one JSON line.
/// Why:
///  A case reads the driver's complete call sequence after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
pub(crate) fn record_call(call: &RecordedCall) -> Result<(), String> {
    let calls_path: PathBuf = PathBuf::from(required_environment("CAPTURE_CALLS")?);
    let serialized: String = match serde_json::to_string(call) {
        Ok(text) => text,
        Err(error) => return Err(format!("the call record could not be written: {error}")),
    };
    let mut file = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_path())
    {
        Ok(opened) => opened,
        Err(error) => return Err(format!("the calls file could not be opened: {error}")),
    };
    if let Err(error) = file.write_all(serialized.as_bytes()) {
        return Err(format!("the calls file could not be written: {error}"));
    }
    if let Err(error) = file.write_all(b"\n") {
        return Err(format!("the calls file could not be written: {error}"));
    }
    return Ok(());
}

/// What:
///  Write bytes to standard output and flush them.
/// Why:
///  The supervisor captures each stream before the stand-in exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
pub(crate) fn write_standard_output(text: &str) -> Result<(), String> {
    let mut stream = io::stdout();
    if let Err(error) = stream.write_all(text.as_bytes()) {
        return Err(format!("standard output could not be written: {error}"));
    }
    if let Err(error) = stream.flush() {
        return Err(format!("standard output could not be flushed: {error}"));
    }
    return Ok(());
}

/// What:
///  Write bytes to standard error and flush them.
/// Why:
///  The supervisor captures both streams into the command's log or answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text);
/// ```
pub(crate) fn write_standard_error(text: &str) -> Result<(), String> {
    let mut stream = io::stderr();
    if let Err(error) = stream.write_all(text.as_bytes()) {
        return Err(format!("standard error could not be written: {error}"));
    }
    if let Err(error) = stream.flush() {
        return Err(format!("standard error could not be flushed: {error}"));
    }
    return Ok(());
}

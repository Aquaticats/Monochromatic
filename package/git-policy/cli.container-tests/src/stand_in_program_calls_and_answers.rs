//! What:
//!  Call recording and prepared-answer replay shared by the stand-in programs.
//! Why:
//!  The inert stand-ins of both Git test packages append the same JSON lines,
//!  advance the same counters and emit the same answer streams,
//!  so one shared module keeps every recorded file's shape and one answer rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, answers.length - 1)] ?? null;
//! ```

/// Import the serializer that writes each recorded call as one JSON line.
use serde::Serialize;
/// Import the parsed JSON value the scripted answers are read into.
use serde_json::Value;
/// Import the sorted map that keeps the per-program call counters in a fixed order.
use std::collections::BTreeMap;
/// Import the operating-system string type of one process argument word.
use std::ffi::OsStr;
/// Import the filesystem calls the recorder and answer reader make.
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
    write,
};
/// Import the byte writer for call lines and standard streams.
use std::io::Write;
/// Import the trait that sets a file's mode when opening it.
use std::os::unix::fs::OpenOptionsExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the exit call a missing stand-in variable uses.
use std::process::exit;

/// The owner-only mode the settling stand-in writes its call log with.
pub const OWNER_ONLY_MODE: u32 = 0o600;
/// The counters file name the shared answer replay advances.
const ANSWER_COUNTERS_FILE: &str = "standin-counters.json";
/// The answers folder name every case folder holds.
const ANSWERS_FOLDER: &str = "standins";
/// The fallback text for a record that cannot be serialized to JSON.
const FALLBACK_RECORD_TEXT: &str = "null";

/// The stand-in name this executable was reached under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(process.argv[1]);
/// ```
pub fn invoked_program_name() -> String {
    let Some(first_word) = std::env::args_os().next() else {
        return String::new();
    };
    return program_name_of(first_word.as_os_str());
}

/// The final path component of one invoked program word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(word);
/// ```
pub fn program_name_of(word: &OsStr) -> String {
    return Path::new(word)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
}

/// Read one required environment variable or end with status two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env[variable]) { console.error(`${label}: ${variable} is missing`); process.exit(2); }
/// ```
pub fn required_environment(
    variable: &str,
    label: &str,
) -> String {
    return match std::env::var(variable) {
        Ok(text) => text,
        Err(_missing) => {
            eprintln!("{label}: {variable} is missing");
            exit(2);
        }
    };
}

/// Read the disposable case folder named by one required environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caseDirectory = process.env[variable];
/// ```
pub fn case_directory(
    variable: &str,
    label: &str,
) -> PathBuf {
    return PathBuf::from(required_environment(variable, label));
}

/// Read one optional string member from an answer object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof answer[key] === 'string' ? answer[key] : undefined;
/// ```
pub fn text_field<'answer>(
    answer: &'answer Value,
    key: &str,
) -> Option<&'answer str> {
    return answer.get(key).and_then(Value::as_str);
}

/// Read one optional string member from an optional answer object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value?.[key] === 'string' ? value[key] : undefined;
/// ```
pub fn text_at<'value>(
    value: Option<&'value Value>,
    key: &str,
) -> Option<&'value str> {
    return value.and_then(|object| return text_field(object, key));
}

/// Read one program's scripted answers from its case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let answers = []; try { answers = JSON.parse(readFileSync(join(dir, 'standins', `${program}.json`), 'utf8')); } catch {}
/// ```
pub fn answers_of(
    case_dir: &Path,
    program: &str,
) -> Vec<Value> {
    let answers_path: PathBuf = case_dir
        .join(ANSWERS_FOLDER)
        .join(format!("{program}.json"));
    let Ok(text) = read_to_string(answers_path) else {
        return Vec::new();
    };
    return serde_json::from_str::<Vec<Value>>(text.as_str()).unwrap_or_default();
}

/// Read one counters map and advance one key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[key] ?? 0; counters[key] = index + 1;
/// ```
fn next_counter_entry(
    counters_path: &Path,
    key: &str,
) -> (usize, Option<String>) {
    let mut counters: BTreeMap<String, usize> = match read_to_string(counters_path) {
        Ok(text) => serde_json::from_str(text.as_str()).unwrap_or_default(),
        Err(_missing) => BTreeMap::new(),
    };
    let index: usize = counters.get(key).copied().unwrap_or(0);
    counters.insert(key.to_owned(), index.saturating_add(1));
    let serialized: Option<String> = serde_json::to_string(&counters).ok();
    return (index, serialized);
}

/// Read one call index from a case folder's counters file and advance it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[key] ?? 0; counters[key] = index + 1; writeFileSync(path, JSON.stringify(counters));
/// ```
pub fn next_call_index(
    case_dir: &Path,
    counters_file: &str,
    key: &str,
) -> usize {
    let counters_path: PathBuf = case_dir.join(counters_file);
    let (index, serialized): (usize, Option<String>) =
        next_counter_entry(counters_path.as_path(), key);
    if let Some(text) = serialized {
        let _written: std::io::Result<()> = write(counters_path.as_path(), text);
    }
    return index;
}

/// Read one call index from one counters path and advance it or report the failed write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[key] ?? 0; counters[key] = index + 1; writeFileSync(path, JSON.stringify(counters));
/// ```
pub fn advance_counter(
    counters_path: &Path,
    key: &str,
) -> Result<usize, String> {
    let (index, serialized): (usize, Option<String>) = next_counter_entry(counters_path, key);
    let Some(text) = serialized else {
        return Err(String::from("the call counters cannot be written as JSON"));
    };
    write(counters_path, text).map_err(|error| return error.to_string())?;
    return Ok(index);
}

/// Choose one answer from an answer list and advance its call counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return answers[Math.min(index, answers.length - 1)] ?? null;
/// ```
pub fn next_answer(
    case_dir: &Path,
    program: &str,
    answers: &[Value],
) -> Value {
    let index: usize = next_call_index(case_dir, ANSWER_COUNTERS_FILE, program);
    if answers.is_empty() {
        return Value::Null;
    }
    let chosen_index: usize = index.min(answers.len().saturating_sub(1));
    return answers[chosen_index].clone();
}

/// Read one program's answers and choose the answer of this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = readAnswers(dir, program); return answers[Math.min(index, answers.length - 1)] ?? null;
/// ```
pub fn next_answer_of(
    case_dir: &Path,
    program: &str,
) -> Value {
    let answers: Vec<Value> = answers_of(case_dir, program);
    return next_answer(case_dir, program, answers.as_slice());
}

/// One recorded program call with the shared `program` and `args` fields.
#[derive(Serialize)]
struct ProgramCall<'arguments> {
    /// The program name the call ran as.
    program: &'arguments str,
    /// The complete argument array the call carried.
    args: &'arguments [String],
}

/// Append one serialized record as a JSON line with one optional creation mode.
fn append_record_line_with_mode<T: Serialize>(
    path: &Path,
    record: &T,
    mode: Option<u32>,
) -> Result<(), String> {
    let line: String = serde_json::to_string(record).map_err(|error| return error.to_string())?;
    let mut options: OpenOptions = OpenOptions::new();
    options.create(true).append(true);
    if let Some(file_mode) = mode {
        let _mode_set: &mut OpenOptions = options.mode(file_mode);
    }
    let mut file = options
        .open(path)
        .map_err(|error| return error.to_string())?;
    file.write_all(format!("{line}\n").as_bytes())
        .map_err(|error| return error.to_string())?;
    return Ok(());
}

/// Append one serialized record as a JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path, JSON.stringify(record) + '\n');
/// ```
pub fn append_record_line<T: Serialize>(
    path: &Path,
    record: &T,
) -> Result<(), String> {
    return append_record_line_with_mode(path, record, None);
}

/// Append one serialized record as a JSON line and create it owner-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path, JSON.stringify(record) + '\n', { mode: 0o600 });
/// ```
pub fn append_record_line_owner_only<T: Serialize>(
    path: &Path,
    record: &T,
) -> Result<(), String> {
    return append_record_line_with_mode(path, record, Some(OWNER_ONLY_MODE));
}

/// Append one program call record at an explicit log path and mode.
fn append_program_call_with_mode(
    path: &Path,
    program: &str,
    arguments: &[String],
    mode: Option<u32>,
) -> Result<(), String> {
    let record = ProgramCall {
        program,
        args: arguments,
    };
    return append_record_line_with_mode(path, &record, mode);
}

/// Append one program call record at an explicit log path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path, JSON.stringify({ program, args }) + '\n');
/// ```
pub fn append_program_call(
    path: &Path,
    program: &str,
    arguments: &[String],
) -> Result<(), String> {
    return append_program_call_with_mode(path, program, arguments, None);
}

/// Append one program call record to a named log in the case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(join(caseDir, logName), JSON.stringify({ program, args }) + '\n');
/// ```
pub fn record_program_call(
    case_dir: &Path,
    log_name: &str,
    program: &str,
    arguments: &[String],
    mode: Option<u32>,
) {
    let calls_path: PathBuf = case_dir.join(log_name);
    let _recorded: Result<(), String> =
        append_program_call_with_mode(calls_path.as_path(), program, arguments, mode);
}

/// Create one folder and append a JSON record line to a named file inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdirSync(directory, { recursive: true }); fs.appendFileSync(join(directory, fileName), JSON.stringify(record) + '\n');
/// ```
pub fn append_json_line_in_directory<T: Serialize>(
    directory: &Path,
    file_name: &str,
    record: &T,
) {
    let _made: std::io::Result<()> = create_dir_all(directory);
    let text: String = serde_json::to_string(record)
        .unwrap_or_else(|_error| return String::from(FALLBACK_RECORD_TEXT));
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join(file_name))
    {
        let _written: std::io::Result<()> = file.write_all(format!("{text}\n").as_bytes());
    }
}

/// Write one optional stream text and flush the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text !== undefined) process.stdout.write(text);
/// ```
pub fn write_stream(
    stream: &mut impl Write,
    text: Option<&str>,
) {
    if let Some(value) = text {
        let _written: std::io::Result<()> = stream.write_all(value.as_bytes());
        let _flushed: std::io::Result<()> = stream.flush();
    }
}

/// Write one non-empty stream text with an optional newline and flush it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text !== '') process.stdout.write(newline ? text + '\n' : text);
/// ```
pub fn write_live(
    mut stream: impl Write,
    text: &str,
    newline: bool,
) {
    if !text.is_empty() {
        let _written: std::io::Result<()> = stream.write_all(text.as_bytes());
        if newline {
            let _line_end: std::io::Result<()> = stream.write_all(b"\n");
        }
        let _flushed: std::io::Result<()> = stream.flush();
    }
}

/// Sidecar tests for the shared call recorder and prepared-answer replay.
#[cfg(test)]
#[path = "stand_in_program_calls_and_answers_tests.rs"]
mod tests;

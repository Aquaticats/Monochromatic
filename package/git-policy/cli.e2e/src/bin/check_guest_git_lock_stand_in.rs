//! What:
//!  An inert native stand-in program for the managed-Git-lock guest driver's tests.
//! Why:
//!  The captured TypeScript cases used Node stand-ins for `mvm`,
//!  `tar` and `node`;
//!  a native helper records the same calls and replays the same answers without Node or shell programs,
//!  and starts no guest,
//!  VM,
//!  container or network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! process.exit(answer.status ?? 0);
//! ```

/// What:
///  The ordered map of per-program call counters.
///  `BTreeMap` serializes in sorted program order (sibling `HashMap` would write an unstable counter file).
/// Why:
///  Each call of a program takes the next scripted answer and repeats the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counters = JSON.parse(readFileSync(countersPath, 'utf8'));
/// ```
use std::collections::BTreeMap;

/// What:
///  The filesystem calls that read answers and record calls.
///  They take borrowed paths and append bytes (sibling `File` alone would need separate open and close steps).
/// Why:
///  The stand-in only touches files inside its disposable case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    Permissions,
    read_to_string,
    set_permissions,
    write,
};
/// Import the two Unix file traits that set modes from numbers.
///
/// What:
///     `OpenOptionsExt` sets a file's mode as it is opened,
///     and `PermissionsExt` sets it after the file exists;
///     their sibling the plain permissions type would take only the read-only flag.
/// Why:
///     the stand-in writes its state files owner-only the way the captures show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text, { mode: 0o600 });
/// ```
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};

/// What:
///  The byte writer for the call record and standard streams.
///  `Write` is the standard trait for writing bytes (sibling `fmt::Write`
///  writes formatted text and cannot write arbitrary bytes).
/// Why:
///  The stand-in appends one JSON call line and writes its scripted streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(answer.stdout);
/// ```
use std::io::Write;

/// What:
///  The borrowed and owned paths the stand-in reads and writes.
///  `Path` reads the program file name and `PathBuf` owns the case file
///  paths (sibling `String` would lose path handling).
/// Why:
///  The case folder comes from one environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, basename } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The process exit call and exit code type.
///  `exit` ends with the scripted status (sibling returning from `main`
///  cannot express an arbitrary nonzero code without a Result).
/// Why:
///  Each scripted answer names the status the child exits with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(Number(answer.status ?? 0));
/// ```
use std::process::exit;

/// What:
///  The JSON value type and serializer for call records and answers.
///  `Value` parses scripted answers and `Serialize` writes one call line
///  (sibling `String` concatenation would mishandle quotes in arguments).
/// Why:
///  Tests compare the stand-in's recorded calls with captured JSON records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8')); JSON.stringify({ program, args });
/// ```
use serde::Serialize;
/// Import the parsed JSON value the scripted answers are read into.
///
/// What:
///     `Value` is a parsed JSON value of any shape;
///     its sibling a typed struct would refuse an answers file with another shape.
/// Why:
///     the stand-in reads its scripted answers without one fixed schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde_json::Value;

/// What:
///  One recorded child invocation.
///  `program` borrows the invoked name and `args` borrow the argument words
///  (sibling owned `String` fields would copy during serialization).
/// Why:
///  Each call line names the program and its complete argument array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { program, args };
/// ```
#[derive(Serialize)]
struct CallRecord<'words> {
    /// The invoked program's base name.
    program: &'words str,
    /// Its complete argument array.
    args: &'words [String],
}

/// Read the case directory named by the stand-in environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dir = process.env.GUEST_LOCK_STANDIN_DIR;
/// ```
fn case_directory() -> PathBuf {
    match std::env::var("GUEST_LOCK_STANDIN_DIR") {
        Ok(text) => return PathBuf::from(text),
        Err(_missing) => {
            eprintln!("guest lock stand-in: GUEST_LOCK_STANDIN_DIR is missing");
            exit(2);
        }
    }
}

/// Read one optional string field from an answer object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof answer[key] === 'string' ? answer[key] : undefined;
/// ```
fn text_field<'answer>(
    answer: &'answer Value,
    key: &str,
) -> Option<&'answer str> {
    return answer.get(key).and_then(Value::as_str);
}

/// Read the scripted answer list for one program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let answers = []; try { answers = JSON.parse(readFileSync(join(dir, 'standins', program + '.json'), 'utf8')); } catch {}
/// ```
fn answers_of(
    case_dir: &Path,
    program: &str,
) -> Vec<Value> {
    let answers_path: PathBuf = case_dir.join("standins").join(format!("{program}.json"));
    let text: String = match read_to_string(answers_path.as_path()) {
        Ok(read) => read,
        Err(_missing) => return Vec::new(),
    };
    return serde_json::from_str::<Vec<Value>>(text.as_str()).unwrap_or_default();
}

/// Choose one call's answer and advance that program's counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[program] ?? 0; counters[program] = index + 1;
/// return answers[Math.min(index, answers.length - 1)] ?? {};
/// ```
fn next_answer(
    case_dir: &Path,
    program: &str,
    answers: &[Value],
) -> Value {
    let counters_path: PathBuf = case_dir.join("standin-counters.json");
    let mut counters: BTreeMap<String, usize> = match read_to_string(counters_path.as_path()) {
        Ok(text) => serde_json::from_str(text.as_str()).unwrap_or_default(),
        Err(_missing) => BTreeMap::new(),
    };
    let index: usize = counters.get(program).copied().unwrap_or(0);
    counters.insert(program.to_owned(), index.saturating_add(1));
    if let Ok(text) = serde_json::to_string(&counters) {
        let _written = write(counters_path.as_path(), text);
    }
    if answers.is_empty() {
        return Value::Null;
    }
    let chosen_index: usize = index.min(answers.len().saturating_sub(1));
    return answers[chosen_index].clone();
}

/// Append one JSON call record and newline to the case call file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(join(dir, 'standin-calls.jsonl'), JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    case_dir: &Path,
    program: &str,
    argument_words: &[String],
) {
    let calls_path: PathBuf = case_dir.join("standin-calls.jsonl");
    let record = CallRecord {
        program,
        args: argument_words,
    };
    let text: String = match serde_json::to_string(&record) {
        Ok(serialized) => serialized,
        Err(_malformed) => return,
    };
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_path())
    {
        let _written = file.write_all(format!("{text}\n").as_bytes());
    }
}

/// Record this invocation and replay its scripted answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCall(...); const answer = nextAnswer(...); ... process.exit(answer.status ?? 0);
/// ```
fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let program: String = argv
        .first()
        .and_then(|word| return Path::new(word).file_name())
        .and_then(|name| return name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| return String::from("stand-in"));
    let argument_words: Vec<String> = argv.into_iter().skip(1).collect();
    let case_dir: PathBuf = case_directory();
    record_call(
        case_dir.as_path(),
        program.as_str(),
        argument_words.as_slice(),
    );
    let answers: Vec<Value> = answers_of(case_dir.as_path(), program.as_str());
    let answer: Value = next_answer(case_dir.as_path(), program.as_str(), answers.as_slice());
    if let Some(stdout_text) = text_field(&answer, "stdout") {
        let mut stdout = std::io::stdout();
        let _written = stdout.write_all(stdout_text.as_bytes());
        let _flushed = stdout.flush();
    }
    if let Some(stderr_text) = text_field(&answer, "stderr") {
        let mut stderr = std::io::stderr();
        let _written = stderr.write_all(stderr_text.as_bytes());
        let _flushed = stderr.flush();
    }
    if let Some(copy_text) = text_field(&answer, "copy_to_last")
        && let Some(last_path) = argument_words.last()
        && let Ok(mut copied) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o644)
            .open(last_path)
    {
        let _written = copied.write_all(copy_text.as_bytes());
        let _permissions = set_permissions(last_path, Permissions::from_mode(0o644));
    }
    let status: i32 = answer
        .get("status")
        .and_then(Value::as_i64)
        .and_then(|code| return i32::try_from(code).ok())
        .unwrap_or(0);
    exit(status);
}

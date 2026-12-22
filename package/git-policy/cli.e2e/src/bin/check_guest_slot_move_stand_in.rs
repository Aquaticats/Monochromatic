//! What:
//!  The inert native stand-in program the slot-state guest tests put on a fixed PATH as `mvm`,
//!  `node` and `tar`.
//! Why:
//!  It records every invocation and replays one scripted answer from its disposable case directory,
//!  without Node or shell fixture programs and without any guest,
//!  VM,
//!  container or real tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync('standin-calls.jsonl', JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, answers.length - 1)] ?? {};
//! if (answer.stdout) process.stdout.write(answer.stdout);
//! process.exit(answer.status ?? 0);
//! ```

use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{
    OpenOptions,
    read_to_string,
    write,
};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// One recorded program invocation,
/// shaped as the captured fixture records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallRecord = { program: string; args: string[] };
/// ```
#[derive(Serialize)]
struct CallRecord<'args> {
    /// The program name the stand-in was linked as.
    program: &'args str,
    /// Its complete argument array.
    args: &'args [String],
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

/// The disposable case directory this stand-in reads and records under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CHECK_GUEST_SLOT_MOVE_STANDIN_DIR
/// ```
fn case_directory() -> PathBuf {
    return match std::env::var("CHECK_GUEST_SLOT_MOVE_STANDIN_DIR") {
        Ok(text) => PathBuf::from(text),
        Err(_missing) => {
            eprintln!("check_guest_slot_move_stand_in: CHECK_GUEST_SLOT_MOVE_STANDIN_DIR is missing");
            std::process::exit(2);
        }
    };
}

/// Record one invocation as a single JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    case_dir: &Path,
    program: &str,
    args: &[String],
) {
    let record = CallRecord {
        program,
        args,
    };
    let text: String = match serde_json::to_string(&record) {
        Ok(serialized) => serialized,
        Err(_error) => return,
    };
    let calls_path: PathBuf = case_dir.join("standin-calls.jsonl");
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_path())
    {
        let _written = file.write_all(format!("{text}\n").as_bytes());
    }
}

/// Take the next answer for one program and advance its call counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[program] ?? 0; counters[program] = index + 1;
/// return answers[Math.min(index, answers.length - 1)] ?? {};
/// ```
fn next_answer(
    case_dir: &Path,
    program: &str,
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
    let answers_path: PathBuf = case_dir
        .join("standins")
        .join(format!("{program}.json"));
    let answers: Vec<Value> = match read_to_string(answers_path.as_path()) {
        Ok(text) => serde_json::from_str(text.as_str()).unwrap_or_default(),
        Err(_missing) => Vec::new(),
    };
    if answers.is_empty() {
        return Value::Object(serde_json::Map::new());
    }
    let chosen: usize = index.min(answers.len().saturating_sub(1));
    return answers[chosen].clone();
}

/// Replay one scripted answer and exit with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (answer.stdout) process.stdout.write(answer.stdout);
/// if (answer.copy_to_last) writeFileSync(last, answer.copy_to_last, { mode: 0o600 });
/// process.exit(answer.status ?? 0);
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
    record_call(case_dir.as_path(), program.as_str(), argument_words.as_slice());
    let answer: Value = next_answer(case_dir.as_path(), program.as_str());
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
        && let Ok(mut file) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(last_path.as_str())
    {
        let _written = file.write_all(copy_text.as_bytes());
    }
    let status: i32 = answer
        .get("status")
        .and_then(Value::as_i64)
        .and_then(|code| return i32::try_from(code).ok())
        .unwrap_or(0);
    std::process::exit(status);
}

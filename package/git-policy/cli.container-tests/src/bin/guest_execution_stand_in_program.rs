//! What:
//!  A native stand-in program for the guest execution fixture cases.
//!  It records each invocation and replays one scripted answer from its case directory:
//!  status,
//!  both streams,
//!  a copied file,
//!  a sleep,
//!  a self-signal and a written process number.
//! Why:
//!  The captured TypeScript fixtures used inert Node stand-ins;
//!  native stand-ins keep the same recorded answers without Node or shell programs in Rust tests.
//!  The program starts no guest,
//!  service manager or network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, answers.length - 1)] ?? { status: 0 };
//! ```

/// What:
///  `BTreeMap` is a map kept sorted by its key;
///  its sibling `HashMap` makes no order promise.
/// Why:
///  `next_answer` keeps one call counter per stand-in program name in a `BTreeMap`,
///  so the written `standin-counters.json` keeps a fixed key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counters: Record<string, number> = {};
/// ```
use std::collections::BTreeMap;
/// What:
///  `OpenOptions` builds how a file is opened for appending,
///  `read_to_string` reads one whole text file,
///  and `write` replaces a file's contents in one call;
///  their sibling `File::open` only opens an existing file for reading.
/// Why:
///  the stand-in reads its answers and counters,
///  writes the counters and the recorded process numbers,
///  and appends one line per call to `standin-calls.jsonl`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, appendFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    write,
};
/// What:
///  `Write` is the trait whose `write_all` puts bytes on a stream;
///  its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///  the stand-in writes the answer's prepared stdout and stderr bytes verbatim,
///  and appends the call record line to its log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(answer.stdout);
/// ```
use std::io::Write;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` is an owned growable one;
///  their sibling `String` cannot join or split path components.
/// Why:
///  the case folder is joined with `answers.json`,
///  `standin-counters.json` and `standin-calls.jsonl`,
///  and `case_directory` answers a `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `exit` ends the process at once with the given status and runs no destructors;
///  its sibling `ExitCode` returned from `main` lets the streams flush first.
/// Why:
///  `case_directory` leaves with status 2 when `GUEST_EXECUTION_STANDIN_DIR` is missing,
///  before any fixture is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(2);
/// ```
use std::process::exit;
/// What:
///  `Duration` is a length of time in seconds and nanoseconds,
///  not a moment on the clock;
///  its sibling `Instant` marks a moment.
/// Why:
///  the stand-in sleeps for the answer's `sleep_ms`,
///  and its descendant case sleeps ten seconds so the test can read the process number first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, sleepMs));
/// ```
use std::time::Duration;

/// What:
///  `Serialize` is serde's trait that turns a value into JSON;
///  its sibling `Deserialize` rebuilds a value from JSON text.
/// Why:
///  `CallRecord` derives it so each logged call becomes one JSON line in `standin-calls.jsonl`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(call);
/// ```
use serde::Serialize;
/// What:
///  `Value` is one JSON value of any shape;
///  its sibling typed structs would need one layout per scripted answer text.
/// Why:
///  the stand-in reads each answer as an arbitrary object and reads its optional fields by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  `Signal` names one Unix signal,
///  `getpid` answers this process's number,
///  and `kill_process` sends one signal to one process;
///  their sibling `rustix::process::kill_current_process_group` would signal a whole group.
/// Why:
///  a recorded SIGTERM,
///  SIGINT or SIGHUP answer makes the stand-in end by that signal,
///  and other answers write down its own process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGTERM');
/// ```
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};

// The C `signal` call, used only to ignore SIGTERM for one timeout control.
// Why: The dependency list has no `libc` crate and the symbol is linked anyway.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', () => {});
// ```
unsafe extern "C" {
    /// Set one signal action and answer the previous action.
    #[link_name = "signal"]
    fn c_signal(
        signum: i32,
        handler: usize,
    ) -> usize;
}

/// One recorded program call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallRecord = { program: string; args: string[] };
/// ```
#[derive(Serialize)]
struct CallRecord<'args> {
    /// The program name the case asked for.
    program: &'args str,
    /// Its complete argument array.
    args: &'args [String],
}

/// Read one fixture directory from the stand-in environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = process.env.GUEST_EXECUTION_STANDIN_DIR;
/// ```
fn case_directory() -> PathBuf {
    // Require the variable and fail loudly when it is absent.
    // Why: A stand-in with no case directory has no scripted answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.GUEST_EXECUTION_STANDIN_DIR;
    // if (directory === undefined) throw new Error('GUEST_EXECUTION_STANDIN_DIR is missing');
    // ```
    match std::env::var("GUEST_EXECUTION_STANDIN_DIR") {
        Ok(text) => return PathBuf::from(text),
        Err(_missing) => {
            eprintln!("guest execution stand-in: GUEST_EXECUTION_STANDIN_DIR is missing");
            exit(2);
        }
    }
}

/// Read one optional text field from an answer object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof answer.stdout === 'string' ? answer.stdout : undefined;
/// ```
fn text_field<'answer>(
    answer: &'answer Value,
    key: &str,
) -> Option<&'answer str> {
    // Read a string member of the answer object.
    // Why: Each optional behavior is present only when its field is a string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return typeof answer[key] === 'string' ? answer[key] : undefined;
    // ```
    return answer.get(key).and_then(Value::as_str);
}

/// Read the answer list for this program from its case file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(directory, 'standins', `${program}.json`), 'utf8'));
/// ```
fn answers_of(
    case_dir: &Path,
    program: &str,
) -> Vec<Value> {
    // Read and parse the answer file, or use one zero-status answer.
    // Why: A program with no scripted answers still runs and exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answers = []; try { answers = JSON.parse(readFileSync(path, 'utf8')); } catch {}
    // ```
    let answers_path: PathBuf = case_dir.join("standins").join(format!("{program}.json"));
    let text: String = match read_to_string(answers_path.as_path()) {
        Ok(read) => read,
        Err(_missing) => return vec![Value::Null],
    };
    return match serde_json::from_str::<Vec<Value>>(text.as_str()) {
        Ok(parsed) => parsed,
        Err(_malformed) => vec![Value::Null],
    };
}

/// Choose the answer for one call and advance that program's counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[program] ?? 0; counters[program] = index + 1;
/// return answers[Math.min(index, answers.length - 1)] ?? { status: 0 };
/// ```
fn next_answer(
    case_dir: &Path,
    program: &str,
    answers: &[Value],
) -> Value {
    // Read the counters file, take this call's index, write the next counter.
    // Why: A sequence of answers is consumed in call order and its last repeats.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let counters = {}; try { counters = JSON.parse(readFileSync(countersPath, 'utf8')); } catch {}
    // const index = counters[program] ?? 0; counters[program] = index + 1; writeFileSync(countersPath, JSON.stringify(counters));
    // ```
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

/// Record this invocation's call object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    case_dir: &Path,
    program: &str,
    argument_words: &[String],
) {
    // Append one JSON call record and one newline.
    // Why: Tests read the exact program and arguments in call order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
    // ```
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

/// End this process by one named signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, signal);
/// ```
fn end_by_named_signal(name: &str) {
    // Map the captured signal name to rustix's signal and send it to this process.
    // Why: The signal-ended case observes a child that ended by SIGTERM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(process.pid, name);
    // ```
    let signal: Signal = match name {
        "SIGTERM" => Signal::TERM,
        "SIGINT" => Signal::INT,
        "SIGHUP" => Signal::HUP,
        _ => return,
    };
    let _sent = kill_process(getpid(), signal);
    exit(128 + signal.as_raw());
}

/// Replay one scripted answer and exit with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (answer.stdout) process.stdout.write(answer.stdout);
/// process.exit(answer.status ?? 0);
/// ```
fn main() {
    // A descendant started by another stand-in only writes its number and sleeps.
    // Why: The timeout control proves the whole group, descendants included, is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.DESCENDANT_PID) { writeFileSync(pidFile, String(process.pid)); setTimeout(...); return; }
    // ```
    if let Ok(descendant_pid_path) = std::env::var("GUEST_EXECUTION_STANDIN_DESCENDANT_PID") {
        let _written = write(
            descendant_pid_path.as_str(),
            getpid().as_raw_nonzero().to_string(),
        );
        std::thread::sleep(Duration::from_secs(10));
        exit(0);
    }
    // Read the invocation context, record the call and replay its answer.
    // Why: That is the whole stand-in: record, act, exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2); recordCall(...); const answer = nextAnswer(...); ...
    // ```
    let argv: Vec<String> = std::env::args().collect();
    let program_name: String = argv
        .first()
        .and_then(|word| return Path::new(word).file_name())
        .and_then(|name| return name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| return String::from("stand-in"));
    let argument_words: Vec<String> = argv.into_iter().skip(1).collect();
    let case_dir: PathBuf = case_directory();
    record_call(
        case_dir.as_path(),
        program_name.as_str(),
        argument_words.as_slice(),
    );
    let answers: Vec<Value> = answers_of(case_dir.as_path(), program_name.as_str());
    let answer: Value = next_answer(
        case_dir.as_path(),
        program_name.as_str(),
        answers.as_slice(),
    );
    // What: Holds the handle of a descendant whose standard streams are pipes,
    // so both pipe ends stay open while this stand-in sleeps.
    // Why: A step timeout must stop a descendant that holds an output pipe
    // instead of waiting on that pipe or leaving the descendant behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let heldDescendant = spawn(descendant, [], { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let mut _held_descendant: Option<std::process::Child> = None;
    if let Some(pid_path) = text_field(&answer, "write_pid_to") {
        let _written = write(pid_path, getpid().as_raw_nonzero().to_string());
    }
    if let Some(stdout_text) = text_field(&answer, "stdout") {
        let mut stdout = std::io::stdout();
        let _written = stdout.write_all(stdout_text.as_bytes());
        let _flushed = stdout.flush();
    }
    if let Some(byte_text) = text_field(&answer, "stdout_byte")
        && let Some(count) = answer.get("stdout_count").and_then(Value::as_u64)
    {
        let byte: u8 = byte_text.as_bytes().first().copied().unwrap_or(0);
        let mut stdout = std::io::stdout();
        let mut remaining: u64 = count;
        while remaining > 0 {
            let chunk: usize = usize::try_from(remaining.min(65_536)).unwrap_or(1);
            let block: Vec<u8> = vec![byte; chunk];
            let _written = stdout.write_all(block.as_slice());
            remaining = remaining.saturating_sub(chunk as u64);
        }
        let _flushed = stdout.flush();
    }
    if let Some(stderr_text) = text_field(&answer, "stderr") {
        let mut stderr = std::io::stderr();
        let _written = stderr.write_all(stderr_text.as_bytes());
        let _flushed = stderr.flush();
    }
    if let Some(copy_text) = text_field(&answer, "copy_to_last")
        && let Some(last_path) = argument_words.last()
    {
        let _written = write(last_path, copy_text);
    }
    if answer.get("ignore_sigterm").and_then(Value::as_bool) == Some(true) {
        // SAFETY: `c_signal` takes one signal number and one action value; 1 is SIG_IGN.
        let _previous: usize = unsafe { c_signal(Signal::TERM.as_raw(), 1) };
    }
    if let Some(descendant_pid_path) = text_field(&answer, "spawn_descendant_pid_to") {
        let _spawned = std::process::Command::new(
            std::env::current_exe().expect("the stand-in has a program path"),
        )
        .env_clear()
        .env(
            "GUEST_EXECUTION_STANDIN_DESCENDANT_PID",
            descendant_pid_path,
        )
        .stdin(std::process::Stdio::null())
        .spawn();
    }
    if let Some(descendant_pid_path) = text_field(&answer, "spawn_descendant_holding_pipe_pid_to") {
        // What: Starts the same native stand-in as a descendant with piped standard output and error,
        // keeping its child handle in `_held_descendant`.
        // Why: Its inherited pipes remain open while the descendant lives,
        // which is the output-pipe holder the cleanup controls exercise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // heldDescendant = spawn(process.execPath, [...], { stdio: ['ignore', 'pipe', 'pipe'] });
        // ```
        let spawned = std::process::Command::new(
            std::env::current_exe().expect("the stand-in has a program path"),
        )
        .env_clear()
        .env(
            "GUEST_EXECUTION_STANDIN_DESCENDANT_PID",
            descendant_pid_path,
        )
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
        if let Ok(child) = spawned {
            _held_descendant = Some(child);
        }
    }
    if let Some(sleep_milliseconds) = answer.get("sleep_ms").and_then(Value::as_u64) {
        std::thread::sleep(Duration::from_millis(sleep_milliseconds));
    }
    if let Some(signal_name) = text_field(&answer, "signal") {
        end_by_named_signal(signal_name);
    }
    let status: i32 = answer
        .get("status")
        .and_then(Value::as_i64)
        .and_then(|code| return i32::try_from(code).ok())
        .unwrap_or(0);
    exit(status);
}

//! What:
//!  An inert native stand-in program for the deferred-origin guest driver's command-line tests.
//! Why:
//!  The TypeScript capture used Node stand-in programs named `node`,
//!  `mvm` and `tar`.
//!  Native stand-ins in one fixed PATH replay the same scripted answers
//!  and record the same calls,
//!  so the Rust tests need no Node or shell fixture program.
//!  The stand-in starts no guest,
//!  service or network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, queue.length - 1)] ?? { status: 0 };
//! ```

/// Import the JSON derive and value types for its config,
/// calls and counters.
/// What:
///     `Deserialize` reads the case config,
/// `Serialize` writes one recorded call,
/// and `BTreeMap` orders the per-program queues and counters (sibling
///     `HashMap` is unordered and `Vec` would need linear search).
/// Why:
///     The stand-in's file shapes are fixed test data and recorded call lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, appendFileSync } from 'node:fs';
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the sorted map that keeps the stand-in's state in a fixed order.
///
/// What:
///     `BTreeMap` is a sorted map of owned keys to values;
///     its sibling `HashMap` keeps no order and would make a written JSON file unstable.
/// Why:
///     the stand-in reads and writes its state map in a fixed key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the filesystem and write calls the stand-in uses.
/// What:
///     `OpenOptions` appends calls and writes a pulled file with stated mode,
///     `read_to_string` reads config and counters,
/// and `write` stores counters
///     (sibling `File::create` uses default mode).
/// Why:
///     Calls must accumulate in order and the pulled log's mode must not depend on the test process's umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    write,
};
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with the writing methods of a byte sink;
///     its sibling `BufWriter` would buffer the lines instead of writing each at once.
/// Why:
///     each recorded call is written to the call log as one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, `${line}\n`);
/// ```
use std::io::Write;
/// Import the trait that sets a file's mode when opening it.
///
/// What:
///     `OpenOptionsExt` adds `mode` to the open options on Unix;
///     its sibling `set_permissions` would set the mode only after the file exists.
/// Why:
///     a pulled file the stand-in writes gets its stated mode at creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(file, text, { mode: 0o644 });
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     its sibling a `&str` would keep the platform separator in the path text.
/// Why:
///     the stand-in reads its state and log paths as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths
/// ```
use std::path::Path;

/// Import `ExitCode` for the scripted status the stand-in answers with.
/// What:
///     `ExitCode` returns the status after output flushes (sibling `process::exit` skips destructors).
/// Why:
///     The driver reads the command's exit status from the child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = answer.status ?? 0;
/// ```
use std::process::ExitCode;

/// The environment variable naming the JSON config file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const configPath = process.env.CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CONFIG;
/// ```
const CONFIG_VARIABLE: &str = "CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CONFIG";

/// The environment variable naming the JSON-lines call record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callsPath = process.env.CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CALLS;
/// ```
const CALLS_VARIABLE: &str = "CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CALLS";

/// The environment variable naming the per-program call counters file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countersPath = process.env.CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_COUNTERS;
/// ```
const COUNTERS_VARIABLE: &str = "CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_COUNTERS";

/// One program's scripted answer list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInConfig = { answers: Record<string, StandInAnswer[]> };
/// ```
#[derive(Debug, Default, Deserialize)]
struct StandInConfig {
    /// The answer queues keyed by the program name.
    #[serde(default)]
    answers: BTreeMap<String, Vec<StandInAnswer>>,
}

/// One scripted answer for a program call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInAnswer = { status?: number; stdout?: string; stderr?: string; writeLastArgument?: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct StandInAnswer {
    /// The exit status,
    /// or zero when absent.
    status: Option<i32>,
    /// Text written to standard output.
    stdout: Option<String>,
    /// Text written to standard error.
    stderr: Option<String>,
    /// Text that a pull writes to the last argument path.
    write_last_argument: Option<String>,
}

/// One recorded program call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallRecord = { program: string; args: string[] };
/// ```
#[derive(Debug, Serialize)]
struct CallRecord {
    /// The program name the call reached through its symlink.
    program: String,
    /// Its complete argument array in order.
    args: Vec<String>,
}

/// Read one required environment variable or stop with a diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env.NAME) throw new Error('...');
/// ```
fn required_variable(name: &str) -> String {
    // What: Read the variable's text and answer it or refuse.
    // Why:  A stand-in without its test paths cannot record or answer a call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = process.env[name]; if (value === undefined) throw new Error(`${name} is missing`);
    // ```
    return match std::env::var(name) {
        Ok(value) => value,
        Err(_missing) => {
            eprintln!("deferred-origin stand-in: {name} is missing");
            std::process::exit(2);
        }
    };
}

/// The program name this executable was reached under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.posix.basename(process.argv[1]);
/// ```
fn program_name() -> String {
    // What: Take the first argument's final path component.
    // Why:  The same stand-in binary is linked as `node`, `mvm` and `tar`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = process.argv[1].split('/').pop() ?? '';
    // ```
    let first: Option<String> = std::env::args().next();
    let Some(executable) = first else {
        return String::new();
    };
    // What: Ask `Path` for its final component as text.
    // Why:  Both a bare name and an absolute symlink path yield the link name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.basename(executable);
    // ```
    return match Path::new(executable.as_str()).file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
}

/// Append one call record line and advance the program's call counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(calls, JSON.stringify({ program, args }) + '\n');
/// const index = counters[program] ?? 0; counters[program] = index + 1;
/// ```
fn record_call(
    program: &str,
    args: &[String],
) -> usize {
    // What: Read the calls path and build the record for this invocation.
    // Why:  The test reads the recorded call order and arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callsPath = requiredVariable(CALLS_VARIABLE);
    // ```
    let calls_path: String = required_variable(CALLS_VARIABLE);
    let record: CallRecord = CallRecord {
        program: program.to_owned(),
        args: args.to_vec(),
    };
    // What: Serialize the record into one JSON line.
    // Why:  One line per call is the fixture reader's JSON-lines shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify(record) + '\n';
    // ```
    let line: String = match serde_json::to_string(&record) {
        Ok(text) => format!("{text}\n"),
        Err(error) => {
            eprintln!("deferred-origin stand-in: call record failed: {error}");
            std::process::exit(2);
        }
    };
    // What: Open the calls file for appending and write the line.
    // Why:  Every call stays in invocation order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(callsPath, line);
    // ```
    let opened = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_str());
    let mut file = match opened {
        Ok(file) => file,
        Err(error) => {
            eprintln!("deferred-origin stand-in: calls file failed: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = file.write_all(line.as_bytes()) {
        eprintln!("deferred-origin stand-in: call append failed: {error}");
        std::process::exit(2);
    }
    // What: Read the per-program call counters or start an empty map.
    // Why:  Each program consumes its answer queue in call order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const countersPath = requiredVariable(COUNTERS_VARIABLE);
    // const counters = existsSync(countersPath) ? JSON.parse(readFileSync(countersPath)) : {};
    // ```
    let counters_path: String = required_variable(COUNTERS_VARIABLE);
    let mut counters: BTreeMap<String, usize> = match read_to_string(counters_path.as_str()) {
        Ok(text) => {
            serde_json::from_str::<BTreeMap<String, usize>>(text.as_str()).unwrap_or_default()
        }
        Err(_missing) => BTreeMap::new(),
    };
    // What: Read this program's call index and store the next index.
    // Why:  The next call of the same program takes the next answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = counters[program] ?? 0; counters[program] = index + 1;
    // ```
    let index: usize = counters.get(program).copied().unwrap_or(0);
    counters.insert(program.to_owned(), index.saturating_add(1));
    // What: Write the counters map back as JSON text.
    // Why:  The next stand-in process reads the advanced index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(countersPath, JSON.stringify(counters));
    // ```
    let counters_text: String = match serde_json::to_string(&counters) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("deferred-origin stand-in: counters failed: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = write(counters_path.as_str(), counters_text.as_bytes()) {
        eprintln!("deferred-origin stand-in: counters write failed: {error}");
        std::process::exit(2);
    }
    return index;
}

/// Read the config and pick this call's answer from its program's queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queue = answers[program] ?? [];
/// const answer = queue[Math.min(index, queue.length - 1)] ?? { status: 0 };
/// ```
fn answer_of(
    program: &str,
    index: usize,
) -> StandInAnswer {
    // What: Read the config path and its JSON text.
    // Why:  Every case writes one config holding the scripted queues.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configPath = requiredVariable(CONFIG_VARIABLE);
    // const config = JSON.parse(readFileSync(configPath, 'utf8'));
    // ```
    let config_path: String = required_variable(CONFIG_VARIABLE);
    let text: String = match read_to_string(config_path.as_str()) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("deferred-origin stand-in: config read failed: {error}");
            std::process::exit(2);
        }
    };
    // What: Parse the config into its typed answer queues.
    // Why:  Typed fields keep missing optional answers clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = JSON.parse(text);
    // ```
    let config: StandInConfig = match serde_json::from_str(text.as_str()) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("deferred-origin stand-in: config parse failed: {error}");
            std::process::exit(2);
        }
    };
    // What: Look up this program's queue and pick its answer.
    // Why:  The last answer repeats once its queue is spent; an absent queue
    //       answers status zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queue = config.answers[program] ?? [];
    // const answer = queue[Math.min(index, queue.length - 1)] ?? { status: 0 };
    // ```
    let Some(queue) = config.answers.get(program) else {
        return StandInAnswer::default();
    };
    if queue.is_empty() {
        return StandInAnswer::default();
    }
    let last_index: usize = queue.len().saturating_sub(1);
    let at: usize = std::cmp::min(index, last_index);
    return queue[at].clone();
}

/// Run one stand-in call and answer its scripted status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // record, pick answer, write pulled file, print streams, exit status
/// ```
fn main() -> ExitCode {
    // What: Find the program name this symlink was called as.
    // Why:  The config and call record key answers by `node`, `mvm` or `tar`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = path.basename(process.argv[1]);
    // ```
    let program: String = program_name();
    // What: Copy the complete argument array after the program name.
    // Why:  The stand-in records and answers every word the driver passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<String> = std::env::args().skip(1).collect();
    // What: Record this call and learn its queue index.
    // Why:  The test checks call order and arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = recordCall(program, args);
    // ```
    let index: usize = record_call(program.as_str(), args.as_slice());
    // What: Pick this call's scripted answer.
    // Why:  Status, streams and a pulled file are all the case defines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = answerOf(program, index);
    // ```
    let answer: StandInAnswer = answer_of(program.as_str(), index);
    // What: Write the pulled file when the answer asks for one.
    // Why:  `mvm pull` lands the arm log at its last argument path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.writeLastArgument !== undefined) writeFileSync(args[args.length - 1], answer.writeLastArgument, { mode: 0o600 });
    // ```
    if let Some(content) = answer.write_last_argument.as_ref()
        && let Some(destination) = args.last()
    {
        // What: Open the pulled file with owner-only creation mode.
        // Why:  The captured log modes stay independent of the process
        //       umask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const options = { mode: 0o600 };
        // ```
        let opened = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(destination.as_str());
        match opened {
            Ok(mut file) => {
                if let Err(error) = file.write_all(content.as_bytes()) {
                    eprintln!("deferred-origin stand-in: pulled file write failed: {error}");
                    return ExitCode::from(2);
                }
            }
            Err(error) => {
                eprintln!("deferred-origin stand-in: pulled file open failed: {error}");
                return ExitCode::from(2);
            }
        }
    }
    // What: Write the scripted streams without adding newlines.
    // Why:  The stand-in reproduces exactly the bytes of one answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof answer.stdout === 'string') process.stdout.write(answer.stdout);
    // if (typeof answer.stderr === 'string') process.stderr.write(answer.stderr);
    // ```
    if let Some(stdout) = answer.stdout.as_ref() {
        print!("{stdout}");
    }
    if let Some(stderr) = answer.stderr.as_ref() {
        eprint!("{stderr}");
    }
    // What: Return the scripted status or zero.
    // Why:  The driver treats zero as success and any other status as refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = answer.status ?? 0;
    // ```
    // What: `.unwrap_or_default()` substitutes zero when no status was
    // scripted.
    // Why:  An answer with no status asks for a successful exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = answer.status ?? 0;
    // ```
    let status: i32 = answer.status.unwrap_or_default();
    return ExitCode::from(match u8::try_from(status) {
        Ok(code) => code,
        Err(_out_of_range) => 1,
    });
}

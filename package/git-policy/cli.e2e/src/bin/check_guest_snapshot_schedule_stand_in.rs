//! What:
//!  An inert native stand-in program for the guest snapshot schedule fixture
//!  cases.
//! Why:
//!  The captured TypeScript cases used inert local Node stand-ins named `mvm`,
//!  `node` and `tar`.
//!  This native helper records each invocation and replays one scripted answer
//!  from its case folder without Node,
//!  a shell,
//!  a guest,
//!  a cloud provider,
//!  a container engine or any real command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = answers[program][index] ?? { status: 0 };
//! process.stdout.write(answer.stdout ?? '');
//! process.stderr.write(answer.stderr ?? '');
//! process.exit(answer.status ?? 0);
//! ```

/// Import serde's derive traits for the answer config and call record.
/// What:
///     `Deserialize` reads the fixture answer tree and `Serialize` writes the
///     call line;
///     the sibling untyped JSON value would look up every field by hand.
/// Why:
///     Both shapes are small and fixed by the captured stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(configPath, 'utf8'));
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the field lookup type for the answer map.
/// What:
///     `BTreeMap` keys each program name to its answer list;
///     the sibling `HashMap` has no stable iteration order.
/// Why:
///     The stand-in looks up one program's answers by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answers[program];
/// ```
use std::collections::BTreeMap;
/// Import filesystem reading and appending for config and call records.
/// What:
///     `read_to_string` reads the config and prior calls,
///     and `OpenOptions` appends each call line;
///     the sibling `File::open` cannot create the calls file.
/// Why:
///     Every case owns fresh files under its disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
};
/// Import standard I/O writers for the scripted streams.
/// What:
///     `Write::write_all` writes each scripted stream;
///     the sibling `print!` cannot write raw stderr or report errors.
/// Why:
///     The parent captures both streams as the command's log and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text); process.stderr.write(text);
/// ```
use std::io::{
    self,
    Write,
};
/// Import path types for the case folder files.
/// What:
///     `PathBuf` owns the joined config and calls file paths;
///     the sibling `&str` would borrow temporary joined strings.
/// Why:
///     The stand-in folder is read from one environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(directory, 'standin-config.json');
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process exit code type.
/// What:
///     `ExitCode` returns the scripted status while streams flush;
///     the sibling `process::exit` skips destructors and flushing.
/// Why:
///     The parent observes the scripted exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(answer.status ?? 0);
/// ```
use std::process::ExitCode;

/// What:
///  The environment variable naming this case's stand-in folder.
///  `&'static str` is the fixed variable spelling.
/// Why:
///  The stand-in reads its config and writes its call log under that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CHECK_GUEST_SNAPSHOT_SCHEDULE_STAND_IN_DIR;
/// ```
const STAND_IN_DIRECTORY_VARIABLE: &str = "CHECK_GUEST_SNAPSHOT_SCHEDULE_STAND_IN_DIR";

/// What:
///  One scripted answer for a stand-in program call.
///  `Option` fields keep absent fields distinct from empty strings;
///  the sibling defaulted fields would lose whether stderr was given.
/// Why:
///  A case may set only status,
///  only standard output or both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { status?: number; stdout?: string; stderr?: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
struct StandInAnswer {
    /// The exit status,
    /// zero when absent.
    status: Option<i32>,
    /// Standard output text,
    /// absent when the answer writes none.
    stdout: Option<String>,
    /// Standard error text,
    /// absent when the answer writes none.
    stderr: Option<String>,
}

/// What:
///  The per-case answer configuration keyed by program name.
///  `BTreeMap` owns each program's answer list in name order;
///  the sibling `Vec` would need a program word per entry.
/// Why:
///  The parent writes one JSON file and each program reads its own list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Config = { answers: Record<string, Answer[]> };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
struct StandInConfig {
    /// The answers of each program name.
    #[serde(default)]
    answers: BTreeMap<String, Vec<StandInAnswer>>,
}

/// What:
///  One recorded call line.
///  `program` and `args` borrow for the single serialization;
///  the sibling owned strings would copy every argument twice.
/// Why:
///  The fixture compares the program and argument array of each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { program, args };
/// ```
#[derive(Serialize)]
struct RecordedCall<'call> {
    /// The invoked program name.
    program: &'call str,
    /// The complete argument array.
    args: &'call [String],
}

/// What:
///  Read and parse this case's stand-in config.
///  `case_directory` is borrowed and the result owns the parsed answer tree.
/// Why:
///  Each program runs with its case's config file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(directory, 'standin-config.json'), 'utf8'));
/// ```
fn read_config(case_directory: &Path) -> Result<StandInConfig, String> {
    // What: `path` is the case's stand-in config file.
    // Why: The config file holds every program's scripted answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(directory, 'standin-config.json');
    // ```
    let path: PathBuf = case_directory.join("standin-config.json");
    // What: Read the config text, mapping an I/O error to a sentence.
    // Why: A missing config is a fixture error and fails loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readFileSync(path, 'utf8');
    // ```
    let text: String = match read_to_string(path.as_path()) {
        Ok(read) => read,
        Err(error) => return Err(format!("config cannot be read: {error}")),
    };
    // What: Parse the JSON config text.
    // Why: The answer map and lists come from the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.parse(text);
    // ```
    return match serde_json::from_str::<StandInConfig>(text.as_str()) {
        Ok(config) => Ok(config),
        Err(error) => Err(format!("config is not valid JSON: {error}")),
    };
}

/// What:
///  Count how many earlier calls this program had in the calls file.
///  `calls_path` is borrowed and the count is a plain number.
/// Why:
///  Each program consumes its answer list in call order and repeats its last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// calls.filter((call) => call.program === program).length;
/// ```
fn earlier_call_count(
    calls_path: &Path,
    program: &str,
) -> Result<usize, String> {
    // What: Read the prior calls file when it exists, or use empty text.
    // Why: The first call of a program has no calls file yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = existsSync(callsPath) ? readFileSync(callsPath, 'utf8') : '';
    // ```
    let text: String = match read_to_string(calls_path) {
        Ok(read) => read,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("calls file cannot be read: {error}")),
    };
    // What: `count` accumulates matching earlier calls.
    // Why: The answer list index is this program's earlier call count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let count = 0;
    // ```
    let mut count: usize = 0;
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: serde_json::Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => return Err(format!("calls line is not valid JSON: {error}")),
        };
        if parsed["program"].as_str() == Some(program) {
            count = count.saturating_add(1);
        }
    }
    return Ok(count);
}

/// What:
///  Append this invocation's call record to the case's calls file.
///  `calls_path` and the program/arguments are borrowed.
/// Why:
///  The reference fixture records every stand-in call in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    calls_path: &Path,
    program: &str,
    arguments: &[String],
) -> Result<(), String> {
    // What: `record` borrows the program and argument array for serialization.
    // Why: The calls file line holds `{program, args}`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { program, args: arguments };
    // ```
    let record = RecordedCall {
        program,
        args: arguments,
    };
    // What: Serialize the record to one JSON line.
    // Why: Existing fixture readers parse one JSON object per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.stringify(record);
    // ```
    let serialized: String =
        serde_json::to_string(&record).map_err(|error| return error.to_string())?;
    // What: Open the calls file in append mode, creating it if absent.
    // Why: Multiple calls of one case accumulate one line each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // open(callsPath, 'a');
    // ```
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path)
        .map_err(|error| return format!("calls file cannot be opened: {error}"))?;
    // What: Write the line and its newline.
    // Why: The next call separates records at the newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.write(line + '\n');
    // ```
    return file
        .write_all(format!("{serialized}\n").as_bytes())
        .map_err(|error| return format!("calls file cannot be written: {error}"));
}

/// What:
///  Write the scripted streams and return the scripted exit status.
///  `answer` is borrowed for the stream texts and its status is copied.
/// Why:
///  The parent reads both streams and the status as the command's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (answer.stdout) process.stdout.write(answer.stdout);
/// if (answer.stderr) process.stderr.write(answer.stderr);
/// process.exit(answer.status ?? 0);
/// ```
fn give_answer(answer: &StandInAnswer) -> Result<ExitCode, String> {
    // What: Write standard output text when the answer supplies it.
    // Why: A logged step redirects this stream into its log file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof answer.stdout === 'string') process.stdout.write(answer.stdout);
    // ```
    if let Some(text) = answer.stdout.as_deref() {
        let mut output = io::stdout();
        output
            .write_all(text.as_bytes())
            .map_err(|error| return format!("stdout cannot be written: {error}"))?;
        let _flushed = output.flush();
    }
    // What: Write standard error text when the answer supplies it.
    // Why: Visible steps and concatenated log streams show stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof answer.stderr === 'string') process.stderr.write(answer.stderr);
    // ```
    if let Some(text) = answer.stderr.as_deref() {
        let mut errors = io::stderr();
        errors
            .write_all(text.as_bytes())
            .map_err(|error| return format!("stderr cannot be written: {error}"))?;
        let _flushed = errors.flush();
    }
    // What: `status` is the scripted status or zero.
    // Why: The parent compares this command's exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = answer.status ?? 0;
    // ```
    let status: i32 = answer.status.unwrap_or(0);
    // What: Convert the status to the exit-code byte range.
    // Why: The process exit status is an eight-bit value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = status & 0xff;
    // ```
    let code: u8 = match u8::try_from(status) {
        Ok(value) => value,
        Err(_out_of_range) => 1,
    };
    return Ok(ExitCode::from(code));
}

/// What:
///  Read this process's invoked program name and argument words.
///  `arguments` owns lossy text copies of the process words.
/// Why:
///  The stand-in is installed under the names `mvm`,
///  `node` and `tar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [program, ...args] = process.argv;
/// ```
fn invoked_program_and_arguments() -> (String, Vec<String>) {
    // What: `words` collects argv zero and every following word.
    // Why: The first word names the invoked stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv;
    // ```
    let words: Vec<String> = std::env::args_os()
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    // What: `program` is the base file name of argv zero, or empty text.
    // Why: PATH lookup may pass a full symlink path as argv zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // basename(process.argv[1]);
    // ```
    let program: String = match words.first() {
        Some(first) => match PathBuf::from(first).file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => first.clone(),
        },
        None => String::new(),
    };
    // What: `arguments` copies every word after argv zero.
    // Why: Those are the argument array the stand-in records and answers for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.argv.slice(2);
    // ```
    let arguments: Vec<String> = if words.len() > 1 {
        words[1..].to_vec()
    } else {
        Vec::new()
    };
    return (program, arguments);
}

/// What:
///  Run the stand-in and return its answer.
///  The result carries a fixture error sentence when the folder or config is
///  missing.
/// Why:
///  The parent reads the recorded call and the scripted exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in body
/// ```
fn run_stand_in() -> Result<ExitCode, String> {
    // What: `case_directory` is the stand-in folder named by the parent.
    // Why: Config and calls files live in that disposable case folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.CHECK_GUEST_SNAPSHOT_SCHEDULE_STAND_IN_DIR;
    // ```
    let case_directory: PathBuf = match std::env::var_os(STAND_IN_DIRECTORY_VARIABLE) {
        Some(value) => PathBuf::from(value),
        None => return Err(String::from("stand-in directory is missing")),
    };
    // What: `program` and `arguments` are this invocation's name and words.
    // Why: The call record and answer lookup use both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [program, ...args] = process.argv;
    // ```
    let (program, arguments): (String, Vec<String>) = invoked_program_and_arguments();
    // What: `calls_path` is the calls file in this case folder.
    // Why: Earlier calls decide which scripted answer this call gets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // join(directory, 'standin-calls.jsonl');
    // ```
    let calls_path: PathBuf = case_directory.join("standin-calls.jsonl");
    // What: Count this program's earlier calls before recording this one.
    // Why: The answer list index is that earlier count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = earlierCalls.length;
    // ```
    let index: usize = earlier_call_count(&calls_path, program.as_str())?;
    // What: Record this invocation's program and arguments.
    // Why: The fixture compares the complete ordered call list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(callsPath, JSON.stringify({ program, args }));
    // ```
    record_call(&calls_path, program.as_str(), arguments.as_slice())?;
    // What: `config` holds every program's scripted answers.
    // Why: This program's list is selected by its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = JSON.parse(readFileSync(configPath, 'utf8'));
    // ```
    let config: StandInConfig = read_config(case_directory.as_path())?;
    // What: `answer` is the selected scripted answer or an empty default.
    // Why: A program with no configured answers ends zero with no output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = config.answers[program] ?? [];
    // const answer = list[Math.min(index, list.length - 1)] ?? {};
    // ```
    let answer: StandInAnswer = match config.answers.get(program.as_str()) {
        Some(list) if !list.is_empty() => {
            let chosen_index: usize = index.min(list.len().saturating_sub(1));
            let selected: &StandInAnswer = &list[chosen_index];
            selected.clone()
        }
        _ => StandInAnswer::default(),
    };
    // What: Write the answer's streams and return its status.
    // Why: The parent observes the scripted result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(answer.status ?? 0);
    // ```
    return give_answer(&answer);
}

/// What:
///  Run the stand-in and print a fixture error when its folder or config is
///  missing.
/// Why:
///  A broken fixture must fail loudly and never act as a successful command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process exits with the scripted status
/// ```
fn main() -> ExitCode {
    // What: Run the inert stand-in and map an error to status one.
    // Why: A missing folder or config is a fixture failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(answer.status ?? 0);
    // ```
    return match run_stand_in() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("check guest snapshot schedule stand-in: {message}");
            ExitCode::from(1)
        }
    };
}

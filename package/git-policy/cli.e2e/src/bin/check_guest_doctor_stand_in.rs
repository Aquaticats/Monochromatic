//! Inert native stand-in for the ZFS doctor reference cases and CLI tests.

/// Import the serde derives that read the answers file and write call records.
///
/// What:
///     `Deserialize` derives the JSON reader and `Serialize` the JSON writer for a record type;
///     their sibling a hand parser would repeat every field name.
/// Why:
///     the stand-in reads its scripted answers from JSON and writes each call as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(standinJson, 'utf8'));
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the sorted map that keeps the answers and the recorded environment in order.
///
/// What:
///     `BTreeMap` is a sorted map of owned keys to values;
///     its sibling `HashMap` keeps no order and would make a written call record unstable.
/// Why:
///     the answers are keyed by program name and the environment is recorded in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = new Map<string, StandInAnswer[]>();
/// ```
use std::collections::BTreeMap;
/// Import the filesystem calls the stand-in makes for its state and answers.
///
/// What:
///     `OpenOptions` opens the call log with create and append flags,
///     `create_dir_all` makes a folder and its parents,
///     `read_to_string` reads a whole text file,
///     `set_permissions` sets permission bits,
///     and `write` writes a whole new file;
///     their sibling `fs::write` would overwrite the call log on every call.
/// Why:
///     the stand-in appends its call log,
///     reads its answers and writes owner-only files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, chmodSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
    set_permissions,
    write,
};
/// Import the standard streams and the `Write` trait that gives them their writing methods.
///
/// What:
///     `std::io` holds the standard output and error handles,
///     and `Write` is the trait with a byte sink's writing methods;
///     their sibling `print!` would panic on a closed standard output.
/// Why:
///     the stand-in writes the scripted standard output and error text of an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::{
    self,
    Write,
};
/// Import the `PermissionsExt` trait that sets a file mode from a number.
///
/// What:
///     `PermissionsExt` adds `from_mode` to a file's permissions on Unix;
///     its sibling the plain permissions type would take only the read-only flag.
/// Why:
///     a written state file gets its owner-only mode the test captures compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, 0o600);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined case and call log paths the stand-in returns.
/// Why:
///     the stand-in joins a case folder with its file names and reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the stand-in answers the scripted status as its exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// The environment variable naming the folder holding this case's answers.
///
/// What:
///     the name of the variable a test sets to point the stand-in at its case folder;
///     its sibling a fixed folder would let two cases share one answers file.
/// Why:
///     the stand-in reads its answers and writes its call log under this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInDirectoryVariable = 'CHECK_GUEST_DOCTOR_STAND_IN_DIR';
/// ```
const STAND_IN_DIRECTORY_VARIABLE: &str = "CHECK_GUEST_DOCTOR_STAND_IN_DIR";
/// The environment variables every recorded call carries.
///
/// What:
///     the names of the home,
///     temporary folder,
///     runtime,
///     backend and path variables a call record keeps;
///     its sibling the whole process environment would record unrelated variables.
/// Why:
///     the captured call lines compare only these variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const selectedEnvironment = ['HOME', 'TMPDIR', 'TMP', 'XDG_RUNTIME_DIR', 'XDG_CACHE_HOME', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_STATE_HOME', 'CHECK_HOME', 'DBUS_SESSION_BUS_ADDRESS', 'MVM_BACKEND', 'MVM_PROVIDER_RECORDS_DIR', 'PATH'];
/// ```
const SELECTED_ENVIRONMENT: [&str; 13] = [
    "HOME",
    "TMPDIR",
    "TMP",
    "XDG_RUNTIME_DIR",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "CHECK_HOME",
    "DBUS_SESSION_BUS_ADDRESS",
    "MVM_BACKEND",
    "MVM_PROVIDER_RECORDS_DIR",
    "PATH",
];

/// One scripted answer the stand-in replays for a call.
///
/// What:
///     the status,
///     standard output and error text to replay,
///     the files to write,
///     and the flag that makes a machine store folder;
///     its sibling running the real program would need the tools and a guest this stand-in avoids.
/// Why:
///     the captured doctor cases replay these answers without starting the real programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInAnswer = { status?: number; stdout?: string; stderr?: string; writeLast?: string; writeFileOption?: string; makeMachineStore?: boolean };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StandInAnswer {
    /// The exit status to replay,
    /// 0 when absent.
    status: Option<i32>,
    /// The text to write on standard output,
    /// nothing when absent.
    stdout: Option<String>,
    /// The text to write on standard error,
    /// nothing when absent.
    stderr: Option<String>,
    /// Text to write into the last argument's file,
    /// none when absent.
    write_last: Option<String>,
    /// Text to write into the file a `--file` option names,
    /// none when absent.
    write_file_option: Option<String>,
    /// Whether a `node` call should create the machine's shared store folder,
    /// absent when it should not.
    make_machine_store: Option<bool>,
}

/// The scripted answers of one case folder,
/// keyed by program name.
///
/// What:
///     holds one ordered answer list per program,
///     read from the case folder's `standin.json`;
///     its sibling a single answer would give up on a program called more than once.
/// Why:
///     a case replays a different answer for each call of the same program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInConfig = { answers: Map<string, StandInAnswer[]> };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
struct StandInConfig {
    /// Every program's ordered answer list,
    /// empty when the file names none.
    #[serde(default)]
    answers: BTreeMap<String, Vec<StandInAnswer>>,
}

/// One call the stand-in wrote as a line of the call log.
///
/// What:
///     the program's name,
///     its argument words and the selected environment of the call;
///     its sibling a bare argument list would lose which variables the call saw.
/// Why:
///     the captured call lines compare the program,
///     its arguments and its selected environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { program: string; args: string[]; env: Record<string, string> };
/// ```
#[derive(Serialize)]
struct RecordedCall<'call> {
    /// The program name the stand-in was invoked under.
    program: &'call str,
    /// The argument words the call carried.
    args: &'call [String],
    /// The selected environment variables the call saw.
    env: BTreeMap<String, String>,
}

/// Read one case folder's scripted answers from its `standin.json`.
///
/// What:
///     joins the case folder with `standin.json`,
///     reads the text and parses it;
///     its sibling a missing file is an error rather than an empty answer list.
/// Why:
///     the stand-in must answer from the case's own script and fail loudly when it is unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readConfig(caseDirectory: string): StandInConfig { return JSON.parse(readFileSync(join(caseDirectory, 'standin.json'), 'utf8')); }
/// ```
fn read_config(case_directory: &Path) -> Result<StandInConfig, String> {
    let path: PathBuf = case_directory.join("standin.json");
    let text: String = read_to_string(path.as_path())
        .map_err(|error| return format!("config cannot be read: {error}"))?;
    return serde_json::from_str::<StandInConfig>(text.as_str())
        .map_err(|error| return format!("config is not valid JSON: {error}"));
}

/// Count the earlier calls of one program in the call log.
///
/// What:
///     reads the call log line by line and counts the lines whose program matches,
///     treating a missing log as empty;
///     its sibling a whole-file split would count lines of other programs too.
/// Why:
///     the stand-in picks the answer index from how many times this program was called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function earlierCallCount(callsPath: string, program: string): number
/// ```
fn earlier_call_count(
    calls_path: &Path,
    program: &str,
) -> Result<usize, String> {
    let text: String = match read_to_string(calls_path) {
        Ok(read) => read,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("calls file cannot be read: {error}")),
    };
    let mut count: usize = 0;
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: serde_json::Value = serde_json::from_str(line)
            .map_err(|error| return format!("calls line is not valid JSON: {error}"))?;
        if parsed["program"].as_str() == Some(program) {
            count = count.saturating_add(1);
        }
    }
    return Ok(count);
}

/// Collect the selected environment variables this process carries.
///
/// What:
///     reads each variable named in `SELECTED_ENVIRONMENT` when it is set;
///     its sibling `std::env::vars` would copy variables the captured records never hold.
/// Why:
///     every recorded call keeps the same small set of variables the captures compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedEnvironment(): Record<string, string>
/// ```
fn selected_environment() -> BTreeMap<String, String> {
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    for name in SELECTED_ENVIRONMENT {
        if let Some(value) = std::env::var_os(name) {
            variables.insert(
                name.to_owned(),
                value.to_string_lossy().into_owned(),
            );
        }
    }
    return variables;
}

/// Append one call to the call log as a JSON line.
///
/// What:
///     builds the call record with the selected environment and appends its JSON line to the log;
///     its sibling `fs::write` would replace the earlier lines of the log.
/// Why:
///     the captured cases compare every call of the run in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordCall(callsPath: string, program: string, arguments: string[]): void
/// ```
fn record_call(
    calls_path: &Path,
    program: &str,
    arguments: &[String],
) -> Result<(), String> {
    let record = RecordedCall {
        program,
        args: arguments,
        env: selected_environment(),
    };
    let serialized: String = serde_json::to_string(&record)
        .map_err(|error| return error.to_string())?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path)
        .map_err(|error| return format!("calls file cannot be opened: {error}"))?;
    return file
        .write_all(format!("{serialized}\n").as_bytes())
        .map_err(|error| return format!("calls file cannot be written: {error}"));
}

/// Write one file with owner-only permissions,
/// making its folder first.
///
/// What:
///     creates the file's parent folder,
///     writes the content,
///     and sets mode `0o600`;
///     its sibling `fs::write` alone would leave the default mode.
/// Why:
///     a state file the stand-in writes is read by only this account the way the captures show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeOwnerOnly(destination: string, content: string): void
/// ```
fn write_owner_only(
    destination: &str,
    content: &str,
) -> Result<(), String> {
    let path: &Path = Path::new(destination);
    if let Some(parent) = path.parent() {
        create_dir_all(parent)
            .map_err(|error| return format!("parent cannot be created: {error}"))?;
    }
    write(path, content.as_bytes())
        .map_err(|error| return format!("file cannot be written: {error}"))?;
    set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|error| return format!("mode cannot be set: {error}"))?;
    return Ok(());
}

/// Replay one answer's file writes and folder effects for a call.
///
/// What:
///     creates the machine store folder a `node --name` call needs when asked,
///     writes text into the last argument's file or the file a `--file` option names;
///     its sibling doing this after answering would write files a failed call never made.
/// Why:
///     the captured doctor cases check the files each answer leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAnswer(answer: StandInAnswer, program: string, arguments: string[]): void
/// ```
fn apply_answer(
    answer: &StandInAnswer,
    program: &str,
    arguments: &[String],
) -> Result<(), String> {
    if answer.make_machine_store == Some(true) && program == "node" {
        let mut name: String = String::new();
        let mut index: usize = 0;
        while index < arguments.len() {
            if arguments[index] == "--name" && index + 1 < arguments.len() {
                name = arguments[index + 1].clone();
            }
            index = index.saturating_add(1);
        }
        let home: String = std::env::var("HOME").unwrap_or_default();
        let store: PathBuf = PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("mvm")
            .join("vms")
            .join(name)
            .join("shared");
        create_dir_all(store.as_path())
            .map_err(|error| return format!("machine store cannot be created: {error}"))?;
    }
    if let Some(content) = answer.write_last.as_deref()
        && let Some(last) = arguments.last()
    {
        write_owner_only(last.as_str(), content)?;
    }
    if let Some(content) = answer.write_file_option.as_deref() {
        let mut index: usize = 0;
        while index < arguments.len() {
            if arguments[index] == "--file" && index + 1 < arguments.len() {
                write_owner_only(arguments[index + 1].as_str(), content)?;
            }
            index = index.saturating_add(1);
        }
    }
    return Ok(());
}

/// Write one answer's standard output and error and answer its exit status.
///
/// What:
///     writes the scripted output and error text,
///     flushes both,
///     and answers the scripted status,
///     or 1 when it does not fit a status byte;
///     its sibling `std::process::exit` would skip the flush of the written text.
/// Why:
///     the replay must produce the output and status the case scripted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveAnswer(answer: StandInAnswer): number
/// ```
fn give_answer(answer: &StandInAnswer) -> Result<ExitCode, String> {
    if let Some(text) = answer.stdout.as_deref() {
        let mut output = io::stdout();
        output
            .write_all(text.as_bytes())
            .map_err(|error| return format!("stdout cannot be written: {error}"))?;
        let _flushed = output.flush();
    }
    if let Some(text) = answer.stderr.as_deref() {
        let mut errors = io::stderr();
        errors
            .write_all(text.as_bytes())
            .map_err(|error| return format!("stderr cannot be written: {error}"))?;
        let _flushed = errors.flush();
    }
    let status: i32 = answer.status.unwrap_or(0);
    let code: u8 = match u8::try_from(status) {
        Ok(value) => value,
        Err(_out_of_range) => 1,
    };
    return Ok(ExitCode::from(code));
}

/// Read the name this program was invoked under and its argument words.
///
/// What:
///     takes the process argument words,
///     the program name's last segment,
///     and every word after it as the arguments;
///     its sibling `std::env::args` would panic on a word that is not valid text.
/// Why:
///     the stand-in picks its answer by the program name the caller spelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invokedProgramAndArguments(): [string, string[]]
/// ```
fn invoked_program_and_arguments() -> (String, Vec<String>) {
    let words: Vec<String> = std::env::args_os()
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    let program: String = match words.first() {
        Some(first) => match PathBuf::from(first).file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => first.clone(),
        },
        None => String::new(),
    };
    let arguments: Vec<String> = if words.len() > 1 {
        words[1..].to_vec()
    } else {
        Vec::new()
    };
    return (program, arguments);
}

/// Run the stand-in for one call:
/// record it,
/// choose its answer and replay it.
///
/// What:
///     reads the case folder from its variable,
///     counts earlier calls,
///     records this call,
///     reads the answers and replays the indexed one,
///     clamping to the last when fewer are listed;
///     its sibling a fixed index would repeat the first answer for every call.
/// Why:
///     this is the whole body of one scripted program invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runStandIn(): number
/// ```
fn run_stand_in() -> Result<ExitCode, String> {
    let case_directory: PathBuf = match std::env::var_os(STAND_IN_DIRECTORY_VARIABLE) {
        Some(value) => PathBuf::from(value),
        None => return Err(String::from("stand-in directory is missing")),
    };
    let (program, arguments): (String, Vec<String>) = invoked_program_and_arguments();
    let calls_path: PathBuf = case_directory.join("calls.jsonl");
    let index: usize = earlier_call_count(calls_path.as_path(), program.as_str())?;
    record_call(calls_path.as_path(), program.as_str(), arguments.as_slice())?;
    let config: StandInConfig = read_config(case_directory.as_path())?;
    let answer: StandInAnswer = match config.answers.get(program.as_str()) {
        Some(list) if !list.is_empty() => {
            let chosen_index: usize = index.min(list.len().saturating_sub(1));
            list[chosen_index].clone()
        }
        _ => StandInAnswer::default(),
    };
    apply_answer(&answer, program.as_str(), arguments.as_slice())?;
    return give_answer(&answer);
}

/// Run the stand-in and answer its exit status.
///
/// What:
///     runs one call and prints a refused case's message on standard error before status 1;
///     its sibling `std::process::exit` would skip the flush of its printed line.
/// Why:
///     this is the executable entry the doctor test cases invoke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number
/// ```
fn main() -> ExitCode {
    return match run_stand_in() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("check guest doctor stand-in: {message}");
            ExitCode::from(1)
        }
    };
}

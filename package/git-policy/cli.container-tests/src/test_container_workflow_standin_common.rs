//! What:
//!  Shared environment,
//!  logging,
//!  state and answer helpers of the inert gate test-container workflow stand-in.
//! Why:
//!  The Podman,
//!  Cargo,
//!  rustup and resolver stand-in roles share one call log,
//!  scenario reader,
//!  state directory and answer emitter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const scenario = JSON.parse(readFileSync(process.env.WORKFLOW_STANDIN_SCENARIO, 'utf8'));
//! ```

/// Import filesystem operations for logs,
/// state and markers.
use std::fs;
/// Import the standard file open options the stand-in writes its log and state with.
///
/// What:
///     `OpenOptions` builds a file handle with chosen create,
///     append and truncate flags;
///     its sibling `fs::write` would overwrite the log on every call.
/// Why:
///     the stand-in appends each call record to its log and writes state files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// Import `Write` for log lines and child streams.
use std::io::Write;
/// Import path types for state files.
use std::path::{
    Path,
    PathBuf,
};
/// Import exit status and timing types.
use std::process::ExitCode;
/// Import the duration and instant the stand-in measures its pauses with.
///
/// What:
///     `Duration` is a span of time and `Instant` a point on the monotonic clock;
///     their sibling `SystemTime` can jump when the clock is adjusted.
/// Why:
///     a stand-in holding until a release file appears measures its wait and deadline with these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = Date.now();
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the serializer that writes the stand-in's recorded calls as JSON.
///
/// What:
///     `Serialize` derives the JSON writer for a record type;
///     its sibling `Deserialize` reads JSON,
///     which the stand-in never does for its records.
/// Why:
///     each recorded call is written to the log as one JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(call);
/// ```
use serde::Serialize;

/// Environment variable holding the stand-in call log path.
pub const LOG_VARIABLE: &str = "WORKFLOW_STANDIN_LOG";
/// Environment variable holding the stand-in state directory.
pub const STATE_VARIABLE: &str = "WORKFLOW_STANDIN_STATE";
/// Environment variable holding the scenario JSON file path.
pub const SCENARIO_VARIABLE: &str = "WORKFLOW_STANDIN_SCENARIO";
/// Environment variable holding the disposable case root.
pub const ROOT_VARIABLE: &str = "WORKFLOW_STANDIN_ROOT";
/// Environment variable holding the fixture rustc path.
pub const RUSTC_VARIABLE: &str = "WORKFLOW_STANDIN_TOOLCHAIN_RUSTC";
/// Poll interval while waiting for a marker or manifest line.
const WAIT_POLL: Duration = Duration::from_millis(5);
/// Upper bound on one stand-in synchronization wait.
const WAIT_BOUND: Duration = Duration::from_secs(30);
/// Environment variable asking each call record to include its PATH.
pub const RECORD_PATH_VARIABLE: &str = "WORKFLOW_STANDIN_RECORD_PATH";
// What: The C library's signal function, used only to ignore `SIGTERM` in a stand-in.
// Why: A deadline's grace and kill path needs a child that does not end on SIGTERM.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', () => {});
// ```
/// Wraps the C library's `signal` so a stand-in can ignore `SIGTERM`.
unsafe extern "C" {
    /// Set one signal's disposition and answer the previous one.
    fn signal(
        signum: i32,
        handler: usize,
    ) -> usize;
}

/// One recorded stand-in invocation.
#[derive(Serialize)]
pub struct Call<'a> {
    /// Executable role selected from the stand-in file name.
    pub role: &'a str,
    /// Complete argument array passed to the program.
    pub args: &'a [String],
    /// The `PATH` this invocation received when the caller asked for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// Ignore `SIGTERM` so a bounded stop reaches its grace before the hard kill.
pub fn ignore_sigterm() {
    /// Linux's signal number for a termination request.
    const SIGTERM_NUMBER: i32 = 15;
    /// The C library's ignore disposition value.
    const SIG_IGN: usize = 1;
    // SAFETY: `signal` takes two integers and writes no memory of ours; the
    // helper is a disposable process and ignores only SIGTERM for its own life.
    let _previous: usize = unsafe { signal(SIGTERM_NUMBER, SIG_IGN) };
}

/// Sleep forever until the runner or a signal ends the helper.
pub fn wait_forever() -> ExitCode {
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Write one stream immediately so a parent watching a pipe sees it live.
pub fn write_live(
    mut stream: impl Write,
    text: &str,
) {
    if !text.is_empty() {
        let _written: std::io::Result<()> = stream.write_all(text.as_bytes());
        let _flushed: std::io::Result<()> = stream.flush();
    }
}

/// Read one environment variable's text.
pub fn environment(name: &str) -> Option<String> {
    return std::env::var(name).ok();
}

/// Read and parse the configured scenario JSON object.
pub fn scenario() -> serde_json::Value {
    let path: String = environment(SCENARIO_VARIABLE).unwrap_or_default();
    let text: String = fs::read_to_string(path).unwrap_or_default();
    return serde_json::from_str(text.as_str()).unwrap_or(serde_json::Value::Null);
}

/// Read one optional string field from a JSON value.
pub fn text_of(value: Option<&serde_json::Value>) -> String {
    return value
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
}

/// Read one optional integer status field from a JSON value.
pub fn status_of(value: Option<&serde_json::Value>) -> i32 {
    return value
        .and_then(serde_json::Value::as_i64)
        .and_then(|number| return i32::try_from(number).ok())
        .unwrap_or(0);
}

/// Write both answer streams and answer the status as an exit code.
pub fn emit(
    stdout: &str,
    stderr: &str,
    status: i32,
) -> ExitCode {
    if !stdout.is_empty() {
        let _out: std::io::Result<()> = std::io::stdout().write_all(stdout.as_bytes());
    }
    if !stderr.is_empty() {
        let _err: std::io::Result<()> = std::io::stderr().write_all(stderr.as_bytes());
    }
    return ExitCode::from(u8::try_from(status).unwrap_or(1));
}

/// Emit one configured answer object with status,
/// stdout and stderr fields.
pub fn emit_answer(answer: Option<&serde_json::Value>) -> ExitCode {
    return emit(
        text_of(answer.and_then(|value| return value.get("stdout"))).as_str(),
        text_of(answer.and_then(|value| return value.get("stderr"))).as_str(),
        status_of(answer.and_then(|value| return value.get("status"))),
    );
}

/// Find the value immediately after one option in an argument array.
pub fn option(
    arguments: &[String],
    name: &str,
) -> Option<String> {
    let position = arguments.iter().position(|word| return word == name)?;
    return arguments.get(position + 1).cloned();
}

/// Append one call record line to the local log.
pub fn log_call(
    role: &str,
    arguments: &[String],
) {
    let path: String = match environment(LOG_VARIABLE) {
        Some(found) => found,
        None => return,
    };
    let recorded_path: Option<String> = match environment(RECORD_PATH_VARIABLE).as_deref() {
        Some("1") => environment("PATH"),
        _ => None,
    };
    let record = Call {
        role,
        args: arguments,
        path: recorded_path,
    };
    let line: String = match serde_json::to_string(&record) {
        Ok(text) => text,
        Err(_error) => return,
    };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path.as_str()) {
        let _written: std::io::Result<()> = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// Path of one file in the stand-in state directory.
pub fn state_path(name: &str) -> PathBuf {
    let directory: String = environment(STATE_VARIABLE).unwrap_or_default();
    return Path::new(directory.as_str()).join(name);
}

/// Read,
/// answer and advance one numeric state counter.
pub fn next_count(name: &str) -> u64 {
    let path: PathBuf = state_path(name);
    let current: u64 = fs::read_to_string(path.as_path())
        .ok()
        .and_then(|text| return text.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let _written: std::io::Result<()> = fs::write(path.as_path(), (current + 1).to_string());
    return current;
}

/// Read the derived base tags this stand-in has built.
pub fn built_tags() -> Vec<String> {
    let text: String =
        fs::read_to_string(state_path("built-base-tags").as_path()).unwrap_or_default();
    return serde_json::from_str::<Vec<String>>(text.as_str()).unwrap_or_default();
}

/// Remember one derived base tag this stand-in built.
pub fn remember_tag(tag: &str) {
    let mut tags: Vec<String> = built_tags();
    tags.push(tag.to_string());
    if let Ok(text) = serde_json::to_string(&tags) {
        let _written: std::io::Result<()> =
            fs::write(state_path("built-base-tags").as_path(), text);
    }
}

/// Write one synchronization marker file.
pub fn write_marker(name: &str) {
    let path: PathBuf = state_path(name);
    if let Some(parent) = path.parent() {
        let _made: std::io::Result<()> = fs::create_dir_all(parent);
    }
    let _written: std::io::Result<()> = fs::write(path, b"1");
}

/// Wait for one predicate within the fixed bound.
pub fn wait_for(check: impl Fn() -> bool) -> Result<(), ExitCode> {
    let started = Instant::now();
    loop {
        if check() {
            return Ok(());
        }
        if started.elapsed() >= WAIT_BOUND {
            eprintln!("stand-in wait bound");
            return Err(ExitCode::from(97));
        }
        std::thread::sleep(WAIT_POLL);
    }
}

/// Whether the manifest file currently contains one expected text.
pub fn manifest_contains(
    manifest: &Path,
    text: &str,
) -> bool {
    return fs::read_to_string(manifest)
        .map(|body| return body.contains(text))
        .unwrap_or(false);
}

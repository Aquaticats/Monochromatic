//! What:
//!  The disposable native stand-in `podman` program for the live gate pair tests.
//! Why:
//!  The tests exercise real command generation,
//!  process supervision,
//!  deadline termination,
//!  manifest Started callbacks and captured Clippy output without a real container daemon,
//!  Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the disposable stand-in podman Node program in the capture probe
//! ```

/// Import filesystem operations for markers,
/// ID files and the manifest.
use std::fs;
/// Import file opening for the argument log.
use std::fs::OpenOptions;
/// Import `Write` for output and the argument log.
use std::io::{
    self,
    Write,
};
/// Import paths for disposable fixtures.
use std::path::PathBuf;
/// Import the exit status type.
use std::process::ExitCode;
/// Import duration and instant for bounded wait loops.
use std::time::{
    Duration,
    Instant,
};

/// Name of the JSON argument log environment variable.
const LOG_VARIABLE: &str = "LIVE_PAIR_LOG";
/// Name of the synchronization marker folder environment variable.
const SEQUENCE_VARIABLE: &str = "LIVE_PAIR_SEQ";
/// Name of the run manifest path environment variable.
const MANIFEST_VARIABLE: &str = "LIVE_PAIR_MANIFEST";
/// Name of the scenario JSON environment variable.
const SCENARIO_VARIABLE: &str = "LIVE_PAIR_SCENARIO";
/// Name of the suite container ID environment variable.
const SUITE_ID_VARIABLE: &str = "LIVE_PAIR_SUITE_ID";
/// Name of the Clippy container ID environment variable.
const CLIPPY_ID_VARIABLE: &str = "LIVE_PAIR_CLIPPY_ID";
/// Marker written when the suite container client starts.
const SUITE_RUN_MARKER: &str = "suite-run";
/// Marker written when the suite container removal starts.
const SUITE_REMOVED_MARKER: &str = "suite-removed";
/// Poll interval while waiting for a marker or manifest text.
const WAIT_POLL: Duration = Duration::from_millis(5);
/// Upper bound on one stand-in synchronization wait.
///
/// A correct run finishes each wait in milliseconds;
/// the bound only keeps a failing run from waiting forever.
const WAIT_BOUND: Duration = Duration::from_secs(60);
/// Exit code used when a synchronization wait exceeds its bound.
const WAIT_BOUND_EXIT: u8 = 97;

/// One container role's scripted exit and output settings.
struct RoleScenario {
    /// Exit status the client returns.
    exit: i32,
    /// Text written to standard output.
    stdout: String,
    /// Text written to standard error.
    stderr: String,
    /// Whether the client hangs until the runner stops it.
    hang: bool,
}

/// Read one string field of an optional JSON object.
fn text_field(
    value: Option<&serde_json::Value>,
    key: &str,
) -> String {
    return match value.and_then(|object| return object.get(key)) {
        Some(field) => field.as_str().unwrap_or("").to_string(),
        None => String::new(),
    };
}

/// Read one whole-number field of an optional JSON object.
fn number_field(
    value: Option<&serde_json::Value>,
    key: &str,
) -> i32 {
    return match value.and_then(|object| return object.get(key)) {
        Some(field) => match field.as_i64() {
            Some(number) => i32::try_from(number).unwrap_or(0),
            None => 0,
        },
        None => 0,
    };
}

/// Read one boolean field of an optional JSON object.
fn bool_field(
    value: Option<&serde_json::Value>,
    key: &str,
) -> bool {
    return match value.and_then(|object| return object.get(key)) {
        Some(field) => field.as_bool().unwrap_or(false),
        None => false,
    };
}

/// Parse one role scenario out of the scenario object.
fn role_scenario(
    scenario: &serde_json::Value,
    role_name: &str,
) -> RoleScenario {
    let role = scenario.get(role_name);
    return RoleScenario {
        exit: number_field(role, "exit"),
        stdout: text_field(role, "stdout"),
        stderr: text_field(role, "stderr"),
        hang: bool_field(role, "hang"),
    };
}

/// Read the scenario JSON from the environment.
fn scenario_value() -> serde_json::Value {
    let text: String = std::env::var(SCENARIO_VARIABLE).unwrap_or_default();
    return serde_json::from_str(text.as_str()).unwrap_or(serde_json::Value::Null);
}

/// Read one environment path variable.
fn environment_path(name: &str) -> Option<PathBuf> {
    return std::env::var(name).ok().map(PathBuf::from);
}

/// Find the value after one option in an argument array.
fn option_value(
    arguments: &[String],
    name: &str,
) -> Option<String> {
    for (index, argument) in arguments.iter().enumerate() {
        if argument == name {
            return arguments.get(index + 1).cloned();
        }
    }
    return None;
}

/// Tell whether a container's ID file belongs to the suite role.
fn is_suite_role(arguments: &[String]) -> bool {
    return match option_value(arguments, "--cidfile") {
        Some(path) => path.ends_with("/suite.cid"),
        None => false,
    };
}

/// Append one JSON argument array to the stand-in argument log.
fn append_call(arguments: &[String]) {
    let log_path: PathBuf = match environment_path(LOG_VARIABLE) {
        Some(found) => found,
        None => return,
    };
    let line: String = match serde_json::to_string(arguments) {
        Ok(serialized) => serialized,
        Err(_) => return,
    };
    let mut file = match OpenOptions::new().create(true).append(true).open(log_path) {
        Ok(found) => found,
        Err(_) => return,
    };
    let _written: io::Result<()> = file
        .write_all(line.as_bytes())
        .and_then(|_| return file.write_all(b"\n"));
}

/// Write one synchronization marker file.
fn write_marker(name: &str) {
    let folder: PathBuf = match environment_path(SEQUENCE_VARIABLE) {
        Some(found) => found,
        None => return,
    };
    let _written: io::Result<()> = fs::write(folder.join(name), b"1");
}

/// Wait until one synchronization marker exists or the wait bound passes.
fn wait_marker(name: &str) -> Result<(), ExitCode> {
    let folder: PathBuf = match environment_path(SEQUENCE_VARIABLE) {
        Some(found) => found,
        None => return Ok(()),
    };
    let started: Instant = Instant::now();
    loop {
        if folder.join(name).exists() {
            return Ok(());
        }
        if started.elapsed() >= WAIT_BOUND {
            return Err(ExitCode::from(WAIT_BOUND_EXIT));
        }
        std::thread::sleep(WAIT_POLL);
    }
}

/// Wait until the manifest file text contains the expected ID.
fn wait_manifest_contains(expected: &str) -> Result<(), ExitCode> {
    let manifest_path: PathBuf = match environment_path(MANIFEST_VARIABLE) {
        Some(found) => found,
        None => return Ok(()),
    };
    let started: Instant = Instant::now();
    loop {
        let text: String = fs::read_to_string(manifest_path.as_path()).unwrap_or_default();
        if text.contains(expected) {
            return Ok(());
        }
        if started.elapsed() >= WAIT_BOUND {
            return Err(ExitCode::from(WAIT_BOUND_EXIT));
        }
        std::thread::sleep(WAIT_POLL);
    }
}

/// Write one container's ID file with Podman's trailing newline.
fn write_id_file(
    arguments: &[String],
    id: &str,
) {
    let cid_file: String = match option_value(arguments, "--cidfile") {
        Some(found) => found,
        None => return,
    };
    let _written: io::Result<()> = fs::write(cid_file, format!("{id}\n"));
}

/// Write one optional output stream without failing on a closed pipe.
fn write_stream(
    mut stream: impl Write,
    text: &str,
) {
    if text.is_empty() {
        return;
    }
    let _written: io::Result<()> = stream.write_all(text.as_bytes());
}

/// Sleep until the runner stops this hanging client.
fn hang_forever() -> ExitCode {
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Run the scripted `podman run` scenario for one role.
fn run_container(arguments: &[String]) -> ExitCode {
    let scenario: serde_json::Value = scenario_value();
    let suite: RoleScenario = role_scenario(&scenario, "suite");
    let clippy: RoleScenario = role_scenario(&scenario, "clippy");
    let suite_id: String = std::env::var(SUITE_ID_VARIABLE).unwrap_or_default();
    let clippy_id: String = std::env::var(CLIPPY_ID_VARIABLE).unwrap_or_default();
    if is_suite_role(arguments) {
        append_call(arguments);
        write_marker(SUITE_RUN_MARKER);
        write_id_file(arguments, suite_id.as_str());
        if let Err(code) = wait_manifest_contains(suite_id.as_str()) {
            return code;
        }
        if suite.hang {
            return hang_forever();
        }
        if let Err(code) = wait_manifest_contains(clippy_id.as_str()) {
            return code;
        }
        write_stream(std::io::stdout(), suite.stdout.as_str());
        write_stream(std::io::stderr(), suite.stderr.as_str());
        return ExitCode::from(u8::try_from(suite.exit).unwrap_or(0));
    }
    if let Err(code) = wait_marker(SUITE_RUN_MARKER) {
        return code;
    }
    append_call(arguments);
    if let Err(code) = wait_manifest_contains(suite_id.as_str()) {
        return code;
    }
    write_id_file(arguments, clippy_id.as_str());
    if clippy.hang {
        return hang_forever();
    }
    if !suite.hang
        && let Err(code) = wait_marker(SUITE_REMOVED_MARKER)
    {
        return code;
    }
    write_stream(std::io::stdout(), clippy.stdout.as_str());
    write_stream(std::io::stderr(), clippy.stderr.as_str());
    return ExitCode::from(u8::try_from(clippy.exit).unwrap_or(0));
}

/// Run the scripted `podman rm` scenario for one role.
fn remove_container(arguments: &[String]) -> ExitCode {
    append_call(arguments);
    if is_suite_role(arguments) {
        write_marker(SUITE_REMOVED_MARKER);
    }
    return ExitCode::SUCCESS;
}

/// Answer as the stand-in `podman` program.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let command: &str = match arguments.first() {
        Some(word) => word.as_str(),
        None => "no-command",
    };
    if command == "run" {
        return run_container(arguments.as_slice());
    }
    if command == "rm" {
        return remove_container(arguments.as_slice());
    }
    return ExitCode::SUCCESS;
}

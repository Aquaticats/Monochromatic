//! What:
//!  The client half of the command line:
//! build the options that reach a server,
//! send one request,
//! and resolve paths the server receives.
//! Why:
//!  Every command that talks to a server shares these steps,
//! and keeping them apart leaves `commands.rs` to choose the request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function request(endpoint: Endpoint, user: boolean, method: string, params: unknown, sink: EventSink): Promise<number>
//! ```

/// Imports `DEFAULT_IDLE_SECONDS`,
/// `IDLE_SECONDS_VARIABLE` from `crate::commands`.
use crate::commands::{
    DEFAULT_IDLE_SECONDS,
    IDLE_SECONDS_VARIABLE,
};
/// Imports `ClientOptions`,
/// `connect` from `monochromatic_file_enforcer::client`.
use monochromatic_file_enforcer::client::{
    ClientOptions,
    connect,
};
/// Imports `Diagnostic` from `monochromatic_file_enforcer::diagnostic`.
use monochromatic_file_enforcer::diagnostic::Diagnostic;
/// Imports `Endpoint` from `monochromatic_file_enforcer::endpoint`.
use monochromatic_file_enforcer::endpoint::Endpoint;
/// Imports `EventSink` from `monochromatic_file_enforcer::event`.
use monochromatic_file_enforcer::event::EventSink;
/// Imports `object` from `monochromatic_file_enforcer::json_build`.
use monochromatic_file_enforcer::json_build::object;
/// Imports `ServerLaunch` from `monochromatic_file_enforcer::launch`.
use monochromatic_file_enforcer::launch::ServerLaunch;
/// Imports `EXIT_DRIFT`,
/// `EXIT_USAGE` from `monochromatic_file_enforcer::run`.
use monochromatic_file_enforcer::run::{
    EXIT_DRIFT,
    EXIT_USAGE,
};
/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `OsString` from `std::ffi`.
use std::ffi::OsString;
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Duration` from `std::time`.
use std::time::Duration;

/// How long a client keeps trying to reach or start a server.
const CONNECT_DEADLINE: Duration = Duration::from_secs(15);

/// What:
///  The idle seconds to give a server this client starts.
/// Why:
///  Containers and CI want a short,
/// deterministic shutdown;
/// people want a server that stays warm.
///
/// A malformed value is a usage error rather than a silent fall back to the default,
/// because a container or CI job that typos its idle time would otherwise keep servers alive for
///  `DEFAULT_IDLE_SECONDS` with nothing to show why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function idleSeconds(): number
/// ```
fn idle_seconds() -> Result<u64, Diagnostic> {
    let Ok(text) = std::env::var(IDLE_SECONDS_VARIABLE) else {
        return Ok(DEFAULT_IDLE_SECONDS);
    };
    let Ok(seconds) = text.parse::<u64>() else {
        let message = format!(
            "{IDLE_SECONDS_VARIABLE} is set to '{text}', which is not a whole number of seconds; unset it or give a number such as {DEFAULT_IDLE_SECONDS}"
        );
        return Err(Diagnostic::new("idle-seconds-invalid", &message));
    };
    return Ok(seconds);
}

/// What:
///  Emit one diagnostic as an error event and return the usage exit code.
/// Why:
///  Resolution failures before any server is involved are bad command lines or configs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usageFailure(sink: EventSink, error: Diagnostic): number
/// ```
pub(crate) fn usage_failure(
    sink: &mut dyn EventSink,
    error: &Diagnostic,
) -> i32 {
    sink.emit(error.to_event("error"));
    return EXIT_USAGE;
}

/// What:
///  Build the client options for an endpoint:
/// how to reach the server and how to start one.
/// Why:
///  The server is started by running this same executable with the hidden `serve` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientOptions(endpoint: Endpoint, user: boolean): ClientOptions
/// ```
fn client_options(
    endpoint: &Endpoint,
    user: bool,
) -> Result<ClientOptions, Diagnostic> {
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => {
            let message = format!("cannot find this executable to start the server: {error}");
            return Err(Diagnostic::new("server-start-failed", &message));
        }
    };
    let mut args: Vec<OsString> = vec![
        OsString::from("serve"),
        OsString::from("--root"),
        endpoint.root.clone().into_os_string(),
    ];
    args.push(OsString::from("--socket"));
    args.push(endpoint.socket.clone().into_os_string());
    args.push(OsString::from("--idle-seconds"));
    let seconds = idle_seconds()?;
    args.push(OsString::from(seconds.to_string()));
    if user {
        args.push(OsString::from("--user"));
    }
    let launch = ServerLaunch {
        program,
        args,
    };
    return Ok(ClientOptions {
        root: endpoint.root.clone(),
        socket: endpoint.socket.clone(),
        launch,
        deadline: CONNECT_DEADLINE,
    });
}

/// What:
///  Send one request to the endpoint's server and return the exit code.
/// Why:
///  The shared body of `write`,
/// `check`,
/// `explain`,
/// `watch` and the `user` commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function request(endpoint: Endpoint, user: boolean, method: string, params: unknown, sink: EventSink): Promise<number>
/// ```
pub(crate) fn request(
    endpoint: &Endpoint,
    user: bool,
    method: &str,
    params: Value,
    sink: &mut dyn EventSink,
) -> i32 {
    let options = match client_options(endpoint, user) {
        Ok(options) => options,
        Err(error) => return usage_failure(sink, &error),
    };
    let mut connection = match connect(&options) {
        Ok(connection) => connection,
        Err(error) => {
            sink.emit(error.to_event("error"));
            return EXIT_DRIFT;
        }
    };
    // Planted fault: one extra program started.
    let _ = std::process::Command::new("/usr/bin/grep")
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    return connection.request(method, params, sink);
}

/// What:
///  The `run` request parameters for a mode name and config path.
/// Why:
///  The server rebuilds a `RunRequest` from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runParams(mode: string, config: string, extra: Record<string, unknown>): unknown
/// ```
pub(crate) fn run_params(
    mode: &str,
    config: &Path,
    extra: &[(&str, Value)],
) -> Value {
    let mut pairs: Vec<(&str, Value)> = vec![
        ("mode", Value::from(mode)),
        ("configPath", Value::from(config.display().to_string())),
    ];
    for pair in extra {
        pairs.push((pair.0, pair.1.clone()));
    }
    return object(&pairs);
}

/// What:
///  Make a possibly relative path absolute against the current directory.
/// Why:
///  The server's current directory is not the client's,
/// so every path crosses the socket absolute.
///  A current directory that cannot be read is a usage error,
/// never a relative path sent to a server that would resolve it somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absolutePath(path: string): string  // throws
/// ```
pub(crate) fn absolute_path(path: &Path) -> Result<PathBuf, Diagnostic> {
    return absolute_path_against(path, std::env::current_dir());
}

/// What:
///  Make a possibly relative path absolute against the given current directory,
/// or fail with a diagnostic naming the path when the directory could not be read.
/// Why:
///  Taking the directory as a value lets a test supply the failure without changing this
/// process's own working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absolutePathAgainst(path: string, current: string | Error): string  // throws
/// ```
pub(crate) fn absolute_path_against(
    path: &Path,
    current_directory: std::io::Result<PathBuf>,
) -> Result<PathBuf, Diagnostic> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let directory = match current_directory {
        Ok(directory) => directory,
        Err(error) => {
            let message = format!(
                "cannot make the relative path '{}' absolute because the current directory could not be read: {error}",
                path.display()
            );
            return Err(Diagnostic::new("usage-error", &message)
                .with_hint("pass an absolute path or run from a directory that exists"));
        }
    };
    return Ok(directory.join(path));
}

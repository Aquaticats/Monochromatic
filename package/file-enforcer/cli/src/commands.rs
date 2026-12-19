//! What:
//!  Turn a parsed command line into a request to the right server,
//! or run the server itself.
//! Why:
//!  Every command except the hidden `serve` is a client of the per-worktree (or per-user) server,
//! which starts on demand and exits when idle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function dispatch(cli: Cli, sink: EventSink): Promise<number>
//! ```

/// Imports `Cli`,
/// `Command`,
/// `UserCommand` from `crate::args`.
use crate::args::{
    Cli,
    Command,
    UserCommand,
    WatchServiceCommand,
};
/// Imports `resolve_repository` from `crate::discover`.
use crate::discover::resolve_repository;
/// Imports `production_registry` from `crate::kinds`.
use crate::kinds::production_registry;
/// Imports the watch service install from `crate::watch_service`.
use crate::watch_service::{
    default_unit_directory,
    install_and_report,
    watch_binary,
};
/// Imports `ClientOptions`,
/// `connect` from `monochromatic_file_enforcer::client`.
use monochromatic_file_enforcer::client::{
    ClientOptions,
    connect,
};
/// Imports `ConfigScope` from `monochromatic_file_enforcer::config_decode`.
use monochromatic_file_enforcer::config_decode::ConfigScope;
/// Imports `Diagnostic` from `monochromatic_file_enforcer::diagnostic`.
use monochromatic_file_enforcer::diagnostic::Diagnostic;
/// Imports `Endpoint`,
/// `default_user_config_path`,
/// `repository_endpoint`,
/// `user_endpoint` from `monochromatic_file_enforcer::endpoint`.
use monochromatic_file_enforcer::endpoint::{
    Endpoint,
    default_user_config_path,
    repository_endpoint,
    user_endpoint,
};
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
/// Imports `ServerOptions`,
/// `serve` from `monochromatic_file_enforcer::server`.
use monochromatic_file_enforcer::server::{
    ServerOptions,
    serve,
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
///  The idle seconds a server this client starts gets when nothing overrides them.
/// Why:
///  The README documents this default,
/// and the malformed-value diagnostic quotes it,
/// so both read the same value.
pub const DEFAULT_IDLE_SECONDS: u64 = 120;

/// What:
///  The environment variable that overrides the idle seconds of servers this client starts.
/// Why:
///  Containers and CI need a short,
/// deterministic shutdown,
/// and a variable reaches every client without a flag on each command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const IDLE_SECONDS_VARIABLE = 'FILE_ENFORCER_IDLE_SECONDS';
/// ```
pub const IDLE_SECONDS_VARIABLE: &str = "FILE_ENFORCER_IDLE_SECONDS";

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
fn usage_failure(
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
fn request(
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
fn run_params(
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
fn absolute_path(path: &Path) -> Result<PathBuf, Diagnostic> {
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
fn absolute_path_against(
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

/// What:
///  Run the chosen command and return its exit code.
/// Why:
///  Config discovery failures are usage errors (exit 2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dispatch(cli: Cli, sink: EventSink): Promise<number>
/// ```
pub fn dispatch(
    cli: &Cli,
    sink: &mut dyn EventSink,
) -> i32 {
    match &cli.command {
        Command::Serve {
            root,
            socket,
            idle_seconds,
            user,
        } => return run_server(root, socket, *idle_seconds, *user, sink),
        Command::User(subcommand) => return dispatch_user(cli, subcommand, sink),
        _ => {}
    }
    let (root, config_path) = match resolve_repository(&cli.config) {
        Ok(pair) => pair,
        Err(error) => return usage_failure(sink, &error),
    };
    if let Command::WatchService(subcommand) = &cli.command {
        return dispatch_watch_service(&root, subcommand, sink);
    }
    let endpoint = match repository_endpoint(&root) {
        Ok(endpoint) => endpoint,
        Err(error) => return usage_failure(sink, &error),
    };
    match &cli.command {
        Command::Write {
            outputs,
        } => {
            let extra = [("outputs", Value::from(outputs.scope().name()))];
            return request(
                &endpoint,
                false,
                "run",
                run_params("write", &config_path, &extra),
                sink,
            );
        }
        Command::Check {
            expected_dir,
            outputs,
        } => {
            let mut extra: Vec<(&str, Value)> =
                vec![("outputs", Value::from(outputs.scope().name()))];
            if let Some(dir) = expected_dir {
                let resolved = match absolute_path(dir) {
                    Ok(resolved) => resolved,
                    Err(error) => return usage_failure(sink, &error),
                };
                extra.push((
                    "expectedDir",
                    Value::from(resolved.display().to_string()),
                ));
            }
            return request(
                &endpoint,
                false,
                "run",
                run_params("check", &config_path, &extra),
                sink,
            );
        }
        Command::Explain {
            path,
        } => {
            let extra = [("path", Value::from(path.as_str()))];
            return request(
                &endpoint,
                false,
                "run",
                run_params("explain", &config_path, &extra),
                sink,
            );
        }
        Command::Watch => {
            return request(
                &endpoint,
                false,
                "watch",
                run_params("write", &config_path, &[]),
                sink,
            );
        }
        _ => return EXIT_USAGE,
    }
}

/// What:
///  Run a `watch-service` subcommand for the repository the config names.
/// Why:
///  The service unit names that repository and the checkout's installed executable;
/// building no server endpoint keeps the install from touching the runtime directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatchWatchService(repository: string, command: WatchServiceCommand, sink: EventSink): number
/// ```
fn dispatch_watch_service(
    repository: &Path,
    subcommand: &WatchServiceCommand,
    sink: &mut dyn EventSink,
) -> i32 {
    match subcommand {
        WatchServiceCommand::Install {
            no_enable,
            unit_directory,
            binary,
        } => {
            let units = match unit_directory {
                Some(chosen) => match absolute_path(chosen) {
                    Ok(resolved) => resolved,
                    Err(error) => return usage_failure(sink, &error),
                },
                None => default_unit_directory(),
            };
            let executable = match binary {
                Some(chosen) => match absolute_path(chosen) {
                    Ok(resolved) => resolved,
                    Err(error) => return usage_failure(sink, &error),
                },
                None => watch_binary(repository),
            };
            return install_and_report(
                repository,
                &executable,
                &units,
                !*no_enable,
                sink,
            );
        }
    }
}

/// What:
///  Run a `user` subcommand against the per-user server.
/// Why:
///  The per-user config lives outside any worktree and has its own server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dispatchUser(cli: Cli, command: UserCommand, sink: EventSink): Promise<number>
/// ```
fn dispatch_user(
    cli: &Cli,
    subcommand: &UserCommand,
    sink: &mut dyn EventSink,
) -> i32 {
    let config_path = match &cli.user_config {
        Some(configured) => match absolute_path(configured) {
            Ok(resolved) => resolved,
            Err(error) => return usage_failure(sink, &error),
        },
        None => match default_user_config_path() {
            Ok(path) => path,
            Err(error) => return usage_failure(sink, &error),
        },
    };
    let endpoint = match user_endpoint(&config_path) {
        Ok(endpoint) => endpoint,
        Err(error) => return usage_failure(sink, &error),
    };
    let mode = match subcommand {
        UserCommand::Write => "write",
        UserCommand::Check => "check",
    };
    return request(
        &endpoint,
        true,
        "run",
        run_params(mode, &config_path, &[]),
        sink,
    );
}

/// What:
///  Run the server until it stops;
/// the hidden `serve` command.
/// Why:
///  Started detached by the first client;
/// any failure to start is an `error` event on a stream nobody reads,
/// so the client sees it as the server exiting before it listens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runServer(root: string, socket: string, idleSeconds: number, user: boolean): Promise<number>
/// ```
fn run_server(
    root: &Path,
    socket: &Path,
    idle_seconds: u64,
    user: bool,
    sink: &mut dyn EventSink,
) -> i32 {
    let scope = if user {
        ConfigScope::User
    } else {
        ConfigScope::Repository
    };
    let options = ServerOptions {
        root: root.to_path_buf(),
        scope,
        socket: socket.to_path_buf(),
        idle: Duration::from_secs(idle_seconds),
    };
    match serve(&options, production_registry()) {
        Ok(()) => return 0,
        Err(error) => return usage_failure(sink, &error),
    }
}

/// Tests for the path resolution the client sends to its server.
#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;

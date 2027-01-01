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
/// `UserCommand`,
/// `WatchServiceCommand` from `crate::args`.
use crate::args::{
    Cli,
    Command,
    UserCommand,
    WatchServiceCommand,
};
/// Imports the client helpers from `crate::commands_client`.
use crate::commands_client::{
    absolute_path,
    request,
    run_params,
    usage_failure,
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
/// Imports `ConfigScope` from `monochromatic_file_enforcer::config_decode`.
use monochromatic_file_enforcer::config_decode::ConfigScope;
/// Imports `default_user_config_path`,
/// `repository_endpoint`,
/// `user_endpoint` from `monochromatic_file_enforcer::endpoint`.
use monochromatic_file_enforcer::endpoint::{
    default_user_config_path,
    repository_endpoint,
    user_endpoint,
};
/// Imports `EventSink` from `monochromatic_file_enforcer::event`.
use monochromatic_file_enforcer::event::EventSink;
/// Imports `EXIT_USAGE` from `monochromatic_file_enforcer::run`.
use monochromatic_file_enforcer::run::EXIT_USAGE;
/// Imports `ServerOptions`,
/// `serve` from `monochromatic_file_enforcer::server`.
use monochromatic_file_enforcer::server::{
    ServerOptions,
    serve,
};
/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `Path` from `std::path`.
use std::path::Path;
/// Imports `Duration` from `std::time`.
use std::time::Duration;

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
                extra.push(("expectedDir", Value::from(resolved.display().to_string())));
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
        Command::Outputs => {
            return request(
                &endpoint,
                false,
                "run",
                run_params("outputs", &config_path, &[]),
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
            return install_and_report(repository, &executable, &units, !*no_enable, sink);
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

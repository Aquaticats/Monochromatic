//! Agent wall.
//! Session identity feeds routing,
//! routing creates deliveries,
//! and host adapters claim them.
//! The service serializes changes and owns the journal follower.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `command` holds the command grammar and the wire request and response types.
/// Why:
///     The `aw` binary parses options through `command` and sends the resulting `Action` values to the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as command from './command.rs';
/// ```
mod command;
/// What:
///     `delivery` owns queued notices and the per-host wake signals that try to hand them to adapters.
/// Why:
///     The service module calls it when a post targets a session or when a hook claims pending notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as delivery from './delivery.rs';
/// ```
mod delivery;
/// What:
///     `history` reads inbox pages and delivery status and removes old posts.
/// Why:
///     The `read` command plus the `status` and `clear` commands are dispatched there through the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as history from './history.rs';
/// ```
mod history;
/// What:
///     `hooks` turns one native host hook event into session registration or claimed wall notices.
/// Why:
///     Host adapters invoke `aw hook` and this module builds the JSON or wake response the host expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hooks from './hooks.rs';
/// ```
mod hooks;
/// What:
///     `journal` stores selected systemd journal rules and turns matching log lines into wall posts.
/// Why:
///     The service owns its follower and the `aw journal` commands are handled there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as journal from './journal.rs';
/// ```
mod journal;
/// What:
///     `service` is the local socket server that starts on demand and dispatches one request at a time.
/// Why:
///     The binary either runs as that server or asks it for a response through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as service from './service.rs';
/// ```
mod service;
/// What:
///     `sessions` stores live agent identities and checks that a session process is still the same run.
/// Why:
///     Routing and hook handling need to recognize the caller and retire sessions whose process died.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sessions from './sessions.rs';
/// ```
mod sessions;
/// What:
///     `speed_tests` times the reads on the hot path at two data sizes and counts one page's SQLite statements.
/// Why:
///     The growth and count checks live in a sidecar file compiled only by tests on Unix,
///     where the shared clock exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './speed.unit.test.ts';
/// ```
#[cfg(all(test, unix))]
#[path = "speed_tests.rs"]
mod speed_tests;
/// What:
///     `store` creates posts and routes their deliveries in SQLite.
/// Why:
///     The service initializes the schema there and calls it for `send` and `notify`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as store from './store.rs';
/// ```
mod store;

/// Import the application error result and context helper.
/// What:
///     `anyhow` is the common application error library for Rust.
///     It turns concrete errors into one `anyhow::Error` that can carry a chain of context messages.
///     `Result` is its alias for `Result<T, anyhow::Error>`.
///     The sibling of `Result` is `std::result::Result<T, E>` which requires one concrete error type.
///     `Context` is a trait adding `.context(...)` to fallible values so a call site explains what failed.
/// Why:
///     `run` returns a `Result` and adds context when acknowledging a notice fails.
///     That context lets `main` print a step-specific diagnostic instead of hiding the failing action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an exception propagates with its cause chain:
/// try { await acknowledge(); } catch (cause) { throw new Error('Acknowledging the wall notice', { cause }); }
/// ```
use anyhow::{
    Context,
    Result,
};
/// What:
///     `Action` is the parsed command the user asked for.
///     `Response` is the service reply carrying output text and exit-control flags.
/// Why:
///     `run` checks for `Action::Serve` and then unpacks `Response` fields to print and choose an exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Response } from './command.rs';
/// ```
use command::{
    Action,
    Response,
};
/// Import the standard stream handles and process exit status type.
/// What:
///     `std` is Rust's standard library.
///     `io` holds the standard input and output handles and stream types.
///     `Write` is the trait that gives a stream methods such as `flush`.
///     The sibling of `Write` is `Read` for streams read from.
///     `ExitCode` is a portable process exit status returned from `main`.
///     The sibling of `ExitCode` is `std::process::exit` which terminates immediately and skips destructors.
/// Why:
///     `run` writes command output to stdout and warnings to stderr and then returns success or failure as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// process.stdout.write(out + '\n');
/// process.exitCode = 2;
/// ```
use std::{
    io::{
        self,
        Write,
    },
    process::ExitCode,
};

/// What:
///     `run` executes one `aw` invocation after argument parsing.
///     It reads the private state and runtime paths and starts the server for `Action::Serve`.
///     For other actions it sends a request and prints `out` to stdout and `warning` to stderr.
///     It acknowledges delivered hook notices after printing and returns exit code 2 when `wake` is set.
///     `Result` here is `anyhow`'s result alias carrying any error plus human context.
///     The siblings of `Result` are `Option` for a possibly absent value and direct return values without failure.
///     `ExitCode` chooses the process status without calling `std::process::exit` in the middle of the body.
/// Why:
///     Separating this fallible work from `main` lets the same function be wrapped by one place that prints errors.
///     The order matters because a host must receive the notice text first.
///     Only then does its acknowledgement reach the wall store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(): number {
///   const action = command.parse();
///   const paths = service.privatePaths();
///   if (action.kind === 'Serve') { service.serve(paths); return 0; }
///   const response = service.request(paths, action);
///   if (response.out !== '') writeStdout(response.out + '\n');
///   if (response.warning !== '') writeStderr(response.warning + '\n');
///   if (response.ack) service.request(paths, { kind: 'Ack', ...response.ack });
///   if (response.wake) return 2;
///   if (response.failed) return 1;
///   return 0;
/// }
/// ```
fn run() -> Result<ExitCode> {
    let action = command::parse()?;
    let paths = service::Paths::private()?;
    if matches!(action, Action::Serve) {
        service::serve(&paths)?;
        return Ok(ExitCode::SUCCESS);
    }
    let Response {
        out,
        warning,
        failed,
        wake,
        ack,
        ..
    } = service::request(&paths, action)?;
    if !out.is_empty() {
        let mut stdout = io::stdout().lock();
        writeln!(stdout, "{out}")?;
        stdout.flush()?;
    }
    if !warning.is_empty() {
        writeln!(io::stderr().lock(), "{warning}")?;
    }
    if let Some((agent, id, posts)) = ack {
        // ACK only after handing the reference to the host's output channel.
        service::request(
            &paths,
            Action::Ack {
                agent,
                id,
                posts,
            },
        )
        .context("Acknowledging the wall notice")?;
    }
    if wake {
        // Claude's asyncRewake contract is exit 2 with a fixed reference on stderr.
        return Ok(ExitCode::from(2));
    }
    if failed {
        return Ok(ExitCode::FAILURE);
    }
    return Ok(ExitCode::SUCCESS);
}

/// What:
///     `main` is the process entry point the operating system calls.
///     It runs `run` and returns the chosen `ExitCode`.
///     When `run` fails it prints `aw: ` plus the full error chain to stderr and returns failure.
/// Why:
///     The process must turn an uncaught error into a readable diagnostic and a nonzero status.
///     The wrapper leaves `run` free of error-printing so its steps can propagate context instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number {
///   try { return run(); }
///   catch (error) { process.stderr.write(`aw: ${error}\n`); return 1; }
/// }
/// ```
fn main() -> ExitCode {
    match run() {
        Ok(code) => return code,
        Err(error) => {
            eprintln!("aw: {error:#}");
            return ExitCode::FAILURE;
        }
    }
}

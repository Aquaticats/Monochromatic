//! Account-local transport.
//! The socket and database have private parent directories.
//! The server holds the lock for its lifetime so a losing starter cannot unlink a live socket.
/// The command records the transport carries and the session cleanup it checks.
/// What:
///     `Action` is the parsed `aw` subcommand,
///     `Caller` is the client process snapshot,
///     `Request` is the JSON envelope sent to the service,
///     `Response` is the reply,
/// message and flags it sends back,
///     and `sessions` is the crate's own roster module whose `prune` detects gone clients.
/// Why:
///     The client builds a `Request` from the action and caller,
///     the service reads one and answers with a `Response`,
///     and `idle_exit` uses `sessions::prune` to know whether any client is still connected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Caller, Request, Response } from './command.ts';
/// import * as sessions from './sessions.ts';
/// ```
use crate::{
    command::{
        Action,
        Caller,
        Request,
        Response,
    },
    sessions,
};
/// The error type and helpers the client transport uses.
/// What:
///     `Result<T>` is `anyhow::Result`,
///     `Context` adds a readable sentence to a failed socket or process step,
///     and `ensure!(condition, message)` refuses a directory that is not the user's private one.
/// Why:
///     Starting the service,
/// reaching its socket and validating its folders all fail with one error type,
///     and the CLI prints the sentence with its cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use anyhow::{
    Context,
    Result,
    ensure,
};
/// The database connection type the idle check takes.
/// What:
///     `rusqlite::Connection` is one open SQLite database handle.
/// Why:
///     `idle_exit` receives the service's connection to prune dead session rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// type Connection = Database.Database;
/// ```
use rusqlite::Connection;
/// The standard library pieces the client transport uses.
/// What:
///     `env` reads `HOME`,
/// `AW_STATE_DIR`,
/// `AW_RUNTIME_DIR` and `XDG_*` for the folders,
///     and the provider variables kept for the spawned service.
///     `fs` inspects the folder metadata,
///     and `DirBuilder` with its Unix `DirBuilderExt` creates a private directory with mode 0700,
///     whose `MetadataExt` reports owner and permission bits.
///     `BufRead` and `BufReader` read one reply line and `Write` writes the request line.
///     `UnixStream` is the local socket connection,
///     `CommandExt` puts the spawned service in its own process group,
///     and `Path` and `PathBuf` are borrowed and owned filesystem paths.
///     `Command` starts the service and `Stdio` connects its standard streams.
///     `thread` sleeps between connection retries,
///     and `Duration` and `Instant` measure the retry window and idle period.
/// Why:
///     Every `aw` command talks to its account's service over a Unix socket,
///     starting it on first use in a private folder with no inherited pipes or secrets,
///     and a failed connect must retry only up to the hook timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, mkdirSync, statSync } from 'node:fs';
/// import { spawn } from 'node:child_process';
/// import { createConnection } from 'node:net';
/// import { performance } from 'node:perf_hooks';
/// // Paths are strings and durations are milliseconds.
/// ```
use std::{
    env,
    fs::{
        self,
        DirBuilder,
        OpenOptions,
    },
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::{
        fs::{
            DirBuilderExt,
            MetadataExt,
        },
        net::UnixStream,
        process::CommandExt,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    thread,
    time::{
        Duration,
        Instant,
    },
};

/// What:
///     The request router split out of this file to keep it under the line limit.
/// Why:
///     It turns every decoded `Action` into rows and reply text,
///     and the serve loop calls it after pruning sessions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { dispatch } from './dispatch.ts';
/// ```
#[path = "dispatch.rs"]
mod dispatch;
/// What:
///     The serve loop split out of this file to keep it under the line limit.
/// Why:
///     It owns the lock,
///     socket,
///     database and tick loop,
///     and calls the transport helpers of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { serve } from './serve.ts';
/// ```
#[path = "serve.rs"]
mod serve;
/// What:
///     Re-exports the serve loop under `service::serve` for `main.rs`.
/// Why:
///     `main` only calls `service::Paths`,
///     `service::request` and `service::serve`,
///     and keeping the re-export means moving the loop changed no line in `main.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { serve } from './serve.ts';
/// ```
pub use serve::serve;

/// What:
///     How long the service stays alive with no registered client connected:
///     three hours,
///     from the owner decision in `doc/decision/agent-wall.md`.
///     `Duration` is a span of time,
///     not `Instant` (a moment) or a bare number of seconds.
/// Why:
///     Only client activity resets this clock,
///     so a quiet session keeping its registration in the hook window does not hold
///     the service forever,
///     while a period of no work ends the resident process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDLE = 3 * 60 * 60 * 1000; // milliseconds
/// ```
const IDLE: Duration = Duration::from_secs(3 * 60 * 60);
/// What:
///     The longest one client connection attempt may wait:
///     thirty seconds,
///     matching Claude `UserPromptSubmit`'s documented default hook timeout.
/// Why:
///     A hook blocks on `aw`,
///     so the socket read and write waits and the service start retries must end before
///     the host gives up on the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_WINDOW = 30_000; // milliseconds
/// ```
const HOOK_WINDOW: Duration = Duration::from_secs(30);
/// What:
///     How often the service runs session cleanup,
///     the journal follower and notice delivery:
///     one second.
/// Why:
///     Expired sessions and queued notices must be noticed even when no client is connected,
///     while a one second tick keeps the idle resident process nearly asleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TICK = 1_000; // milliseconds
/// ```
const TICK: Duration = Duration::from_secs(1);

/// What:
///     The three places one account's wall works in:
///     its persistent state folder,
///     its runtime folder and its Unix socket path.
/// Why:
///     Every client derives the same paths from the environment,
///     so a CLI command finds the socket and database of its account's service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Paths = { state: string; runtime: string; socket: string };
/// ```
pub struct Paths {
    /// What:
    ///     The persistent folder holding `wall.sqlite` and `service.log`,
    ///     an owned `PathBuf` rather than a borrowed `&Path`
    ///     because the value is kept for the whole client or service lifetime.
    /// Why:
    ///     The database and the service's log survive across runs and are passed to the
    ///     spawned service as `AW_STATE_DIR`.
    state: PathBuf,
    /// What:
    ///     The folder holding the socket `aw.sock` and the per-run signal files,
    ///     an owned `PathBuf` for the same lifetime reason.
    /// Why:
    ///     It is usually under `XDG_RUNTIME_DIR` or the state folder,
    ///     and hooks report signal files under it as watched paths.
    runtime: PathBuf,
    /// What:
    ///     The Unix socket path `runtime/aw.sock` where clients reach the service,
    ///     an owned `PathBuf` that is derived once from the runtime folder.
    /// Why:
    ///     `connect`,
    ///     `exchange` and the serve loop all bind or dial this one address.
    socket: PathBuf,
}

/// What:
///     Creates the folder at `path` if needed with mode 0700
///     and refuses it unless it is a real directory owned by this user with no
///     group or other permission bits.
/// Why:
///     The state folder holds agent messages and the runtime folder holds sockets and
///     signal files,
///     so another account must neither read them nor replace a folder with a symlink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function privateDir(path: string): void {
///   if (!isAbsolute(path)) throw new Error(`Use an absolute path for ${path}`);
///   mkdirSync(path, { recursive: true, mode: 0o700 });
///   const meta = lstatSync(path);
///   if (!meta.isDirectory() || meta.uid !== process.getuid() || (meta.mode & 0o077) !== 0)
///     throw new Error(`${path} must be your own private directory (mode 0700)`);
/// }
/// ```
fn private_dir(path: &Path) -> Result<()> {
    ensure!(
        path.is_absolute(),
        "Use an absolute path for {}",
        path.display()
    );
    DirBuilder::new().recursive(true).mode(0o700).create(path)?;
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_dir()
            && meta.uid() == fs::metadata("/proc/self")?.uid()
            && meta.mode() & 0o077 == 0,
        "{} must be your own private directory (mode 0700)",
        path.display()
    );
    return Ok(());
}

/// What:
///     The constructors and derived locations of `Paths`.
/// Why:
///     A client derives the account's folders from the environment once,
///     and the service asks the same `Paths` record for its database file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Paths { static private(): Paths; database(): string; }
/// ```
impl Paths {
    /// What:
    ///     Builds the account's `Paths` from `HOME` and the optional `AW_STATE_DIR`,
    ///     `AW_RUNTIME_DIR` and `XDG_STATE_HOME`/`XDG_RUNTIME_DIR` overrides,
    ///     creating and checking both folders as private directories.
    /// Why:
    ///     Every command and the service must agree on where this account's wall lives,
    ///     and the state and runtime folders are created on first use with owner-only access.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function private(): Paths {
    ///   const home = process.env.HOME;
    ///   const state = process.env.AW_STATE_DIR ?? path.join(process.env.XDG_STATE_HOME ?? path.join(home, '.local/state'), 'agent-wall');
    ///   const runtime = process.env.AW_RUNTIME_DIR ?? path.join(process.env.XDG_RUNTIME_DIR ?? path.join(state, 'run'), 'agent-wall');
    ///   privateDir(state); privateDir(runtime);
    ///   return { state, runtime, socket: path.join(runtime, 'aw.sock') };
    /// }
    /// ```
    pub fn private() -> Result<Self> {
        let home = PathBuf::from(env::var_os("HOME").context("Set HOME before running aw")?);
        let state = env::var_os("AW_STATE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                return env::var_os("XDG_STATE_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| return home.join(".local/state"))
                    .join("agent-wall");
            });
        let runtime = env::var_os("AW_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                return env::var_os("XDG_RUNTIME_DIR")
                    .map(PathBuf::from)
                    .map_or_else(
                        || return state.join("run"),
                        |dir| return dir.join("agent-wall"),
                    );
            });
        private_dir(&state)?;
        private_dir(&runtime)?;
        return Ok(Self {
            socket: runtime.join("aw.sock"),
            runtime,
            state,
        });
    }

    /// What:
    ///     Returns the path of the wall's SQLite file,
    ///     `wall.sqlite` inside the state folder.
    /// Why:
    ///     The serve loop opens it at start and the journal preview thread opens its own
    ///     connection to the same file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// database(): string { return path.join(this.state, 'wall.sqlite'); }
    /// ```
    fn database(&self) -> PathBuf {
        return self.state.join("wall.sqlite");
    }
}

/// What:
///     Starts this executable with the hidden `serve` subcommand as a detached process,
///     with the state folder as its working directory,
///     its standard input and output closed and its errors appended to `service.log`.
/// Why:
///     The first `aw` command of an account starts the resident service,
///     and it must not inherit the calling host's provider environment or keep
///     the caller's pipes open;
///     only the runtime,
///     state,
///     `AW_CODEX_WAKE` and locale variables pass through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(paths: Paths): void {
///   const log = openSync(path.join(paths.state, 'service.log'), 'a');
///   spawn(process.execPath, ['serve'], {
///     cwd: paths.state, detached: true, stdio: ['ignore', 'ignore', log],
///     env: { HOME, PATH, XDG_RUNTIME_DIR, XDG_STATE_HOME, AW_CODEX_WAKE, LANG,
///            AW_STATE_DIR: paths.state, AW_RUNTIME_DIR: paths.runtime },
///   }).unref();
/// }
/// ```
fn start(paths: &Paths) -> Result<()> {
    let exe = env::current_exe()?;
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths.state.join("service.log"))?;
    let mut process = Command::new(&exe);
    // Keep the calling host's provider environment and inherited pipes out of the service.
    process
        .arg("serve")
        .current_dir(&paths.state)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .env_clear()
        .env("AW_STATE_DIR", &paths.state)
        .env("AW_RUNTIME_DIR", &paths.runtime);
    for key in [
        "HOME",
        "PATH",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "AW_CODEX_WAKE",
        "LANG",
    ] {
        if let Some(value) = env::var_os(key) {
            process.env(key, value);
        }
    }
    process.spawn().context("Starting the local aw service")?;
    return Ok(());
}

/// What:
///     Connects to the service socket,
///     starting the service if nobody is listening,
///     and retries with a doubling pause from one millisecond up to `TICK`
///     until `HOOK_WINDOW` has passed.
/// Why:
///     A client that arrives before the service is ready must wait for it rather than fail,
///     and a service that never answers must return before the host's hook timeout
///     with the socket and log paths in the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connect(paths: Paths): Socket {
///   try { return connectSocket(paths.socket); } catch { start(paths); }
///   const began = performance.now(); let pause = 1;
///   while (true) {
///     try { return connectSocket(paths.socket); } catch (error) {
///       if (performance.now() - began >= HOOK_WINDOW) throw new Error(`Cannot reach ${paths.socket}. See ${paths.state}/service.log`);
///       sleep(pause); pause = Math.min(pause * 2, TICK);
///     }
///   }
/// }
/// ```
fn connect(paths: &Paths) -> Result<UnixStream> {
    if let Ok(stream) = UnixStream::connect(&paths.socket) {
        return Ok(stream);
    }
    let began = Instant::now();
    start(paths)?;
    let mut pause = Duration::from_millis(1);
    loop {
        match UnixStream::connect(&paths.socket) {
            Ok(stream) => return Ok(stream),
            Err(error) if began.elapsed() >= HOOK_WINDOW => {
                return Err(error).with_context(|| {
                    return format!(
                        "Cannot reach {}. See {}",
                        paths.socket.display(),
                        paths.state.join("service.log").display()
                    );
                });
            }
            Err(_) => {
                thread::sleep(pause);
                pause = (pause * 2).min(TICK);
            }
        }
    }
}

/// What:
///     Sends one `aw` action to the account service as this client process
///     and returns its `Response`.
/// Why:
///     Every ordinary CLI subcommand goes through this one entry point;
///     if an older service rejects the request to restart for this `aw` version,
///     the same request is replayed once because only a rejection before dispatch
///     is safe to replay,
///     never a lost reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function request(paths: Paths, action: Action): Response {
///   const request = { version: VERSION, caller: Caller.current(), action };
///   const response = exchange(paths, request);
///   if (!response.restart) return response;
///   const replacement = exchange(paths, request);
///   if (replacement.restart) throw new Error('Another version of aw is competing for this account. Use one version on PATH.');
///   return replacement;
/// }
/// ```
pub fn request(
    paths: &Paths,
    action: Action,
) -> Result<Response> {
    let request = Request {
        version: env!("CARGO_PKG_VERSION").into(),
        caller: Caller::current(),
        action,
    };
    let response = exchange(paths, &request)?;
    if !response.restart {
        return Ok(response);
    }
    // Only a rejection before dispatch permits replaying a send. Lost replies never do.
    let replacement = exchange(paths, &request)?;
    ensure!(
        !replacement.restart,
        "Another version of aw is competing for this account. Use one version on PATH."
    );
    return Ok(replacement);
}

/// What:
///     Writes one JSON request line to the service socket
///     and reads one JSON response line back within `HOOK_WINDOW`.
/// Why:
///     `request` uses this for ordinary actions,
///     while a shutdown does not start a service and answers "Service already stopped"
///     when the socket refuses or is absent;
///     a timeout or missing reply says to run `aw read` before retrying a send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exchange(paths: Paths, request: Request): Response {
///   const socket = request.action.kind === 'shutdown'
///     ? (connectSocket(paths.socket) ?? { text: 'Service already stopped' })
///     : connect(paths);
///   socket.setTimeout(HOOK_WINDOW);
///   socket.write(JSON.stringify(request) + '\n');
///   const line = readOneLine(socket); // throws 'No reply from aw. Check aw read before retrying a send'
///   return JSON.parse(line);
/// }
/// ```
fn exchange(
    paths: &Paths,
    request: &Request,
) -> Result<Response> {
    let mut socket = if matches!(request.action, Action::Shutdown) {
        match UnixStream::connect(&paths.socket) {
            Ok(s) => s,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                ) =>
            {
                return Ok(Response::text("Service already stopped".to_owned()));
            }
            Err(error) => return Err(error.into()),
        }
    } else {
        connect(paths)?
    };
    socket.set_read_timeout(Some(HOOK_WINDOW))?;
    socket.set_write_timeout(Some(HOOK_WINDOW))?;
    let mut bytes = serde_json::to_vec(request)?;
    bytes.push(b'\n');
    socket.write_all(&bytes)?;
    let mut line = String::new();
    BufReader::new(socket)
        .read_line(&mut line)
        .context("No reply from aw. Check aw read before retrying a send")?;
    let reply: Response = serde_json::from_str(&line)
        .context("No complete response. Check aw read before retrying")?;
    return Ok(reply);
}

/// What:
///     Writes one `Response` as JSON back to the client socket;
///     a failed result becomes a response whose warning is `aw: <error>` and whose
///     `failed` flag is set.
/// Why:
///     The serve loop answers every accepted connection through this function,
///     so a request error reaches the CLI as a printed warning rather than a dropped connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reply(stream: Socket, result: Result<Response>): void {
///   const value = result.ok ? result.value : { warning: `aw: ${result.error}`, failed: true, ... };
///   try { stream.write(JSON.stringify(value)); } catch (error) { console.error(`aw: sending response: ${error}`); }
/// }
/// ```
fn reply(
    mut stream: UnixStream,
    result: Result<Response>,
) {
    let value = result.unwrap_or_else(|error| {
        return Response {
            warning: format!("aw: {error:#}"),
            failed: true,
            ..Response::default()
        };
    });
    if let Err(error) = serde_json::to_writer(&mut stream, &value) {
        eprintln!("aw: sending response: {error}");
    }
}

/// What:
///     Reports whether the service should exit for idleness:
///     pruning stale sessions first,
///     resetting the idle start moment while any client remains connected,
///     and otherwise comparing `now` with the first idle moment against `IDLE`.
/// Why:
///     Hook clients use short-lived sockets,
///     while their registration keeps them connected between requests even if a model has
///     been quiet for the entire idle period;
///     the exit only happens after the full three hours with no live session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function idleExit(db: Database, runtime: string, idleSince: { value: number | null }, now: number): boolean {
///   if (prune(db, runtime)) { idleSince.value = null; return false; }
///   if (idleSince.value === null) idleSince.value = now;
///   return now - idleSince.value >= IDLE;
/// }
/// ```
fn idle_exit(
    db: &Connection,
    runtime: &Path,
    idle_since: &mut Option<Instant>,
    now: Instant,
) -> Result<bool> {
    if sessions::prune(db, runtime)? {
        *idle_since = None;
        return Ok(false);
    }
    return Ok(now.duration_since(*idle_since.get_or_insert(now)) >= IDLE);
}

/// What:
///     The unit tests of this module,
///     kept beside it in `service_tests.rs`.
/// Why:
///     They exercise the idle exit with a private helper of this module,
///     so they are compiled only in a test build and as children of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Vitest collects service.test.ts beside service.ts.
/// ```
#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;

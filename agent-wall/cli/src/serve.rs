//! What:
//!     The account-local service loop:
//!     it owns the socket and database,
//!     accepts one request per connection,
//!     and ticks delivery,
//!     journal and session cleanup while idle.
//! Why:
//!     Every `aw` command is a short-lived client process,
//!     so one resident service must serialize changes and keep the database lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serve(paths: Paths): void;
//! ```

/// The private items shared with the rest of the service module.
/// What:
///     `HOOK_WINDOW` bounds a client socket read and write wait,
///     `TICK` is the interval of cleanup and delivery work,
///     `Paths` holds the state,
/// runtime and socket locations,
///     `dispatch` routes one decoded request,
///     `idle_exit` decides whether the idle period has passed,
///     and `reply` writes a `Response` or error back to a client socket.
/// Why:
///     The loop is split into `service.rs`,
/// `serve.rs` and `dispatch.rs`,
///     and this child module may use the parent's private helpers directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOK_WINDOW, IDLE, TICK, dispatch, idleExit, reply, type Paths } from './service.ts';
/// ```
use super::{
    HOOK_WINDOW,
    Paths,
    TICK,
    dispatch::dispatch,
    idle_exit,
    reply,
};
/// The command records a request and its reply travel in.
/// What:
///     `Action` is the parsed subcommand,
///     `Request` is the JSON message read from a client socket,
///     and `Response` is the JSON reply written back to it.
/// Why:
///     The service reads one request per connection and writes one response,
///     using `Action::Shutdown` and `Action::Journal` to decide its own behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Request, Response } from './command.ts';
/// ```
use crate::command::{
    Action,
    Request,
    Response,
};
/// The tracker that wakes hosts with queued notices.
/// What:
///     `delivery::Signals` keeps Codex wake helpers in flight
///     and writes signal files or spawns helpers on each tick.
/// Why:
///     The serve loop calls `signals.tick` on every tick and after each request,
///     and drops it on shutdown so children are stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as delivery from './delivery.ts';
/// ```
use crate::delivery;
/// The selected journal entries and their follower.
/// What:
///     `journal` owns the journal rules,
///     the bookmark and the `Journal` follower that polls `journalctl` on each tick,
///     and handles `aw journal` commands.
/// Why:
///     The service owns the follower and runs preview or show journal commands
///     on a separate connection so a slow journal read does not block requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as journal from './journal.ts';
/// ```
use crate::journal;
/// The live session roster and its cleanup.
/// What:
///     `sessions` stores live sessions and `sessions::prune` removes rows whose process died,
///     reporting whether any live client is still connected.
/// Why:
///     The serve loop prunes before dispatching each request and on every tick,
///     and exits after the idle period once no client stays connected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sessions from './sessions.ts';
/// ```
use crate::sessions;
/// The database schema initializer.
/// What:
///     `store::init` creates the wall tables and index if they are missing.
/// Why:
///     A freshly started service must have the schema before serving or ticking the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as store from './store.ts';
/// ```
use crate::store;
/// The error result the service loop returns.
/// What:
///     `Result<T>` is `anyhow::Result`.
/// Why:
///     Binding the socket,
/// opening the database and dispatching a request can fail,
///     and `serve` reports the failure to `main` which prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use anyhow::Result;
/// The SQLite connection the service keeps open.
/// What:
///     `rusqlite::Connection` is one open SQLite database handle.
/// Why:
///     The service opens the wall database once,
///     initializes it and passes it to every tick and request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// type Connection = Database.Database;
/// ```
use rusqlite::Connection;
/// The standard library pieces the serve loop uses.
/// What:
///     `fs` removes the socket file on start and shutdown,
///     and `OpenOptions` opens the service lock file for appending.
///     `BufRead` and `BufReader` read one line from a client socket.
///     `UnixListener` accepts local socket connections.
///     `mpsc` passes accepted streams to the main loop,
///     with `RecvTimeoutError` telling a tick timeout from a closed channel.
///     `thread` spawns the acceptor and per-connection reader threads.
///     `Instant` records the next tick and the last client activity.
/// Why:
///     The service multiplexes many short client connections onto one loop
///     without blocking on accept or on a slow socket read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unlinkSync } from 'node:fs';
/// import { createServer } from 'node:net';
/// // Node handles the event loop and timers without a channel or threads.
/// ```
use std::{
    fs::{
        self,
        OpenOptions,
    },
    io::{
        BufRead,
        BufReader,
    },
    os::unix::net::UnixListener,
    sync::mpsc::{
        self,
        RecvTimeoutError,
    },
    thread,
    time::Instant,
};

/// What:
///     Runs the account-local service until its idle period ends or a client asks it to stop.
///     It takes the service lock,
///     opens and initializes the database,
///     binds the socket,
///     spawns an acceptor thread,
///     and handles requests until a shutdown,
///     a version restart or the idle exit.
/// Why:
///     One service per account state folder serializes all wall changes;
///     a second starter returns immediately because the lock is held,
///     and a request from another `aw` version asks the old service to stop and let it restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function serve(paths: Paths): void {
///   const lock = open(path.join(paths.state, 'service.lock'), 'a');
///   try { lock.tryLock(); } catch { return; }
///   const db = new Database(path.join(paths.state, 'wall.sqlite'));
///   store.init(db); journal.init(db);
///   // bind socket, start acceptor, loop on recvWithTimeout and tick
/// }
/// ```
pub fn serve(paths: &Paths) -> Result<()> {
    let lock = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths.state.join("service.lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let mut db = Connection::open(paths.database())?;
    store::init(&db)?;
    journal::init(&db)?;
    if paths.socket.exists() {
        fs::remove_file(&paths.socket)?;
    }
    let listener = UnixListener::bind(&paths.socket)?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for incoming in listener.incoming() {
            let stream = match incoming {
                Ok(s) => s,
                Err(error) => {
                    eprintln!("aw: accepting client: {error}");
                    break;
                }
            };
            let sender = tx.clone();
            thread::spawn(move || {
                let parsed = (|| -> Result<Request> {
                    stream.set_read_timeout(Some(HOOK_WINDOW))?;
                    stream.set_write_timeout(Some(HOOK_WINDOW))?;
                    let mut line = String::new();
                    BufReader::new(&stream).read_line(&mut line)?;
                    return Ok(serde_json::from_str(&line)?);
                })();
                match parsed {
                    Ok(message) => {
                        if sender.send((stream, message)).is_err() {
                            eprintln!("aw: service is exiting");
                        }
                    }
                    Err(error) => reply(stream, Err(error)),
                }
            });
        }
    });
    let mut signals = delivery::Signals::default();
    let mut follower = journal::Journal::default();
    let mut idle_since = Some(Instant::now());
    let mut next = Instant::now();
    loop {
        if Instant::now() >= next {
            if idle_exit(&db, &paths.runtime, &mut idle_since, Instant::now())? {
                break;
            }
            if let Err(error) = follower.tick(&mut db) {
                eprintln!("aw journal: {error:#}");
            }
            if let Err(error) = signals.tick(&db, &paths.runtime) {
                eprintln!("aw signal: {error:#}");
            }
            next = Instant::now() + TICK;
        }
        match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
            Ok((stream, message)) => {
                idle_since = Some(Instant::now());
                let shutdown = matches!(message.action, Action::Shutdown);
                if shutdown || message.version != env!("CARGO_PKG_VERSION") {
                    fs::remove_file(&paths.socket)?;
                    drop(follower);
                    drop(signals);
                    drop(db);
                    drop(lock);
                    reply(
                        stream,
                        Ok(Response {
                            restart: !shutdown,
                            ..Response::text("Stopped. Inbox retained.".to_owned())
                        }),
                    );
                    return Ok(());
                }
                if let Action::Journal {
                    args: query,
                } = &message.action
                    && matches!(query.first().map(String::as_str), Some("preview" | "show"))
                {
                    let file = paths.database();
                    thread::spawn(move || {
                        let Action::Journal {
                            args,
                        } = message.action
                        else {
                            unreachable!()
                        };
                        let result = Connection::open(file)
                            .map_err(anyhow::Error::from)
                            .and_then(|mut conn| return journal::command(&mut conn, &args))
                            .map(Response::text);
                        reply(stream, result);
                    });
                    continue;
                }
                let result = sessions::prune(&db, &paths.runtime)
                    .and_then(|_| return dispatch(paths, &mut db, message));
                if let Err(error) = signals.tick(&db, &paths.runtime) {
                    eprintln!("aw signal: {error:#}");
                }
                reply(stream, result);
            }
        }
    }
    fs::remove_file(&paths.socket)?;
    return Ok(());
}

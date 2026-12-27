//! What:
//!     Controls for the idle exit of the wall service in `service.rs`.
//! Why:
//!     The idle clock starts when the last registered client leaves or dies,
//!     and a premature exit would drop pending notices while a client is still connected.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('service idle exit', () => { ... });
//! ```

/// The private helpers and constants of the service module under test.
/// What:
///     `IDLE` is the full idle period,
///     `TICK` is one cleanup interval,
///     and `idle_exit` is the function that checks whether the period has passed.
/// Why:
///     The test calls `idle_exit` directly with made-up moments
///     instead of waiting hours for the real clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDLE, TICK, idleExit } from './service.ts';
/// ```
use super::{
    IDLE,
    TICK,
    idle_exit,
};
/// The database schema and the session records used to build the fixture.
/// What:
///     `store::init` creates the wall tables in the in-memory database,
///     while `sessions` holds `register`,
/// `Registration` and `roster` for the session rows.
/// Why:
///     `idle_exit` reads the sessions roster and prunes dead sessions,
///     so the test needs a real schema and one registered row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { init } from './store.ts';
/// import * as sessions from './sessions.ts';
/// ```
use crate::{
    sessions,
    store,
};
/// The error result of this test.
/// What:
///     `Result<T>` is `anyhow::Result`.
/// Why:
///     The match arms return early with `?` on a failed SQL statement or file read,
///     and `Result<()>` makes those failures fail the test with their cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Vitest fails the test on a thrown error.
/// ```
use anyhow::Result;
/// The in-memory wall database.
/// What:
///     `rusqlite::Connection` is one open SQLite database handle.
/// Why:
///     `Connection::open_in_memory()` gives the test a wall database
///     that vanishes when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// ```
use rusqlite::Connection;
/// The monotonic clock the test passes into `idle_exit`.
/// What:
///     `Instant` is a moment on a clock that never goes back.
/// Why:
///     The test chooses the start,
/// quiet and gone moments itself
///     instead of sleeping for real time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // number of milliseconds returned by performance.now().
/// ```
use std::time::Instant;

/// What:
///     Registers one session,
///     lets its process disappear,
///     and checks that the full idle period is counted from when pruning sees it gone
///     and from when it was connected before that.
/// Why:
///     A client that is still registered keeps the service alive past the idle period,
///     and a dead registration must start the clock at the moment it is pruned,
///     not at the original start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the last agent leaving starts the full idle period', () => { ... });
/// ```
#[test]
fn the_last_agent_leaving_starts_the_full_idle_period() -> Result<()> {
    let db = Connection::open_in_memory()?;
    store::init(&db)?;
    let runtime = tempfile::tempdir()?;
    let start = Instant::now();
    let mut idle_since = Some(start);
    sessions::register(
        &db,
        sessions::Registration {
            agent: "pi",
            id: "sleigh",
            name: None,
            pid: std::process::id(),
            wake: "file",
            endpoint: "",
        },
    )?;
    let quiet = start + IDLE;
    assert!(!idle_exit(&db, runtime.path(), &mut idle_since, quiet)?);
    // Simulate a process that disappeared without a shutdown hook.
    db.execute("UPDATE sessions SET birth='gone'", [])?;
    let gone = quiet + TICK;
    assert!(!idle_exit(&db, runtime.path(), &mut idle_since, gone)?);
    assert!(sessions::roster(&db)?.is_empty());
    assert!(!idle_exit(
        &db,
        runtime.path(),
        &mut idle_since,
        gone + IDLE - TICK
    )?);
    assert!(idle_exit(
        &db,
        runtime.path(),
        &mut idle_since,
        gone + IDLE
    )?);
    return Ok(());
}

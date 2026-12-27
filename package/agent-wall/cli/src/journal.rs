//! What:
//!     The entry point of the selected journal feature:
//!     the database tables it adds,
//!     its clock,
//!     and the `aw journal` command that dispatches to the rules,
//!     the importer and the local reader.
//! Why:
//!     The service creates these tables at start,
//!     and every `aw journal` subcommand enters through `command` here;
//!     the actual rule storage,
//!     post import and journalctl child handling live
//!     in the sibling modules so each stays small.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The journal module's index: schema, clock and command dispatcher.
//! ```

/// Import the importer's journal follower set.
/// What:
///     The `import` submodule holds `save`,
/// the single-row priority parser,
///     and `Journal`,
/// the service's map of running followers;
/// this declaration
///     makes that file part of the crate.
/// Why:
///     The service loop calls `Journal::tick`,
/// while this file only dispatches
///     CLI subcommands,
/// so the follower code lives beside the rules instead of
///     here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as importModule from './journal/import.ts';
/// ```
mod import;
/// Import the local journal reader.
/// What:
///     The `reader` submodule builds journalctl commands,
/// runs one-off page
///     reads and owns the nonblocking follower process.
/// Why:
///     `preview` and `show` are answered here by calling into that reader,
/// and
///     the service's import tick drives its followers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as reader from './journal/reader.ts';
/// ```
mod reader;
/// Import the saved journal rule model.
/// What:
///     The `rules` submodule parses unit selectors,
/// reads and resolves saved
///     rules and formats their status.
/// Why:
///     This file's `command` dispatches `add`,
/// `route`,
/// `remove` and `status`
///     through those rule functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rules from './journal/rules.ts';
/// ```
mod rules;
/// The controls of the journal feature,
/// compiled only for a test run.
/// What:
///     The `tests` submodule is the sidecar file `journal/tests.rs` holding the
///     journal's fictional-journalctl tests.
/// Why:
///     Unit tests stay out of production modules and load only under `cfg(test)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A test file loaded only by the test runner.
/// ```
#[cfg(test)]
mod tests;

/// Re-export the service's journal follower set.
/// What:
///     `pub use` exposes `import::Journal` at `journal::Journal`,
/// so callers
///     outside this module keep naming `journal::Journal` instead of the
///     internal submodule path.
/// Why:
///     The service creates and ticks `journal::Journal`,
/// and moving its code
///     into `journal/import.rs` must not change that public path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Journal } from './journal/import.ts';
/// ```
pub use import::Journal;

/// Import the wall clock source.
/// What:
///     `SystemTime` is Rust's clock reading of the current wall time,
/// and
///     `UNIX_EPOCH` is the reference point 1970-01-01T00:00:00Z it can be
///     measured from.
/// Why:
///     New journal rules record the current time in microseconds as the floor
///     of entries they will import.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` returns milliseconds since the Unix epoch.
/// ```
use std::time::SystemTime;
/// Import the Unix epoch reference point.
/// What:
///     `UNIX_EPOCH` is the `SystemTime` value for 1970-01-01T00:00:00Z.
/// Why:
///     Subtracting it from the current time gives microseconds since 1970 for
///     the `since_us` column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the number 0 milliseconds for 1970-01-01T00:00:00Z.
/// ```
use std::time::UNIX_EPOCH;

/// Import the error-context helper.
/// What:
///     `Context` is the `anyhow` trait whose `context` method adds a plain
///     message to an error from a lower call.
/// Why:
///     `command` must explain a missing or non-numeric post ID when `show` is
///     given one,
/// instead of exposing a bare parse error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `throw new Error(message, { cause: error })`.
/// ```
use anyhow::Context;
/// Import the success-or-error return type.
/// What:
///     `Result<T>` is `anyhow::Result<T>`,
/// either a `T` or an `anyhow::Error`.
/// Why:
///     `init`,
/// `now_us` and `command` report failures through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a function returns `T` or throws.
/// ```
use anyhow::Result;
/// Import the early-error macro.
/// What:
///     `bail!(message)` returns a fresh error from the current function,
/// like
///     `throw new Error(message)`.
/// Why:
///     Unknown journal subcommands and malformed `route` targets must stop the
///     command with a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `throw new Error(message);`.
/// ```
use anyhow::bail;
/// Import the condition-check macro.
/// What:
///     `ensure!(condition, message)` returns an error when the condition is
///     false,
/// like `if (!condition) throw new Error(message)`.
/// Why:
///     `add` refuses a duplicate rule and `route` refuses a target that is not
///     a valid `@family` or `@name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `if (!condition) throw new Error(message);`.
/// ```
use anyhow::ensure;
/// Import the parsed unit selector type.
/// What:
///     `Unit` is one exact systemd service and whether it belongs to the user
///     or system manager.
/// Why:
///     `show` builds a `Unit` from the rule's stored `unit` and `user_unit`
///     columns before reading the original journal entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Unit } from './journal/rules.ts';
/// ```
use rules::Unit;
/// Import the rule resolver.
/// What:
///     `resolve` finds the one saved journal rule named by a short or exact
///     unit selector.
/// Why:
///     `route`,
/// `remove` and the tests need one rule from that selector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from './journal/rules.ts';
/// ```
use rules::resolve;
/// Import the rule argument parser.
/// What:
///     `selection` parses one unit selector and one `--priority=LEVEL` argument
///     into a `Unit` and a priority index.
/// Why:
///     `add` and `preview` share the same argument validation through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selection } from './journal/rules.ts';
/// ```
use rules::selection;
/// Import the rule status formatter.
/// What:
///     `status` formats every saved journal rule as the lines `aw journal
///     status` prints.
/// Why:
///     `command` returns that text after status,
/// add,
/// route and remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { status } from './journal/rules.ts';
/// ```
use rules::status;
/// Import the SQLite connection type.
/// What:
///     `Connection` is `rusqlite`'s open handle to the wall's SQLite database;
///     `rusqlite` is the crate wrapping SQLite for Rust.
/// Why:
///     `init` creates the journal tables and `command` reads and changes rules
///     through this handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `better-sqlite3`'s `Database` handle.
/// ```
use rusqlite::Connection;
/// Import the optional-query-row helper.
/// What:
///     `OptionalExtension` adds `.optional()` to a query result,
/// turning a
///     missing row into `None` instead of an error.
/// Why:
///     `aw journal show` must distinguish "no journal entry for that post ID"
///     from a database error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `better-sqlite3`'s `get()` returns `undefined` when no row matches.
/// ```
use rusqlite::OptionalExtension;
/// Import the SQL-parameter helper.
/// What:
///     `params!` packs several Rust values into the positional `?` bindings of
///     one SQL statement.
/// Why:
///     `add`,
/// `route` and `show` bind names,
/// booleans,
/// priority numbers and
///     post IDs without building SQL text from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stmt.run(value1, value2, ...)`.
/// ```
use rusqlite::params;

/// What:
///     Creates the journal feature's two SQLite tables when they do not exist:
///     `journal_sources` for saved rules and their cursor state,
///     and
///     `journal_lookup` mapping each saved post to the unit and cursor it came
///     from so the same entry is not posted twice.
/// Why:
///     The service calls this at startup beside `store::init`,
///     and every rule
///     or import operation assumes those tables are present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function init(db: Database): void {
///   db.exec(`CREATE TABLE IF NOT EXISTS journal_sources (...); CREATE TABLE IF NOT EXISTS journal_lookup (...);`);
/// }
/// ```
pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS journal_sources (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            unit TEXT NOT NULL, user_unit INTEGER NOT NULL,
            priority INTEGER NOT NULL, targets TEXT NOT NULL DEFAULT '[]',
            since_us INTEGER NOT NULL, cursor TEXT, gap INTEGER NOT NULL DEFAULT 0,
            problem TEXT, UNIQUE(unit, user_unit)
        );
        CREATE TABLE IF NOT EXISTS journal_lookup (
            post INTEGER PRIMARY KEY REFERENCES posts(id) ON DELETE CASCADE,
            unit TEXT NOT NULL, user_unit INTEGER NOT NULL, cursor TEXT NOT NULL,
            UNIQUE(unit, user_unit, cursor)
        );",
    )?;
    return Ok(());
}

/// What:
///     Reads the current Unix time in microseconds.
///     `i64` matches the signed 64-bit integer SQLite stores in `since_us` and
///     the type journalctl timestamps are parsed into;
///     `u64` would need a cast
///     before comparing with a stored timestamp.
/// Why:
///     A new rule starts importing from the moment it is added,
///     and a new
///     follower marks that moment as `live_since` so older entries stay quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowUs(): number { return Date.now() * 1000; }
/// ```
fn now_us() -> Result<i64> {
    return Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_micros()
        .try_into()?);
}

/// What:
///     Runs one `aw journal` subcommand from its raw arguments:
///     no arguments or `status` prints rules,
///     `preview` runs a one-off journalctl page,
///     `add` creates a rule from now,
///     `route` replaces a rule's targets,
///     `remove` deletes a rule,
///     and `show POST_ID` reads the original entry for a saved journal post.
/// Why:
///     The service dispatches every `Action::Journal` through this one entry
///     point,
///     and preview/show run on a separate connection in a worker thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function command(db: Database, args: string[]): string
/// ```
pub fn command(
    db: &mut Connection,
    args: &[String],
) -> Result<String> {
    return match args {
        [] => status(db),
        [verb] if verb == "status" => status(db),
        [verb, rest @ ..] if verb == "add" || verb == "preview" => {
            let (unit, priority) = selection(rest)?;
            if verb == "preview" {
                return reader::preview(&unit, priority);
            }
            let inserted = db.execute(
                "INSERT INTO journal_sources(unit,user_unit,priority,since_us) VALUES(?,?,?,?)
                 ON CONFLICT(unit,user_unit) DO NOTHING",
                params![unit.name, unit.user, i64::try_from(priority)?, now_us()?],
            )?;
            ensure!(
                inserted == 1,
                "Already watching {}. Remove the rule before replacing it",
                unit.selector()
            );
            status(db)
        }
        [verb, selector, targets @ ..] if verb == "route" => {
            let source = resolve(db, selector)?;
            for target in targets {
                ensure!(
                    target.starts_with('@')
                        && target.len() > 1
                        && target != "@everyone"
                        && !target.contains([' ', '\n', '\r', '\t']),
                    "A journal route needs a family or a session prefixed with @"
                );
            }
            db.execute(
                "UPDATE journal_sources SET targets=? WHERE id=?",
                params![serde_json::to_string(targets)?, source.id],
            )?;
            status(db)
        }
        [verb, selector] if verb == "remove" => {
            let source = resolve(db, selector)?;
            db.execute("DELETE FROM journal_sources WHERE id=?", [source.id])?;
            status(db)
        }
        [verb, id] if verb == "show" => {
            let (unit, cursor) = db
                .query_row(
                    "SELECT unit,user_unit,cursor FROM journal_lookup WHERE post=?",
                    [id.parse::<i64>().context("Use a journal post ID")?],
                    |row| {
                        return Ok((
                            Unit {
                                name: row.get(0)?,
                                user: row.get(1)?,
                            },
                            row.get::<_, String>(2)?,
                        ));
                    },
                )
                .optional()?
                .context("No journal entry for that post ID")?;
            reader::show(&unit, &cursor)
        }
        _ => bail!("Use aw journal status, preview, add, route, remove or show"),
    };
}

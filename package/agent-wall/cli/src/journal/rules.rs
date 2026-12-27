//! What:
//!     The saved journal source rules:
//!     which systemd units are watched,
//!     at which syslog priority,
//!     and which session targets each matching entry is routed to.
//! Why:
//!     `aw journal` stores one rule per unit in SQLite,
//!     and the service reads the same rows on every tick to know what to follow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A module of rule parsing, database reads and status formatting.
//! ```

/// Import the query mode that decides how a follower starts journalctl.
/// What:
///     `Query` is the enum from the sibling `reader` module with the three
///     journalctl modes:
/// `Check` verifies a saved cursor,
/// `Recover` starts
///     again after a gap and `Follow` follows live entries.
/// Why:
///     `Source::resume` returns `Follow` when the cursor is still valid and
///     `Recover` when the saved history cannot be continued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Query } from './reader.ts';
/// ```
use super::reader::Query;
/// Import the four ways this file reports a failure or a missing value.
/// What:
///     `anyhow` is the error-handling crate this crate uses for every fallible
///     operation;
/// it replaces `throw` with a returned `Result` value.
///     `Context` attaches a plain message to an error from a lower call.
///     `Result` is the success-or-error return type,
/// with `anyhow::Error`
///     already in its error slot.
///     `bail!` returns a fresh error early from the current function.
///     `ensure!` returns an error when a condition is false,
/// like an `if (!x) throw`.
/// Why:
///     Rule parsing and database reads must tell the person which unit or
///     priority was refused and why,
/// without every helper defining its own
///     error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // `throw new Error(...)`, `if (!condition) throw new Error(...)`,
/// // and every function returns `T` or throws.
/// ```
use anyhow::Context;
/// Import the success-or-error return type.
/// What:
///     `Result<T>` here is `anyhow::Result<T>`,
/// which means either a `T` or an
///     `anyhow::Error`.
/// Why:
///     Every rule function returns this one result type so callers can use `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a function returns `T` or throws.
/// ```
use anyhow::Result;
/// Import the early-error macro.
/// What:
///     `bail!(message)` stops the current function and returns the formatted
///     message as an error;
/// the macro writes `return Err(...)`.
/// Why:
///     Refused rule arguments have several different messages and need no
///     shared error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `throw new Error(message);`.
/// ```
use anyhow::bail;
/// Import the condition-check macro.
/// What:
///     `ensure!(condition, message)` continues when the condition holds and
///     otherwise stops the function with the error message.
/// Why:
///     Several rule checks must reject a value while naming what was wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `if (!condition) throw new Error(message);`.
/// ```
use anyhow::ensure;
/// Import the SQLite connection type.
/// What:
///     `Connection` is `rusqlite`'s open handle to one SQLite database file;
///     `rusqlite` is the crate that wraps the SQLite C library for Rust.
/// Why:
///     Rules are read and changed in the wall's SQLite database through this
///     handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `better-sqlite3`'s `Database` handle.
/// ```
use rusqlite::Connection;
/// Import the JSON value type.
/// What:
///     `Value` is `serde_json`'s in-memory JSON tree:
/// string,
/// number,
/// array,
///     object,
/// boolean or null.
/// Why:
///     `Unit::matches` reads the unit name out of one journalctl JSON row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse(...)` produces this `any`-like JSON value.
/// ```
use serde_json::Value;

// syslog priorities run from the most to the least urgent.
/// What:
///     The syslog priority names in journalctl's numeric order:
///     zero is `emerg`,
///     seven is `debug`.
///     `&'static str` is a borrowed slice pointing at literal text built into
///     the binary;
///     a `String` would own a copy this fixed table never changes.
///     The sibling `&[&str]` is the fixed-length slice this file indexes.
/// Why:
///     `--priority=err` is parsed into an index of this table and printed back
///     from the same index,
///     so the accepted words and the stored numbers
///     cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEVELS: readonly string[] = ['emerg', 'alert', 'crit', 'err', 'warning', 'notice', 'info', 'debug'];
/// ```
pub(super) const LEVELS: &[&str] = &[
    "emerg", "alert", "crit", "err", "warning", "notice", "info", "debug",
];
/// What:
///     How many microseconds make one second.
///     `i64` is a signed 64-bit integer,
///     the width SQLite stores as INTEGER
///     and the width `__REALTIME_TIMESTAMP` parses into;
///     `u64` would need a
///     conversion before dividing a signed journal timestamp.
/// Why:
///     journalctl prints timestamps in microseconds,
///     while stored posts keep
///     whole Unix seconds and `--since=@...` needs the remainder back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const US_PER_SECOND = 1_000_000;
/// ```
pub(super) const US_PER_SECOND: i64 = 1_000_000;

/// What:
///     One exact systemd service selected by the user.
///     `name` is the service file name including `.service`;
///     `user` is true for a `--user-unit` service and false for a system
///     `--unit` service.
///     `name: String` owns the formatted name because it is built at run time
///     and kept in the rule struct;
///     `&str` would borrow a temporary.
/// Why:
///     The same service name can exist in the system and the user manager,
///     so
///     both parts must travel together to format selectors and match journal rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Unit = { name: string; user: boolean };
/// ```
#[derive(Debug)]
pub(super) struct Unit {
    /// The exact service file name,
    /// such as `workshop.service`.
    pub(super) name: String,
    /// Whether the service belongs to the user manager (`--user-unit`) rather
    /// than the system manager (`--unit`).
    pub(super) user: bool,
}

/// What:
///     Reading the exact service name and scope from the CLI and from stored
///     rows,
///     and turning them back into journalctl selectors.
/// Why:
///     Rules are entered as text,
///     stored as a name and a boolean,
///     and checked
///     against journalctl's JSON unit fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of the `Unit` record.
/// ```
impl Unit {
    /// What:
    ///     Parses `--user-unit=NAME.service` or `--unit=NAME.service`.
    ///     The `.service` suffix is optional,
    ///     and the stem may hold only ASCII
    ///     letters,
    ///     digits and `@_.:-`,
    ///     so wildcard patterns and paths are refused.
    ///     `Option` here is Rust's value-or-nothing type,
    ///     matched with `if let`.
    /// Why:
    ///     A journal rule must name one concrete service;
    ///     accepting a glob or
    ///     path could follow many units or something outside systemd.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parse(arg: string): Unit // throws when neither prefix matches or the name is unsafe
    /// ```
    pub(super) fn parse(arg: &str) -> Result<Self> {
        let (user, name) = if let Some(user_name) = arg.strip_prefix("--user-unit=") {
            (true, user_name)
        } else if let Some(system_name) = arg.strip_prefix("--unit=") {
            (false, system_name)
        } else {
            bail!("Expected --user-unit=NAME.service or --unit=NAME.service");
        };
        let stem = name.strip_suffix(".service").unwrap_or(name);
        ensure!(
            !stem.is_empty()
                && stem
                    .bytes()
                    .all(|b| return b.is_ascii_alphanumeric() || b"@_.:-".contains(&b)),
            "Use an exact service name without patterns or paths"
        );
        return Ok(Self {
            name: format!("{stem}.service"),
            user,
        });
    }

    /// What:
    ///     Formats this unit back into the CLI spelling `--user-unit=...` or
    ///     `--unit=...`.
    /// Why:
    ///     `status` prints each rule with this spelling and `resolve` compares
    ///     an exact argument with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selector(): string { return `${this.user ? '--user-unit' : '--unit'}=${this.name}`; }
    /// ```
    pub(super) fn selector(&self) -> String {
        let flag = if self.user { "--user-unit" } else { "--unit" };
        return format!("{flag}={}", self.name);
    }

    /// What:
    ///     Checks whether one journalctl JSON row belongs to this unit.
    ///     System rows carry `_SYSTEMD_UNIT` and user rows carry
    ///     `_SYSTEMD_USER_UNIT`;
    ///     the matching field must equal this name.
    /// Why:
    ///     A journal query can return rows from other units,
    ///     so each row is
    ///     filtered against the rule before a post is made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matches(row: any): boolean { return row[this.user ? '_SYSTEMD_USER_UNIT' : '_SYSTEMD_UNIT'] === this.name; }
    /// ```
    pub(super) fn matches(
        &self,
        row: &Value,
    ) -> bool {
        let key = if self.user {
            "_SYSTEMD_USER_UNIT"
        } else {
            "_SYSTEMD_UNIT"
        };
        return row[key].as_str() == Some(self.name.as_str());
    }
}

/// What:
///     One row of `journal_sources`,
///     with the columns already parsed into
///     Rust values:
///     which unit is watched,
///     its minimum priority,
///     its routing
///     targets,
///     the import time floor,
///     the saved cursor and any gap or error.
/// Why:
///     The service reads all rules every tick and needs one value carrying the
///     whole rule so `save`,
///     `status` and `advance` do not query the row again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Source = {
///   id: number; unit: Unit; priority: number; targets: string[]; sinceUs: number;
///   cursor: string | null; gap: boolean; problem: string | null;
/// };
/// ```
pub(super) struct Source {
    /// The SQLite row id of this rule,
    /// as `i64` because SQLite row ids are
    /// signed 64-bit integers;
    /// a `u64` would need conversion on every query.
    pub(super) id: i64,
    /// The exact service and manager scope this rule follows.
    pub(super) unit: Unit,
    /// The index into `LEVELS` of the most urgent level this rule keeps;
    /// it is `usize` because the table is indexed with it,
    /// and `u32` would
    /// need a cast at every lookup.
    pub(super) priority: usize,
    /// The session targets (`@family`,
    /// `@name`) that new matching entries are
    /// routed to;
    /// empty means the rule only stores entries quietly.
    pub(super) targets: Vec<String>,
    /// The earliest entry time in microseconds since the Unix epoch that this
    /// rule imports;
    /// earlier history is skipped.
    pub(super) since_us: i64,
    /// The last journal cursor saved for this rule,
    /// or `None` before the first
    /// import or after a gap cleared it.
    pub(super) cursor: Option<String>,
    /// True when the saved cursor is missing or expired and the next import
    /// must start with a gap notice.
    pub(super) gap: bool,
    /// The last journalctl error message for this rule,
    /// or `None` when the
    /// last tick succeeded.
    pub(super) problem: Option<String>,
}

/// What:
///     Deciding where an entry goes and whether still following after a saved
///     cursor is safe.
/// Why:
///     Entries from before a follower started stay quiet,
///     and an expired cursor
///     must be recorded as a gap instead of silently pretending history is whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of the `Source` record.
/// ```
impl Source {
    /// What:
    ///     Returns the routing targets for an entry at `time`,
    ///     but only when
    ///     `time` is at or after `live_since`;
    ///     older entries get no targets.
    ///     `&[String]` is a borrowed slice of the target list,
    ///     not a copy.
    /// Why:
    ///     Entries that appear while a new follower starts up are history,
    ///     not
    ///     live notices,
    ///     so they are stored without waking anyone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// routing(time: number, liveSince: number): string[] { return time < liveSince ? [] : this.targets; }
    /// ```
    pub(super) fn routing(
        &self,
        time: i64,
        live_since: i64,
    ) -> &[String] {
        if time < live_since {
            return &[];
        }
        return &self.targets;
    }

    /// What:
    ///     Decides what to do after a check query returned `result`:
    ///     when the first row's `__CURSOR` equals this rule's saved cursor,
    ///     follow from it;
    ///     otherwise mark the rule as having a gap,
    ///     clear the
    ///     cursor in SQLite and recover from the configured time.
    /// Why:
    ///     journalctl can fall back to a nearby entry when the saved cursor
    ///     expired;
    ///     without comparing the returned cursor the wall would claim
    ///     the history is continuous when entries were lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resume(db: Database, result: any[]): Query
    /// ```
    pub(super) fn resume(
        &self,
        db: &Connection,
        result: &[Value],
    ) -> Result<Query> {
        let found = result
            .first()
            .and_then(|row| return row["__CURSOR"].as_str());
        if found.is_some() && found == self.cursor.as_deref() {
            return Ok(Query::Follow);
        }
        db.execute(
            "UPDATE journal_sources SET gap=1, cursor=NULL WHERE id=?",
            [self.id],
        )?;
        return Ok(Query::Recover);
    }
}

/// What:
///     Reads every saved journal rule from SQLite ordered by row id.
///     It converts each stored priority number back into an index into `LEVELS`
///     and refuses a value outside that table.
/// Why:
///     `status`,
///     `resolve` and each service tick need the same complete list of
///     rules,
///     and a corrupt priority must be reported rather than indexing past
///     the table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sources(db: Database): Source[] // throws on an unknown priority
/// ```
pub(super) fn sources(db: &Connection) -> Result<Vec<Source>> {
    let mut statement = db.prepare(
        "SELECT id, unit, user_unit, priority, targets, since_us, cursor, gap, problem
         FROM journal_sources ORDER BY id",
    )?;
    let mut rows = statement.query([])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let priority = usize::try_from(row.get::<_, i64>(3)?)?;
        ensure!(
            priority < LEVELS.len(),
            "Unknown journal priority in the wall database"
        );
        found.push(Source {
            id: row.get(0)?,
            unit: Unit {
                name: row.get(1)?,
                user: row.get(2)?,
            },
            priority,
            targets: serde_json::from_str(&row.get::<_, String>(4)?)?,
            since_us: row.get(5)?,
            cursor: row.get(6)?,
            gap: row.get(7)?,
            problem: row.get(8)?,
        });
    }
    return Ok(found);
}

/// What:
///     Finds the single saved rule that `selector` names,
///     either by exact
///     `--user-unit=...` / `--unit=...` spelling or by the bare or `.service`
///     name in the current scope.
///     No match and two matches are both errors.
/// Why:
///     `route`,
///     `remove` and the tests address rules by short names,
///     while the
///     system and user managers can hold units with the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolve(db: Database, selector: string): Source // throws when missing or ambiguous
/// ```
pub(super) fn resolve(
    db: &Connection,
    selector: &str,
) -> Result<Source> {
    let exact = selector.starts_with("--");
    let mut matches = sources(db)?.into_iter().filter(|source| {
        return if exact {
            source.unit.selector() == selector
        } else {
            selector == source.unit.name || format!("{selector}.service") == source.unit.name
        };
    });
    let source = matches
        .next()
        .context("No matching journal source. Run aw journal status")?;
    ensure!(
        matches.next().is_none(),
        "Name both scopes separately with --user-unit= or --unit="
    );
    return Ok(source);
}

/// What:
///     Builds the text `aw journal status` prints:
///     one line per rule with its
///     selector,
///     priority and targets (or `quiet`),
///     followed by indented gap
///     and last-problem lines when present.
/// Why:
///     People and the tests inspect the configured rules through this text,
///     and
///     a gap or repeated journalctl error must stay visible until cleared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function status(db: Database): string
/// ```
pub(super) fn status(db: &Connection) -> Result<String> {
    let mut lines = Vec::new();
    for source in sources(db)? {
        let route = if source.targets.is_empty() {
            "quiet".into()
        } else {
            source.targets.join(" ")
        };
        lines.push(format!(
            "{} --priority={} {route}",
            source.unit.selector(),
            LEVELS[source.priority]
        ));
        if source.gap {
            lines.push("  Gap in journal history. The saved entry is no longer readable.".into());
        }
        if let Some(problem) = source.problem {
            lines.push(format!("  {problem}"));
        }
    }
    if lines.is_empty() {
        return Ok("No sources configured".into());
    }
    return Ok(lines.join("\n"));
}

/// What:
///     Parses the two arguments of `aw journal add` and `aw journal preview`,
///     which are one exact unit selector and one `--priority=LEVEL` in either
///     order,
///     into the unit and the level's index in `LEVELS`.
/// Why:
///     Both subcommands need the same validation of a concrete service and a
///     known syslog priority before anything is queried or stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selection(args: string[]): [Unit, number] // throws unless exactly one of each
/// ```
pub(super) fn selection(args: &[String]) -> Result<(Unit, usize)> {
    let [first, second] = args else {
        bail!("Use one exact --user-unit= or --unit= and one --priority=LEVEL");
    };
    let (name, level) = if first.starts_with("--priority=") {
        (second, first)
    } else {
        (first, second)
    };
    let priority = LEVELS
        .iter()
        .position(|&item| return level.strip_prefix("--priority=") == Some(item))
        .context("Choose --priority=emerg, alert, crit, err, warning, notice, info or debug")?;
    return Ok((Unit::parse(name)?, priority));
}

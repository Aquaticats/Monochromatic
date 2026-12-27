//! What:
//!     Importing journalctl rows into the wall's posts:
//!     converting each row's timestamp and priority,
//!     writing the post and its cursor bookmark in one transaction,
//!     and polling one live follower per configured journal rule.
//! Why:
//!     A journal summary must appear at most once per cursor and must not be
//!     saved unless its bookmark is saved too,
//!     and the service thread must not
//!     wait on a silent journalctl child while serving other commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The importer and the live-follower map of the journal module.
//! ```

/// Import the clock helper from the parent journal module.
/// What:
///     `now_us` returns the current Unix time in microseconds.
/// Why:
///     Starting a follower records the current time as `live_since` and a new
///     rule records the same clock as its `since_us`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nowUs } from './journal.ts';
/// ```
use super::now_us;
/// Import the active journalctl reader.
/// What:
///     `Follower` is the reader from the sibling `reader` module that owns one
///     running journalctl child and yields JSON rows.
/// Why:
///     The service keeps one `Follower` per rule and advances it on each tick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Follower } from './reader.ts';
/// ```
use super::reader::Follower;
/// Import the query mode enum.
/// What:
///     `Query` is the sibling reader's enum of the three journalctl modes:
///     `Check`,
/// `Recover` and `Follow`.
/// Why:
///     `advance` chooses `Check` when a saved cursor exists and `Follow` otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Query } from './reader.ts';
/// ```
use super::reader::Query;
/// Import the syslog priority table.
/// What:
///     `LEVELS` is the ordered list of priority names from `emerg` to `debug`.
/// Why:
///     The stored numeric priority is turned back into the name a post records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEVELS } from './rules.ts';
/// ```
use super::rules::LEVELS;
/// Import the saved rule record.
/// What:
///     `Source` is one row of the configured journal rules with its cursor,
///     targets and last problem already parsed.
/// Why:
///     `save` and `advance` read and update one rule through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Source } from './rules.ts';
/// ```
use super::rules::Source;
/// Import the microsecond-per-second divisor.
/// What:
///     `US_PER_SECOND` is the number of microseconds in one second.
/// Why:
///     Journal timestamps are microseconds and stored post timestamps are
///     whole seconds,
/// so `save` divides by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { US_PER_SECOND } from './rules.ts';
/// ```
use super::rules::US_PER_SECOND;
/// Import the rule reader.
/// What:
///     `sources` reads all saved journal rules from SQLite.
/// Why:
///     `Journal::tick` reloads the rules on every tick to drop removed ones and
///     advance every remaining one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sources } from './rules.ts';
/// ```
use super::rules::sources;
/// Import the error-context helper.
/// What:
///     `Context` is the `anyhow` extension trait whose `context` method adds a
///     plain message to an error from a lower call,
/// such as a missing journal
///     timestamp or an unreadable priority.
/// Why:
///     A journal row can lack one field,
/// and the person needs to know which
///     field and for which unit rather than seeing a bare SQLite or parse error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `throw new Error('Missing journal timestamp', { cause: error })`.
/// ```
use anyhow::Context;
/// Import the success-or-error return type.
/// What:
///     `Result<T>` is `anyhow::Result<T>`,
/// either a `T` or an `anyhow::Error`.
/// Why:
///     Every import step can fail on SQLite or journalctl and reports through
///     this same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a function returns `T` or throws.
/// ```
use anyhow::Result;
/// Import the condition-check macro.
/// What:
///     `ensure!(condition, message)` returns an error when the condition is
///     false,
/// like `if (!condition) throw new Error(message)`.
/// Why:
///     Saving must stop when a rule vanished mid-import or a row lacks its
///     priority,
/// cursor or timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `if (!condition) throw new Error(message);`.
/// ```
use anyhow::ensure;
/// Import the SQLite connection type.
/// What:
///     `Connection` is `rusqlite`'s open handle to the wall's SQLite database;
///     `rusqlite` wraps SQLite for Rust callers.
/// Why:
///     `save` opens a transaction on it and `Journal::tick` updates rule rows
///     through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `better-sqlite3`'s `Database` handle.
/// ```
use rusqlite::Connection;
/// Import the SQL-parameter helper.
/// What:
///     `params!` packs several Rust values into the positional `?` bindings of
///     one SQL statement.
/// Why:
///     Each post,
/// lookup row and rule update binds several columns and must
///     never build SQL from their values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stmt.run(value1, value2, ...)`.
/// ```
use rusqlite::params;
/// Import the JSON value type.
/// What:
///     `Value` is `serde_json`'s in-memory JSON tree holding one journalctl row.
/// Why:
///     `severity`,
/// `save` and `Journal::advance` read fields of journalctl's
///     JSON rows through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse(...)` produces this `any`-like JSON value.
/// ```
use serde_json::Value;
/// Import the map of active followers.
/// What:
///     `HashMap` is the hash table from Rust's standard library,
/// keyed here by
///     the rule's database id;
/// it is the sibling of the ordered `BTreeMap`.
/// Why:
///     `Journal` keeps one running follower per rule id and looks it up by id
///     on every tick,
/// so ordering is not needed and hashing is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<number, Follower>()`.
/// ```
use std::collections::HashMap;

/// What:
///     Reads a journalctl row's `PRIORITY` string and returns its index in
///     `LEVELS`,
///     refusing an unknown value.
/// Why:
///     journalctl prints the priority as a decimal string,
///     and indexing
///     `LEVELS` with the parsed index keeps the stored name and threshold check
///     in one vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function severity(row: any): number // throws when PRIORITY is missing or outside 0..7
/// ```
pub(super) fn severity(row: &Value) -> Result<usize> {
    return row["PRIORITY"]
        .as_str()
        .and_then(|n| return n.parse::<usize>().ok())
        .filter(|&n| return n < LEVELS.len())
        .context("journalctl returned an unknown priority");
}

/// What:
///     Saves every row of one journalctl batch that belongs to `source`,
///     is
///     urgent enough (`priority <= source.priority`) and is at or after the
///     rule's `since_us`,
///     skipping cursors already in `journal_lookup`.
///     Each new post and its lookup row are written inside one transaction
///     together with the rule's new cursor and `since_us`.
/// Why:
///     The same entry can be read again after a restart,
///     so deduplication by
///     cursor must share the transaction with the bookmark update;
///     otherwise a
///     failed bookmark write would leave a post that would be posted twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function save(db: Database, source: Source, liveSince: number, batch: any[]): void
/// ```
pub(super) fn save(
    db: &mut Connection,
    source: &Source,
    live_since: i64,
    batch: &[Value],
) -> Result<()> {
    let tx = db.transaction()?;
    for row in batch {
        if !source.unit.matches(row) {
            continue;
        }
        let priority = severity(row)?;
        let time = row["__REALTIME_TIMESTAMP"]
            .as_str()
            .context("Missing journal timestamp")?
            .parse::<i64>()
            .context("Invalid journal timestamp")?;
        if priority > source.priority || time < source.since_us {
            continue;
        }
        let cursor = row["__CURSOR"]
            .as_str()
            .filter(|text| return !text.is_empty())
            .context("Missing journal cursor")?;
        let seen: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM journal_lookup WHERE unit=? AND user_unit=? AND cursor=?)",
            params![source.unit.name, source.unit.user, cursor],
            |record| return record.get(0),
        )?;
        if !seen {
            let post = crate::store::journal_post(
                &tx,
                &source.unit.name,
                LEVELS[priority],
                time / US_PER_SECOND,
                source.routing(time, live_since),
            )?;
            tx.execute(
                "INSERT INTO journal_lookup(post,unit,user_unit,cursor) VALUES(?,?,?,?)",
                params![post, source.unit.name, source.unit.user, cursor],
            )?;
        }
        let updated = tx.execute(
            "UPDATE journal_sources SET cursor=?,since_us=? WHERE id=?",
            params![cursor, time, source.id],
        )?;
        ensure!(updated == 1, "Journal source changed during import");
    }
    tx.commit()?;
    return Ok(());
}

/// Owned by the service.
/// A follower never keeps the service itself alive.
/// What:
///     The service's set of running journalctl followers,
/// one per configured
///     rule id,
/// advanced on each service tick.
/// Why:
///     journalctl can stay silent forever,
/// so the service must keep a child
///     per rule and poll it without blocking the inbox loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Journal { private active = new Map<number, Follower>(); }
/// ```
#[derive(Default)]
pub struct Journal {
    /// The live followers,
    /// keyed by the rule's database id;
    /// an entry is
    /// dropped when its rule disappears or its child fails.
    active: HashMap<i64, Follower>,
}

/// What:
///     Advancing every configured rule by one service tick:
///     dropping followers
///     of removed rules,
///     starting absent ones,
///     and polling running ones.
/// Why:
///     The service calls this on a timer,
///     and each rule's failure is recorded
///     in its `problem` column rather than stopping other rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `Journal`.
/// ```
impl Journal {
    /// What:
    ///     Runs one tick for every saved rule:
    ///     removes followers whose rule was
    ///     deleted,
    ///     starts a new follower for a rule without one,
    ///     polls existing
    ///     followers,
    ///     and stores a changed `problem` message when journalctl
    ///     fails.
    ///     A brand-new follower that starts successfully is not treated
    ///     as recovered yet.
    /// Why:
    ///     Called from the service loop so rules added or removed through
    ///     `aw journal` take effect on the next tick,
    ///     and a transient failure
    ///     is shown on the rule until a later poll succeeds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tick(db: Database): void
    /// ```
    pub fn tick(
        &mut self,
        db: &mut Connection,
    ) -> Result<()> {
        let current = sources(db)?;
        self.active
            .retain(|id, _| return current.iter().any(|source| return source.id == *id));
        for source in current {
            let polling = self.active.contains_key(&source.id);
            let result = self.advance(db, &source);
            // Starting a new process alone does not show it recovered.
            if !polling && result.is_ok() {
                continue;
            }
            let problem = result.err().map(|error| {
                self.active.remove(&source.id);
                return format!(
                    "journalctl failed for {}. {error:#}. Will retry.",
                    source.unit.selector()
                );
            });
            if problem != source.problem {
                db.execute(
                    "UPDATE journal_sources SET problem=? WHERE id=?",
                    params![problem, source.id],
                )?;
            }
        }
        return Ok(());
    }

    /// What:
    ///     Advances one rule:
    ///     starts a follower when none is running (checking
    ///     a saved cursor if present,
    ///     otherwise following),
    ///     otherwise polls the
    ///     running follower.
    ///     For a checking follower whose batch arrived,
    ///     it
    ///     resumes or recovers the rule and restarts the follower;
    ///     otherwise it
    ///     saves the polled batch.
    /// Why:
    ///     A new process alone does not prove recovery,
    ///     and a check query must
    ///     compare its cursor before live following can resume from the right
    ///     place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advance(db: Database, source: Source): void
    /// ```
    fn advance(
        &mut self,
        db: &mut Connection,
        source: &Source,
    ) -> Result<()> {
        let Some(follower) = self.active.get_mut(&source.id) else {
            let query = if source.cursor.is_some() {
                Query::Check
            } else {
                Query::Follow
            };
            self.active
                .insert(source.id, Follower::start(source, query, now_us()?)?);
            return Ok(());
        };
        let Some(batch) = follower.poll()? else {
            return Ok(());
        };
        if follower.checking {
            let query = source.resume(db, &batch)?;
            *follower = Follower::start(source, query, follower.live_since)?;
            return Ok(());
        }
        return save(db, source, follower.live_since, &batch);
    }
}

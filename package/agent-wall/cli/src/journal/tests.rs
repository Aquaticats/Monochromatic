//! The journal is fictional throughout.
//! A local printf stands in for the
//! journalctl child and only the in-memory SQLite database receives posts.
//!
//! What:
//!     The journal feature's unit tests,
//!     in the sidecar file `journal/tests.rs`.
//! Why:
//!     They exercise rule parsing,
//!     cursor deduplication,
//!     gap recovery and the
//!     live follower against an in-memory database and a fake journalctl.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// Import the child process builder for the fake journalctl.
/// What:
///     `Command` builds the small local program (`printf` or `false`) that
///     stands in for journalctl in these tests.
/// Why:
///     The reader tests need a child that writes one JSON row and exits,
/// or
///     one that exits with failure,
/// without touching the real journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `spawnSync` / `spawn` from `node:child_process`.
/// ```
use std::process::Command;
/// Import the slice helper.
/// What:
///     `slice::from_ref` borrows one value as a one-element slice without
///     cloning it.
/// Why:
///     The tests pass a single journal row to functions taking a batch slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `[row]`.
/// ```
use std::slice;
/// Import the monotonic clock reading.
/// What:
///     `Instant` measures how long the fake follower has been polled.
/// Why:
///     The fake journalctl test loops until its row arrives and gives up at
///     the reader's own timeout instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// Import the JSON value type.
/// What:
///     `Value` is `serde_json`'s in-memory JSON tree holding one fabricated
///     journalctl row.
/// Why:
///     `entry` returns a row as `Value` and the tests pass rows to `save`,
///     `resume` and `original`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse(...)` produces this `any`-like JSON value.
/// ```
use serde_json::Value;
/// Import the JSON value constructor macro.
/// What:
///     `json!` builds a `serde_json::Value` from a JSON-like literal,
/// standing
///     in for one parsed journalctl row.
/// Why:
///     Each test builds rows with a unit,
/// priority,
/// timestamp,
/// cursor and
///     message and modifies single fields by key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object literal standing for `JSON.parse(...)`.
/// ```
use serde_json::json;

/// Import the importer's row-saving function.
/// What:
///     `save` writes a batch of journal rows into posts and advances the
///     rule's cursor in one transaction.
/// Why:
///     The tests call it to check filtering,
/// deduplication,
/// rollback and fake
///     follower delivery into the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { save } from './import.ts';
/// ```
use super::import::save;
/// Import the live follower.
/// What:
///     `Follower` owns one journalctl child and yields its JSON rows on poll.
/// Why:
///     One test spawns a fake follower to prove a local lookup delivers rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Follower } from './reader.ts';
/// ```
use super::reader::Follower;
/// Import the journalctl query mode enum.
/// What:
///     `Query` chooses between checking a saved cursor,
/// recovering after a
///     gap and following live.
/// Why:
///     The tests build commands for checking and resuming through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Query } from './reader.ts';
/// ```
use super::reader::Query;
/// Import the saved rule record.
/// What:
///     `Source` is one configured journal rule read from the database.
/// Why:
///     The helper functions take a `Source` to build rows and fake commands.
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
///     The tests compute a timestamp one second after the rule's `since_us`
///     to check live routing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { US_PER_SECOND } from './rules.ts';
/// ```
use super::rules::US_PER_SECOND;
/// Import everything the journal parent module exposes to its tests.
/// What:
///     The glob `*` brings in `command`,
/// `init`,
/// `resolve`,
/// `status`,
/// `Journal`,
///     the `reader` module and the imported names the parent already holds.
/// Why:
///     The tests call the public command entry point and helpers directly and
///     read the `reader` module's command builders and page functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as journal from './journal.ts';
/// ```
use super::*;

/// What:
///     The exact user-service selector used by the tests.
///     `&str` borrows the literal without owning a copy,
///     matching the argument
///     type of `command`.
/// Why:
///     Several tests add,
///     resolve or route the same `workshop.service` rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKSHOP = '--user-unit=workshop.service';
/// ```
const WORKSHOP: &str = "--user-unit=workshop.service";
/// What:
///     The priority argument used by the tests.
/// Why:
///     Rule setup and preview need one valid `--priority=err` spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIORITY = '--priority=err';
/// ```
const PRIORITY: &str = "--priority=err";

/// What:
///     Calls `command` with string arguments and returns its text answer.
/// Why:
///     The tests write CLI arguments as `&str` literals while `command` takes
///     owned `String`s from the CLI parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(db: Database, args: string[]): string { return command(db, args); }
/// ```
fn run(
    db: &mut Connection,
    args: &[&str],
) -> Result<String> {
    let words: Vec<_> = args.iter().map(|arg| return String::from(*arg)).collect();
    return command(db, &words);
}

/// What:
///     Opens a fresh in-memory SQLite database with foreign keys,
///     the wall
///     schema and the journal schema initialized.
/// Why:
///     Each test needs an empty wall with both table sets and working cascades.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fresh(): Database { const db = openInMemory(); initStore(db); initJournal(db); return db; }
/// ```
fn fresh() -> Result<Connection> {
    let db = Connection::open_in_memory()?;
    db.pragma_update(None, "foreign_keys", true)?;
    crate::store::init(&db)?;
    init(&db)?;
    return Ok(db);
}

/// What:
///     Builds a fresh database with the `workshop.service` rule already added
///     and returns the database together with its parsed `Source`.
/// Why:
///     Most tests start from one configured rule and check its saved state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configured(): [Database, Source] { const db = fresh(); run(db, ['add', WORKSHOP, PRIORITY]); return [db, resolve(db, 'workshop')]; }
/// ```
fn configured() -> Result<(Connection, Source)> {
    let mut db = fresh()?;
    run(&mut db, &["add", WORKSHOP, PRIORITY])?;
    let source = resolve(&db, "workshop")?;
    return Ok((db, source));
}

/// What:
///     Builds one fabricated journalctl row for `source` with the given cursor:
///     its user unit name,
///     priority,
///     timestamp equal to `since_us`,
///     a literal
///     message,
///     and the cursor under test.
/// Why:
///     Tests need a matching row that `save`,
///     `resume` and `original` accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entry(source: Source, cursor: string): any { return { _SYSTEMD_USER_UNIT: source.unit.name, PRIORITY: String(source.priority), __REALTIME_TIMESTAMP: String(source.sinceUs), __CURSOR: cursor, MESSAGE: 'literal @everyone' }; }
/// ```
fn entry(
    source: &Source,
    cursor: &str,
) -> Value {
    return json!({
        "_SYSTEMD_USER_UNIT": source.unit.name,
        "PRIORITY": source.priority.to_string(),
        "__REALTIME_TIMESTAMP": source.since_us.to_string(),
        "__CURSOR": cursor,
        "MESSAGE": "literal @everyone",
    });
}

/// What:
///     Builds a `printf` command that prints one row's JSON followed by a
///     newline,
///     standing in for journalctl.
/// Why:
///     The reader's page and follower functions only invoke a child and parse
///     its JSON stdout,
///     so a local `printf` exercises the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeJournalctl(row: any): Command { return spawn('printf', ['%s\n', JSON.stringify(row)]); }
/// ```
fn fake_journalctl(row: &Value) -> Command {
    let mut cmd = Command::new("printf");
    cmd.arg("%s\n").arg(row.to_string());
    return cmd;
}

/// What:
///     Checks that a fresh journal has no rules,
///     that invalid service
///     selectors and priorities are refused,
///     and that adding,
///     routing and
///     removing one rule works while entries older than the live point stay
///     unrouted.
/// Why:
///     These are the user-visible validation and configuration paths of
///     `aw journal`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('rules start empty and require a concrete service and priority', () => { });
/// ```
#[test]
fn rules_start_empty_and_require_a_concrete_service_and_priority() -> Result<()> {
    let mut db = fresh()?;
    assert!(run(&mut db, &["status"])?.contains("No sources"));
    Journal::default().tick(&mut db)?;
    for invalid in [
        "--user-unit=*.service",
        "--unit=a?",
        "--unit=[ab]",
        "--unit=../a",
        "--unit=",
    ] {
        assert!(run(&mut db, &["add", invalid, PRIORITY]).is_err());
    }
    assert!(run(&mut db, &["add", WORKSHOP, "--priority=any"]).is_err());
    assert!(run(&mut db, &["add", WORKSHOP]).is_err());
    assert!(run(&mut db, &["add", PRIORITY, WORKSHOP])?.contains("quiet"));
    assert!(run(&mut db, &["add", WORKSHOP, PRIORITY]).is_err());
    assert!(run(&mut db, &["route", "workshop", "moss"]).is_err());
    assert!(run(&mut db, &["route", "workshop", "@everyone"]).is_err());
    run(&mut db, &["add", "--unit=workshop.service", PRIORITY])?;
    assert!(run(&mut db, &["route", "workshop", "@moss"]).is_err());
    run(&mut db, &["remove", "--unit=workshop.service"])?;
    run(&mut db, &["route", "workshop", "@moss", "@pi"])?;
    let source = resolve(&db, WORKSHOP)?;
    let live = source.since_us + US_PER_SECOND;
    assert!(source.routing(source.since_us, live).is_empty());
    assert_eq!(source.routing(live, live), ["@moss", "@pi"]);
    assert!(run(&mut db, &["route", "workshop"])?.contains("quiet"));
    assert!(run(&mut db, &["remove", "workshop"])?.contains("No sources"));
    return Ok(());
}

/// What:
///     Checks that `save` ignores rows from another unit,
///     a lower priority or
///     before `since_us`,
///     posts a repeated cursor only once,
///     advances the saved
///     cursor and that deleting posts also clears the cursor lookup rows.
/// Why:
///     These filters and cursor deduplication are what keep imported summaries
///     to exactly the selected entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('summaries filter by service and priority and deduplicate by cursor', () => { });
/// ```
#[test]
fn summaries_filter_by_service_and_priority_and_deduplicate_by_cursor() -> Result<()> {
    let (mut db, source) = configured()?;
    let matching = entry(&source, "first");
    let mut different = matching.clone();
    different["_SYSTEMD_USER_UNIT"] = json!("unrelated.service");
    let mut lower = matching.clone();
    lower["PRIORITY"] = json!((source.priority + 1).to_string());
    let mut older = matching.clone();
    older["__REALTIME_TIMESTAMP"] = json!((source.since_us - US_PER_SECOND).to_string());
    save(
        &mut db,
        &source,
        source.since_us,
        &[different, lower, older],
    )?;
    assert!(resolve(&db, WORKSHOP)?.cursor.is_none());
    let batch = [matching.clone(), matching, entry(&source, "second")];
    save(&mut db, &source, source.since_us, &batch)?;
    let count: i64 = db.query_row("SELECT count(*) FROM posts", [], |row| return row.get(0))?;
    assert_eq!(usize::try_from(count)?, batch.len() - 1);
    assert_eq!(resolve(&db, WORKSHOP)?.cursor.as_deref(), Some("second"));
    db.execute("DELETE FROM posts", [])?;
    let any: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM journal_lookup)", [], |row| {
        return row.get(0);
    })?;
    assert!(!any);
    return Ok(());
}

/// What:
///     Checks that when updating the rule's cursor fails,
///     the transaction rolls
///     back both the new post and its lookup row,
///     and that a later retry saves
///     both.
/// Why:
///     A failed bookmark must not leave a post that would be inserted twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('failed bookmark write rolls back the post and its lookup', () => { });
/// ```
#[test]
fn failed_bookmark_write_rolls_back_the_post_and_its_lookup() -> Result<()> {
    let (mut db, source) = configured()?;
    db.execute_batch(
        "CREATE TRIGGER reject_bookmark BEFORE UPDATE OF cursor ON journal_sources
         BEGIN SELECT RAISE(ABORT, 'simulated journal bookmark failure'); END;",
    )?;
    let row = entry(&source, "retry");
    assert!(save(&mut db, &source, source.since_us, slice::from_ref(&row)).is_err());
    let any: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM posts)", [], |r| {
        return r.get(0);
    })?;
    assert!(!any);
    assert!(resolve(&db, WORKSHOP)?.cursor.is_none());
    db.execute_batch("DROP TRIGGER reject_bookmark")?;
    save(&mut db, &source, source.since_us, &[row])?;
    assert_eq!(resolve(&db, WORKSHOP)?.cursor.as_deref(), Some("retry"));
    return Ok(());
}

/// What:
///     Returns the argument list of the journalctl command a follower would run
///     for `source` and `query`.
/// Why:
///     Tests inspect the flags journalctl receives without starting a real
///     journalctl.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flags(source: Source, query: Query): string[] { return followCommand(source, query).args; }
/// ```
fn flags(
    source: &Source,
    query: Query,
) -> Result<Vec<String>> {
    let cmd = reader::follow_command(source, &query)?;
    return Ok(cmd
        .get_args()
        .map(|arg| return arg.to_string_lossy().into_owned())
        .collect());
}

/// What:
///     Checks that a saved cursor is checked with `--cursor=old`,
///     that a still
///     matching cursor follows from it with the unit and priority flags and no
///     `MESSAGE` field,
///     and that a different cursor records a gap,
///     clears the
///     saved cursor,
///     follows from `--since=@...`,
///     and refuses to show a
///     neighboring entry.
/// Why:
///     This is the expired-bookmark recovery path and the rule that a summary
///     must not present another entry as the original.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('expired bookmark records a gap and cannot show a neighbor', () => { });
/// ```
#[test]
fn expired_bookmark_records_a_gap_and_cannot_show_a_neighbor() -> Result<()> {
    let (mut db, source) = configured()?;
    let row = entry(&source, "old");
    save(&mut db, &source, source.since_us, slice::from_ref(&row))?;
    let saved = resolve(&db, WORKSHOP)?;
    let check = flags(&saved, Query::Check)?;
    assert!(check.iter().any(|arg| return arg == "--cursor=old"));
    let live = saved.resume(&db, slice::from_ref(&row))?;
    let follow = flags(&saved, live)?;
    for required in [
        WORKSHOP,
        PRIORITY,
        "--follow",
        "--boot=all",
        "--no-tail",
        "--after-cursor=old",
    ] {
        assert!(follow.iter().any(|arg| return arg == required));
    }
    assert!(!follow.iter().any(|arg| return arg.contains("MESSAGE")));
    let other = [entry(&source, "neighbor")];
    let fallback = flags(&saved, saved.resume(&db, &other)?)?;
    assert!(
        fallback
            .iter()
            .any(|arg| return arg.starts_with("--since=@"))
    );
    assert!(status(&db)?.contains("Gap"));
    assert!(resolve(&db, WORKSHOP)?.cursor.is_none());
    assert!(reader::original(&other, &saved.unit, "old").is_err());
    assert!(reader::original(&[], &saved.unit, "old").is_err());
    assert_eq!(
        reader::original(&[row], &saved.unit, "old")?,
        "literal @everyone"
    );
    return Ok(());
}

/// What:
///     Checks that a fake `printf` journalctl delivers its JSON row through
///     `read_page`,
///     that a failing child makes `read_page` fail,
///     and that a
///     spawned `Follower` delivers the row to `save` and advances the rule's
///     cursor.
/// Why:
///     It exercises the real child-process pipe and follower poll path without
///     the host journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a fake journalctl delivers JSON to local lookup and live reader', () => { });
/// ```
#[test]
fn a_fake_journalctl_delivers_json_to_local_lookup_and_live_reader() -> Result<()> {
    let (mut db, source) = configured()?;
    let row = entry(&source, "fixture");
    let page = reader::read_page(&mut fake_journalctl(&row))?;
    assert_eq!(page, slice::from_ref(&row));
    assert!(reader::read_page(&mut Command::new("false")).is_err());
    let mut follower = Follower::spawn(&mut fake_journalctl(&row), false, source.since_us)?;
    let start = Instant::now();
    let batch = loop {
        if let Some(batch) = follower.poll()? {
            break batch;
        }
        let elapsed = start.elapsed();
        ensure!(
            elapsed < reader::LOOKUP_LIMIT,
            "The test journal did not deliver its line"
        );
        std::thread::park_timeout(elapsed);
    };
    save(&mut db, &source, follower.live_since, &batch)?;
    assert_eq!(resolve(&db, WORKSHOP)?.cursor.as_deref(), Some("fixture"));
    return Ok(());
}

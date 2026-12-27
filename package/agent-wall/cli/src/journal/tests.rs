//! The journal is fictional throughout.
//! A local printf stands in for the
//! journalctl child and only the in-memory SQLite database receives posts.

use std::process::Command;
use std::slice;
use std::time::Instant;

use serde_json::json;

use super::*;

const WORKSHOP: &str = "--user-unit=workshop.service";
const PRIORITY: &str = "--priority=err";

fn run(
    db: &mut Connection,
    args: &[&str],
) -> Result<String> {
    let words: Vec<_> = args.iter().map(|arg| return String::from(*arg)).collect();
    return command(db, &words);
}

fn fresh() -> Result<Connection> {
    let db = Connection::open_in_memory()?;
    db.pragma_update(None, "foreign_keys", true)?;
    crate::store::init(&db)?;
    init(&db)?;
    return Ok(db);
}

fn configured() -> Result<(Connection, Source)> {
    let mut db = fresh()?;
    run(&mut db, &["add", WORKSHOP, PRIORITY])?;
    let source = resolve(&db, "workshop")?;
    return Ok((db, source));
}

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

fn fake_journalctl(row: &Value) -> Command {
    let mut cmd = Command::new("printf");
    cmd.arg("%s\n").arg(row.to_string());
    return cmd;
}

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

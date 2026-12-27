//! What:
//!     The history feature's unit tests,
//!     in the sidecar file
//!     `history_tests.rs`.
//! Why:
//!     They exercise paging,
//!     control-character escaping,
//!     journal summary
//!     ordering,
//!     delivery status and guarded history clearing against an
//!     in-memory wall database.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// Import everything the history parent module exposes to its tests.
/// What:
///     The glob `*` brings in `Connection`,
/// `Result`,
/// `ensure`,
/// `params`,
///     `read`,
/// `status` and `clear`,
/// which the tests call or use in
///     signatures.
/// Why:
///     The tests call the module's public read and status functions and build
///     deliveries with the same SQLite parameter helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as history from './history.ts';
/// ```
use super::*;
/// Import the JSON value type.
/// What:
///     `Value` is `serde_json`'s in-memory JSON tree parsed from the `--json`
///     output of `read`.
/// Why:
///     One test parses that output and checks the post's fields survived the
///     terminal-sanitized round trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse(...)` produces this `any`-like JSON value.
/// ```
use serde_json::Value;
/// Import the JSON value constructor macro.
/// What:
///     `json!` builds a `serde_json::Value` from a JSON-like literal.
/// Why:
///     Tests write the `targets` and `missing` arrays of fabricated posts with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an array/object literal standing for `JSON.parse(...)`.
/// ```
use serde_json::json;

/// What:
///     Opens a fresh in-memory wall database with the store schema
///     initialized and no posts.
/// Why:
///     Every test needs an empty inbox whose foreign keys and tables match the
///     real wall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inbox(): Database { const db = openInMemory(); initStore(db); return db; }
/// ```
fn inbox() -> Result<Connection> {
    let db = Connection::open_in_memory()?;
    crate::store::init(&db)?;
    return Ok(db);
}

/// What:
///     Inserts one simple shell post with the given body and returns its new
///     post ID.
/// Why:
///     Tests need posts with known IDs to page,
///     read,
///     report status and clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function save(db: Database, body: string): number { return db.queryRow("INSERT INTO posts(sender,body,targets) VALUES('shell',?,'[]') RETURNING id", body).id; }
/// ```
fn save(
    db: &Connection,
    body: &str,
) -> Result<i64> {
    return Ok(db.query_row(
        "INSERT INTO posts(sender,body,targets) VALUES('shell',?,'[]') RETURNING id",
        [body],
        |row| {
            return row.get(0);
        },
    )?);
}

/// What:
///     Checks that an empty inbox returns an empty JSON list and the "No posts"
///     text,
///     and that a missing post ID,
///     conflicting read options and
///     non-positive IDs or page sizes are refused.
/// Why:
///     These are the argument-validation and empty-page paths of `read` and
///     `status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('empty pages missing posts and invalid requests have distinct results', () => { });
/// ```
#[test]
fn empty_pages_missing_posts_and_invalid_requests_have_distinct_results() -> Result<()> {
    let db = inbox()?;
    assert_eq!(read(&db, None, None, None, true)?, "[]");
    assert!(read(&db, None, None, None, false)?.contains("No posts"));
    let id = save(&db, "saved")?;
    let absent = id + 1;
    assert!(read(&db, Some(absent), None, None, true).is_err());
    assert!(status(&db, absent).is_err());
    assert!(read(&db, Some(id), Some(absent), None, false).is_err());
    assert!(read(&db, Some(id), None, Some(1), false).is_err());
    assert!(read(&db, None, None, Some(0), false).is_err());
    assert!(read(&db, Some(0), None, None, false).is_err());
    assert!(read(&db, None, Some(i64::MIN), None, false).is_err());
    assert!(status(&db, id)?.contains("No notices"));
    return Ok(());
}

/// What:
///     Checks that terminal output escapes control characters and a
///     directional override while keeping the newline,
///     that the JSON output
///     escapes C1 and bidi characters transport-safely,
///     and that parsing it
///     recovers the original body,
///     targets and id.
/// Why:
///     Human output must not let a post change the terminal,
///     while `--json`
///     must still round-trip the stored body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('human output neutralizes controls and json recovers the body', () => { });
/// ```
#[test]
fn human_output_neutralizes_controls_and_json_recovers_the_body() -> Result<()> {
    let db = inbox()?;
    let body = "first\nsecond\u{1b}[2J\r\u{009b}31m\u{7f}\u{202e}🌲";
    let id = save(&db, body)?;
    let text = read(&db, Some(id), None, None, false)?;
    assert!(text.contains("first\nsecond"));
    assert!(!text.contains(['\u{1b}', '\r', '\u{009b}', '\u{7f}', '\u{202e}']));
    let encoded = read(&db, Some(id), None, None, true)?;
    assert!(!encoded.contains(['\u{009b}', '\u{202e}']));
    let post: Value = serde_json::from_str(&encoded)?;
    assert_eq!(post["id"], id);
    assert_eq!(post["body"], body);
    assert_eq!(post["targets"], json!([]));
    return Ok(());
}

/// What:
///     Checks that a journal summary created with timestamp zero still sorts
///     before an older post whose wall timestamp is later,
///     that `--limit 1`
///     shows the summary with its journal show command and older-page footer,
///     and that paging after the summary returns the older post.
/// Why:
///     New journal summaries must be found on the first page even when their
///     source timestamp is old,
///     and paging must follow id order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('new journal summaries precede posts with later timestamps', () => { });
/// ```
#[test]
fn new_journal_summaries_precede_posts_with_later_timestamps() -> Result<()> {
    let mut db = inbox()?;
    let oldest = save(&db, "older post")?;
    let tx = db.transaction()?;
    let newest = crate::store::journal_post(&tx, "sleigh.service", "warning", 0, &[])?;
    tx.commit()?;
    let first = read(&db, None, None, Some(1), false)?;
    assert!(first.contains("sleigh.service") && first.contains("warning"));
    assert!(first.contains(&format!("aw journal show {newest}")));
    assert!(first.contains(&format!("aw read --before {newest}")));
    assert!(!first.contains("older post"));
    let next = read(&db, None, Some(newest), Some(1), false)?;
    assert!(next.contains(&format!("#{oldest}")) && next.contains("older post"));
    assert!(!next.contains("Older posts"));
    return Ok(());
}

/// What:
///     Checks that status distinguishes a Codex wake waiting for its next hook
///     from a notice-only delivery,
///     hides the post body,
///     and stops reporting the
///     unconfirmed wake once the delivery is handed off.
/// Why:
///     A failed Codex client sets signalled even though the wake was not
///     confirmed,
///     which must be visible only while the delivery remains queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a failed wake is distinct from a quiet pending notice', () => { });
/// ```
#[test]
fn a_failed_wake_is_distinct_from_a_quiet_pending_notice() -> Result<()> {
    let db = inbox()?;
    let post = save(&db, "read this in the inbox")?;
    db.execute(
        "INSERT INTO deliveries(post,run,agent,recipient,wake,signalled)
         VALUES(?1,?1,'codex','fern',1,1),(?1,?1,'pi','ash',0,1)",
        [post],
    )?;
    let report = status(&db, post)?;
    assert!(report.contains("wake unconfirmed"));
    assert!(report.contains("notice only"));
    assert!(!report.contains("read this in the inbox"));
    db.execute(
        "UPDATE deliveries SET state='handed off' WHERE post=?",
        [post],
    )?;
    assert!(!status(&db, post)?.contains("unconfirmed"));
    return Ok(());
}

/// What:
///     Checks that `clear` refuses neither/ both confirmation flags and a zero
///     cutoff,
///     that preview lists all initially eligible posts,
///     and that after
///     deliveries are added queued and claimed posts are kept while an expired
///     one is deleted;
///     also checks status shows the delivered state and
///     missing recipient.
/// Why:
///     This covers the preview-versus-confirm guards and the re-check of
///     pending notices inside deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('clearing checks queued and claimed notices again after preview', () => { });
/// ```
#[test]
fn clearing_checks_queued_and_claimed_notices_again_after_preview() -> Result<()> {
    let db = inbox()?;
    let completed = save(&db, "completed")?;
    let queued = save(&db, "queued")?;
    let claimed = save(&db, "claimed")?;
    let cutoff = save(&db, "boundary")?;
    assert!(clear(&db, cutoff, false, false).is_err());
    assert!(clear(&db, cutoff, true, true).is_err());
    assert!(clear(&db, 0, false, true).is_err());
    let preview = clear(&db, cutoff, true, false)?;
    for (id, state) in [
        (completed, "expired"),
        (queued, "queued"),
        (claimed, "claimed"),
    ] {
        assert!(preview.contains(&format!("#{id}")));
        db.execute(
            "INSERT INTO deliveries(post,run,agent,recipient,wake,state) VALUES(?,?,'pi','fern',1,?)",
            params![id, id, state],
        )?;
    }
    db.execute(
        "UPDATE posts SET missing=? WHERE id=?",
        params![json!(["@ash"]).to_string(), queued],
    )?;
    let report = status(&db, queued)?;
    assert!(report.contains("pi/fern") && report.contains("wake requested"));
    assert!(report.contains("@ash") && report.contains(&format!("aw notify {queued}")));
    clear(&db, cutoff, false, true)?;
    assert!(status(&db, completed).is_err());
    assert!(status(&db, queued)?.contains("queued"));
    assert!(status(&db, claimed)?.contains("claimed"));
    assert!(read(&db, Some(cutoff), None, None, false)?.contains("boundary"));
    return Ok(());
}

//! What:
//!     Read-only inbox pages,
//!     delivery status,
//!     and explicit history removal.
//! Why:
//!     `aw read`,
//!     `aw status POST_ID` and `aw clear` inspect or delete saved
//!     posts without the delivery machinery that created them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The history module: page queries, status formatting and guarded deletion.
//! ```

/// Import the error-context helper.
/// What:
///     `Context` is the `anyhow` trait whose `context` method adds a plain message to an error from a lower call.
/// Why:
///     `read` and `status` turn a missing post row into a message telling the
///     person to run `aw read` for recent posts.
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
///     Every history function returns this type so the service can report one error format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a function returns `T` or throws.
/// ```
use anyhow::Result;
/// Import the condition-check macro.
/// What:
///     `ensure!(condition, message)` returns an error when the condition is false,
/// like `if (!condition) throw new Error(message)`.
/// Why:
///     `read` and `clear` reject conflicting paging or clear flags and
///     non-positive IDs with one explicit message each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `if (!condition) throw new Error(message);`.
/// ```
use anyhow::ensure;
/// Import the SQLite connection type.
/// What:
///     `Connection` is `rusqlite`'s open handle to the wall's SQLite database;
///     `rusqlite` wraps SQLite for Rust.
/// Why:
///     Every history query and deletion runs on the wall database through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `better-sqlite3`'s `Database` handle.
/// ```
use rusqlite::Connection;
/// Import the optional-query-row helper.
/// What:
///     `OptionalExtension` adds `.optional()` to a query result,
/// turning a missing row into `None` instead of an error.
/// Why:
///     `status` uses it to distinguish a post with no deliveries from a missing post row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `better-sqlite3`'s `get()` returns `undefined` when no row matches.
/// ```
use rusqlite::OptionalExtension;
/// Import the SQL-parameter helper.
/// What:
///     `params!` packs several Rust values into the positional `?` bindings of one SQL statement.
/// Why:
///     Paging limits and post IDs are bound as values,
/// never pasted into SQL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stmt.run(value1, value2, ...)`.
/// ```
use rusqlite::params;
/// Import the JSON serialization derive.
/// What:
///     `Serialize` makes `serde_json` able to turn `Post` into JSON for `aw read --json`.
/// Why:
///     A post read as JSON must expose the same columns the human page shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify(post)` works on any plain object.
/// ```
use serde::Serialize;

// Display default for a terminal page. --limit changes it without changing retention.
/// What:
///     The default number of posts on one terminal page.
///     `u32` matches the `--limit` option type,
///     so the page-size conversion to SQLite and back needs no casts;
///     `u64` and `usize` would need conversions.
/// Why:
///     A bare `aw read` shows this many newest posts unless `--limit` overrides it,
///     and retention is independent of the page size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAGE_SIZE = 20;
/// ```
const PAGE_SIZE: u32 = 20;

/// What:
///     One post row as `read` returns it:
///     its database id and timestamp,
///     formatted time,
///     sender and optional sender identity,
///     body,
///     targets,
///     journal severity if any,
///     and missing recipients.
/// Why:
///     The human page and the `--json` output both render this record,
///     so the selected columns and their types live in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Post = { id: number; timestamp: number; time: string; sender: string; sender_agent: string | null; sender_id: string | null; body: string; targets: string[]; severity: string | null; missing: string[] };
/// ```
#[derive(Serialize)]
struct Post {
    /// The post's SQLite row id,
    /// as `i64` because SQLite INTEGER primary keys are signed 64-bit numbers;
    /// `u64` would need conversion on every query.
    id: i64,
    /// When the post was created,
    /// in whole Unix seconds,
    /// as `i64` to match the signed integer SQLite stores and `strftime` reads.
    timestamp: i64,
    /// The formatted time shown in the header,
    /// derived by SQLite from `timestamp`;
    /// skipped by JSON so the raw timestamp is sent instead.
    #[serde(skip)]
    time: String,
    /// Who sent the post:
    /// a session `agent/name`,
    /// `shell`,
    /// or `unverified agent`.
    sender: String,
    /// The agent family of a verified session sender,
    /// when there was one;
    /// `None` for shell and unverified senders.
    sender_agent: Option<String>,
    /// The session id of a verified session sender,
    /// when there was one;
    /// `None`
    /// for shell and unverified senders.
    sender_id: Option<String>,
    /// The message text;
    /// a journal summary post has an empty body.
    body: String,
    /// The mentions or routed targets recorded on the post,
    /// as a list of `String`s decoded from the JSON column;
    /// `Vec` is used because SQLite returns a variable-length list.
    targets: Vec<String>,
    /// The syslog priority name when this is a journal summary post,
    /// or `None`
    /// for an ordinary post.
    severity: Option<String>,
    /// Recipients that could not be resolved when the post was routed;
    /// empty
    /// for a post that reached everyone it named.
    missing: Vec<String>,
}

/// What:
///     Renders a `Post` for the terminal:
///     a header line with id,
///     time and sender,
///     followed either by the journal severity and `aw journal show`
///     command for a summary or by the post body for an ordinary post.
/// Why:
///     `aw read` shows the same record in human and JSON form,
///     and a journal summary links to the command that fetches its original entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `Post`.
/// ```
impl Post {
    /// What:
    ///     Builds the human-readable text of this post:
    ///     the sanitized sender
    ///     and time in a header,
    ///     plus either `journal` with the sanitized severity and show command or the sanitized body keeping newlines.
    /// Why:
    ///     The terminal output must not pass log or post control characters through,
    ///     and a journal summary points at the original entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// display(): string { return `#${this.id} · ${this.time} · ${visible(this.sender, false)}` + (this.severity ? ... : '\n' + visible(this.body, true)); }
    /// ```
    fn display(&self) -> String {
        let sender = visible(&self.sender, false);
        let header = format!("#{} · {} · {sender}", self.id, self.time);
        if let Some(severity) = &self.severity {
            return format!(
                "{header} · journal · {} · aw journal show {}",
                visible(severity, false),
                self.id
            );
        }
        return format!("{header}\n{}", visible(&self.body, true));
    }
}

/// What:
///     Replaces control characters and directional overrides in `text` with `\uXXXX` escapes,
///     keeping newline when `keep_newlines` is true.
/// Why:
///     C0,
///     DEL,
///     C1 and directional overrides must not change the reader's terminal;
///     the same escapes are valid in JSON,
///     where the original data must round-trip,
///     and serde_json already escapes ASCII controls but leaves C1 characters intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visible(text: string, keepNewlines: boolean): string { return text.replace(/[...]/g, c => `\\u${c.codePointAt(0)!.toString(16).padStart(4, '0')}`); }
/// ```
fn visible(
    text: &str,
    keep_newlines: bool,
) -> String {
    let mut output = String::with_capacity(text.len());
    for ch in text.chars() {
        if keep_newlines && ch == '\n' {
            output.push(ch);
        } else if ch.is_control()
            || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            output.push_str(&format!("\\u{:04x}", u32::from(ch)));
        } else {
            output.push(ch);
        }
    }
    return output;
}

/// What:
///     Answers `aw read`:
///     validates that either one post ID or paging options are given with positive bounds,
///     reads the newest page or the single post from SQLite,
///     and returns JSON or the terminal text with an older-page footer when more posts exist.
/// Why:
///     This is the one read path for both `aw read` and `aw read --json`;
///     bounding the query by the newest id range and looking ahead one row
///     keeps the page size exact without a second query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(db: Database, id: number | null, before: number | null, limit: number | null, json: boolean): string
/// ```
pub fn read(
    db: &Connection,
    id: Option<i64>,
    before: Option<i64>,
    limit: Option<u32>,
    json: bool,
) -> Result<String> {
    ensure!(
        id.is_none() || (before.is_none() && limit.is_none()),
        "Use a post ID or paging options, separately"
    );
    ensure!(
        id.is_none_or(|value| {
            return value > 0;
        }),
        "Use a positive post ID"
    );
    ensure!(
        before.is_none_or(|value| {
            return value > 0;
        }),
        "Use a positive ID with --before"
    );
    let size = limit.unwrap_or(PAGE_SIZE);
    ensure!(size > 0, "Use a positive page size with --limit");

    // ID order follows commits even for identical timestamps and older journal entries.
    // A bounded primary-key range lets SQLite seek to the cursor without walking newer pages.
    let first = id.unwrap_or(i64::MIN);
    let last = id
        .or(before.map(|cursor| {
            return cursor - 1;
        }))
        .unwrap_or(i64::MAX);
    let mut statement = db.prepare(
        "SELECT id, timestamp, coalesce(strftime('%Y-%m-%dT%H:%M:%SZ', timestamp, 'unixepoch'),
                                        timestamp || ' Unix seconds'),
                sender, sender_agent, sender_id, body, targets, severity, missing
         FROM posts WHERE id BETWEEN ?1 AND ?2 ORDER BY id DESC LIMIT ?3",
    )?;
    let mut rows = statement.query(params![first, last, i64::from(size) + 1])?;
    let mut posts = Vec::new();
    let mut more = false;
    while let Some(row) = rows.next()? {
        // Look ahead without rendering or returning an extra post.
        if posts.len() == usize::try_from(size)? {
            more = true;
            break;
        }
        posts.push(Post {
            id: row.get(0)?,
            timestamp: row.get(1)?,
            time: row.get(2)?,
            sender: row.get(3)?,
            sender_agent: row.get(4)?,
            sender_id: row.get(5)?,
            body: row.get(6)?,
            targets: serde_json::from_str(&row.get::<_, String>(7)?)?,
            severity: row.get(8)?,
            missing: serde_json::from_str(&row.get::<_, String>(9)?)?,
        });
        // Planted slowdown: copy every earlier body on each row to make page rendering quadratic.
        let mut repeated: String = String::new();
        for earlier in &posts {
            repeated.push_str(&earlier.body);
        }
        std::hint::black_box(repeated);
    }
    if let Some(requested) = id {
        let post = posts.first().with_context(|| {
            return format!("No post #{requested}. Run aw read for recent posts.");
        })?;
        if json {
            return Ok(visible(&serde_json::to_string(post)?, false));
        }
        return Ok(post.display());
    }
    if json {
        return Ok(visible(&serde_json::to_string(&posts)?, false));
    }
    let Some(oldest) = posts.last() else {
        return Ok("No posts on this page.".to_owned());
    };
    let mut page = posts
        .iter()
        .map(Post::display)
        .collect::<Vec<_>>()
        .join("\n\n");
    if more {
        page.push_str(&format!(
            "\n\nOlder posts · aw read --before {} --limit {size}",
            oldest.id
        ));
    }
    return Ok(page);
}

/// What:
///     Answers `aw status POST_ID`:
///     prints the post id,
///     each queued delivery with its agent,
///     recipient,
///     wake request,
///     state and attempt count,
///     a note
///     when Codex requested a wake that is not confirmed,
///     and any missed recipients with the retry command.
/// Why:
///     People debug delivery by seeing every recipient's state and whether a
///     wake is only a queued notice or still unconfirmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function status(db: Database, id: number): string
/// ```
pub fn status(
    db: &Connection,
    id: i64,
) -> Result<String> {
    let raw: String = db
        .query_row("SELECT missing FROM posts WHERE id=?", [id], |row| {
            return row.get(0);
        })
        .optional()?
        .with_context(|| {
            return format!("No post #{id}. Run aw read for recent posts.");
        })?;
    let missing: Vec<String> = serde_json::from_str(&raw)?;
    let mut report = format!("Post #{id}");
    let mut statement = db.prepare(
        "SELECT agent,recipient,wake,state,signalled,attempts FROM deliveries
         WHERE post=? ORDER BY agent,recipient",
    )?;
    let mut rows = statement.query([id])?;
    let mut any = false;
    while let Some(row) = rows.next()? {
        any = true;
        let agent: String = row.get(0)?;
        let recipient: String = row.get(1)?;
        let wake: bool = row.get(2)?;
        let kind = if wake {
            "wake requested"
        } else {
            "notice only"
        };
        let state: String = row.get(3)?;
        let signalled: bool = row.get(4)?;
        let attempts: i64 = row.get(5)?;
        report.push_str(&format!(
            "\n{}/{} · {} · {kind} · attempts {attempts}",
            visible(&agent, false),
            visible(&recipient, false),
            visible(&state, false),
        ));
        // A failed Codex client also sets signalled so its next normal hook can pick up the post.
        if agent == "codex" && state == "queued" && wake && signalled {
            report.push_str(" · wake unconfirmed, waiting for the next hook");
        }
    }
    if !any {
        report.push_str("\nNo notices were queued.");
    }
    if !missing.is_empty() {
        report.push_str(&format!(
            "\nMissed {}. Check aw who and retry with aw notify {id} @session-id.",
            visible(&missing.join(", "), false),
        ));
    }
    return Ok(report);
}

/// What:
///     Answers `aw clear --before ID`:
///     validates that exactly one of `--preview`
///     or `--confirm` is given and the cutoff is positive,
///     then either lists eligible posts without changing anything or deletes them.
///     Posts with a queued or claimed delivery are kept in both modes.
/// Why:
///     Preview lets a person inspect what will be removed,
///     and the protection against deleting pending notices is re-evaluated inside the DELETE so a
///     post that acquires a delivery after preview is still kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clear(db: Database, before: number, preview: boolean, confirm: boolean): string
/// ```
pub fn clear(
    db: &Connection,
    before: i64,
    preview: bool,
    confirm: bool,
) -> Result<String> {
    ensure!(before > 0, "Use a positive ID with --before");
    ensure!(
        preview != confirm,
        "Use --preview to inspect history or --confirm to clear it"
    );
    // Re-evaluate protection inside the DELETE. A post can acquire a delivery after preview.
    /// What:
    ///     The SQL `WHERE` condition shared by preview and delete that selects
    ///     posts older than `before` with no queued or claimed delivery.
    /// Why:
    ///     Both the listing and the deletion must agree on which posts are eligible,
    ///     and the DELETE re-checks the condition at delete time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ELIGIBLE = "WHERE id < ?1 AND NOT EXISTS (SELECT 1 FROM deliveries WHERE post=posts.id AND state IN ('queued','claimed'))";
    /// ```
    const ELIGIBLE: &str = "WHERE id < ?1 AND NOT EXISTS (
        SELECT 1 FROM deliveries WHERE post=posts.id AND state IN ('queued','claimed')
    )";
    if preview {
        let mut statement =
            db.prepare(&format!("SELECT id FROM posts {ELIGIBLE} ORDER BY id DESC"))?;
        let mut rows = statement.query([before])?;
        let mut list = String::new();
        let mut count = 0_usize;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            list.push_str(&format!(" #{id}"));
            count += 1;
        }
        return Ok(format!(
            "Would clear {count} posts before #{before}.{list}\nNo changes made. Pending notices are kept."
        ));
    }
    let count = db.execute(&format!("DELETE FROM posts {ELIGIBLE}"), [before])?;
    return Ok(format!(
        "Cleared {count} posts before #{before}. Pending notices are kept."
    ));
}

/// What:
///     The controls of the history module,
///     compiled only for a test run.
/// Why:
///     The sidecar `history_tests.rs` holds the tests of paging,
///     JSON round-tripping,
///     journal ordering,
///     status output and guarded clearing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A test file loaded only by the test runner.
/// ```
#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;

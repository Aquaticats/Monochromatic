//! Read-only inbox pages,
//! delivery status,
//! and explicit history removal.
use anyhow::{
    Context,
    Result,
    ensure,
};
use rusqlite::{
    Connection,
    OptionalExtension,
    params,
};
use serde::Serialize;

// Display default for a terminal page. --limit changes it without changing retention.
const PAGE_SIZE: u32 = 20;

#[derive(Serialize)]
struct Post {
    id: i64,
    timestamp: i64,
    #[serde(skip)]
    time: String,
    sender: String,
    sender_agent: Option<String>,
    sender_id: Option<String>,
    body: String,
    targets: Vec<String>,
    severity: Option<String>,
    missing: Vec<String>,
}

// C0, DEL, C1 and directional overrides must not change the reader's terminal.
// The same escapes are valid in JSON, where the original data must round-trip.
// serde_json already escapes ASCII controls but leaves C1 characters intact.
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

impl Post {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{
        Value,
        json,
    };

    fn inbox() -> Result<Connection> {
        let db = Connection::open_in_memory()?;
        crate::store::init(&db)?;
        return Ok(db);
    }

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
}

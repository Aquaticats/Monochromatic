//! One transaction per post.
//! Routing is independent of message text and signal delivery.
use crate::{
    command::Response,
    sessions::{
        self,
        Sender,
        Session,
    },
};
use anyhow::{
    Context,
    Result,
    ensure,
};
use rusqlite::{
    Connection,
    OptionalExtension,
    Transaction,
    params,
};
use std::collections::{
    BTreeMap,
    BTreeSet,
};

pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch("PRAGMA foreign_keys=ON;
        PRAGMA journal_mode=WAL;
        CREATE TABLE IF NOT EXISTS posts(
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL DEFAULT (unixepoch()),
            sender TEXT NOT NULL, sender_agent TEXT, sender_id TEXT, body TEXT NOT NULL,
            targets TEXT NOT NULL, severity TEXT, missing TEXT NOT NULL DEFAULT '[]'
        );
        CREATE TABLE IF NOT EXISTS sessions(
            run INTEGER PRIMARY KEY AUTOINCREMENT, agent TEXT NOT NULL, id TEXT NOT NULL, name TEXT NOT NULL,
            pid INTEGER NOT NULL, birth TEXT NOT NULL, wake TEXT NOT NULL, endpoint TEXT NOT NULL,
            UNIQUE(agent,id)
        );
        CREATE TABLE IF NOT EXISTS names(
            run INTEGER PRIMARY KEY REFERENCES sessions(run) ON DELETE CASCADE,
            alias TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS deliveries(
            post INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
            run INTEGER NOT NULL, agent TEXT NOT NULL, recipient TEXT NOT NULL,
            wake INTEGER NOT NULL, state TEXT NOT NULL DEFAULT 'queued',
            signalled INTEGER NOT NULL DEFAULT 0, attempts INTEGER NOT NULL DEFAULT 0,
            claimant INTEGER, birth TEXT, PRIMARY KEY(post,agent,recipient)
        );
        CREATE INDEX IF NOT EXISTS waiting ON deliveries(state,run,post);")?;
    return Ok(());
}

#[derive(Default)]
struct Outcome {
    warnings: Vec<String>,
    queued: Vec<String>,
    delayed: Vec<String>,
    missing: Vec<String>,
    skipped: bool,
}

fn direct_match(
    s: &Session,
    target: &str,
) -> bool {
    return s.id == target || (!s.name.is_empty() && s.name == target);
}

fn route(
    tx: &Transaction<'_>,
    post: i64,
    targets: &[String],
    excluded: &[(String, String)],
) -> Result<Outcome> {
    let live = sessions::roster(tx)?;
    let mut result = Outcome::default();
    let mut resolved = BTreeMap::<usize, bool>::new();
    for token in targets.iter().collect::<BTreeSet<_>>() {
        let label = token
            .strip_prefix('@')
            .context("Prefix each target with @")?;
        let group = label == "everyone" || sessions::FAMILIES.contains(&label);
        let matches: Vec<_> = live
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                return if group {
                    label == "everyone" || s.agent == label
                } else {
                    direct_match(s, label)
                };
            })
            .collect();
        if matches.is_empty() || (!group && matches.len() != 1) {
            let reason = if matches.is_empty() {
                "unknown or offline".to_owned()
            } else {
                format!(
                    "ambiguous, matching IDs: {}",
                    matches
                        .iter()
                        .map(|(_, s)| return s.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            result.warnings.push(format!("{token:?} is {reason}"));
            result.missing.push(token.clone());
            continue;
        }
        for (index, s) in matches {
            if excluded
                .iter()
                .any(|(a, i)| return a == &s.agent && i == &s.id)
            {
                result.skipped = true;
                continue;
            }
            *resolved.entry(index).or_default() |= !group;
        }
    }
    for (index, wake) in resolved {
        let s = &live[index];
        let added = tx.execute(
            "INSERT INTO deliveries(post,run,agent,recipient,wake)
            VALUES(?,?,?,?,?) ON CONFLICT(post,agent,recipient) DO NOTHING",
            params![post, s.run, s.agent, s.id, wake],
        )?;
        if added == 0 {
            continue;
        }
        let label = format!("{}/{}", s.agent, s.id);
        if wake && s.wake == "event" {
            result.delayed.push(label.clone());
        }
        result.queued.push(label);
    }
    return Ok(result);
}

pub fn journal_post(
    tx: &Transaction<'_>,
    source: &str,
    severity: &str,
    timestamp: i64,
    targets: &[String],
) -> Result<i64> {
    let id = tx.query_row(
        "INSERT INTO posts(timestamp,sender,body,targets,severity)
        VALUES(?,?,'',?,?) RETURNING id",
        params![timestamp, source, serde_json::to_string(targets)?, severity],
        |r| return r.get(0),
    )?;
    if !targets.is_empty() {
        let outcome = route(tx, id, targets, &[])?;
        tx.execute(
            "UPDATE posts SET missing=? WHERE id=?",
            params![serde_json::to_string(&outcome.missing)?, id],
        )?;
    }
    return Ok(id);
}

pub fn send(
    db: &mut Connection,
    sender: Sender,
    targets: &[String],
    body: Option<&str>,
    retry: Option<i64>,
) -> Result<Response> {
    let mut excluded = Vec::new();
    let mut unverified = false;
    let (label, agent, id) = match sender {
        Sender::Shell => ("shell".to_owned(), None, None),
        Sender::Unknown => {
            unverified = true;
            ("unverified agent".to_owned(), None, None)
        }
        Sender::Verified(s) => {
            excluded.push((s.agent.clone(), s.id.clone()));
            (
                format!(
                    "{}/{}",
                    s.agent,
                    if s.name.is_empty() { &s.id } else { &s.name }
                ),
                Some(s.agent),
                Some(s.id),
            )
        }
    };
    let tx = db.transaction()?;
    let mut still_missing = Vec::<String>::new();
    let post = if let Some(existing) = retry {
        ensure!(!unverified, "Cannot verify the caller. No retry was sent.");
        let (a, i, original, missed): (Option<String>, Option<String>, String, String) = tx
            .query_row(
                "SELECT sender_agent,sender_id,sender,missing FROM posts WHERE id=?",
                [existing],
                |r| return Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?
            .context("No post with that ID")?;
        if let (Some(family), Some(identity)) = (a, i) {
            excluded.push((family, identity));
        }
        if original == "unverified agent" {
            ensure!(
                id.is_some(),
                "Verify the original sending session before retrying"
            );
            tx.execute(
                "UPDATE posts SET sender=?,sender_agent=?,sender_id=? WHERE id=?",
                params![label, agent, id, existing],
            )?;
        }
        still_missing = serde_json::from_str(&missed)?;
        ensure!(
            !still_missing.is_empty(),
            "Post #{existing} has no missed targets"
        );
        ensure!(
            targets.len() <= still_missing.len(),
            "Retry only the missed targets of post #{existing}"
        );
        // Exact retries first, then one corrected address per remaining failed slot.
        let mut substitutions = 0;
        for target in targets {
            if let Some(pos) = still_missing.iter().position(|v| return v == target) {
                still_missing.remove(pos);
            } else {
                ensure!(
                    !matches!(
                        target.as_str(),
                        "@everyone" | "@agy" | "@pi" | "@claude" | "@codex"
                    ),
                    "A replacement address must name a specific session"
                );
                substitutions += 1;
            }
        }
        still_missing.drain(0..substitutions);
        existing
    } else {
        tx.query_row(
            "INSERT INTO posts(sender,sender_agent,sender_id,body,targets)
            VALUES(?,?,?,?,?) RETURNING id",
            params![
                label,
                agent,
                id,
                body.context("Missing message")?,
                serde_json::to_string(targets)?
            ],
            |r| return r.get(0),
        )?
    };
    let mut report = if unverified && !targets.is_empty() {
        Outcome {
            warnings: vec!["Cannot verify sending session. No notices sent.".into()],
            missing: targets.to_vec(),
            ..Outcome::default()
        }
    } else {
        route(&tx, post, targets, &excluded)?
    };
    still_missing.append(&mut report.missing);
    tx.execute(
        "UPDATE posts SET missing=? WHERE id=?",
        params![serde_json::to_string(&still_missing)?, post],
    )?;
    tx.commit()?;
    let verb = if retry.is_some() { "Retried" } else { "Saved" };
    let noun = if report.queued.len() == 1 {
        "notice"
    } else {
        "notices"
    };
    let mut out = format!("{verb} #{post} · {} {noun} queued", report.queued.len());
    if !report.queued.is_empty() {
        out.push_str(&format!("\nQueued: {}", report.queued.join(", ")));
    }
    if report.skipped {
        out.push_str("\nSkipped sender");
    }
    if !report.delayed.is_empty() {
        out.push_str(&format!(
            "\nPending until a host event, no immediate wake: {}",
            report.delayed.join(", ")
        ));
    }
    let failed = !still_missing.is_empty();
    if failed {
        report.warnings.push(format!("Post #{post} is stored. Do not resend. Check aw who, then use aw notify {post} @session-id for missed notices."));
    }
    return Ok(Response {
        out,
        failed,
        warning: report.warnings.join("\n"),
        ..Response::default()
    });
}

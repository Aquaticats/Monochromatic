//! One transaction per post.
//! Routing is independent of message text and signal delivery.
/// The reply type and the session records routing reads.
/// What:
///     `command::Response` is what the service sends back to `aw`:
///     its text output,
/// failure flag and warning lines.
///     `sessions` is the crate's own module of live session records,
///     with `Sender` saying how a post's sender was identified
///     and `Session` holding one roster row,
///     and `sessions::FAMILIES` naming the agent group addresses.
/// Why:
///     Sending a post labels its sender,
/// routes targets against the roster
///     and returns one `Response` to print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Response } from './command.ts';
/// import * as sessions from './sessions.ts';
/// import type { Sender, Session } from './sessions.ts';
/// ```
use crate::{
    command::Response,
    sessions::{
        self,
        Sender,
        Session,
    },
};
/// The error type and checks that guard posts and retries.
/// What:
///     `Result<T>` is `anyhow::Result`,
///     `Context` adds a sentence to a missing row or target without a leading `@`,
///     and `ensure!(condition, message)` returns an error when a retry rule is broken.
/// Why:
///     A retry must refuse a wrong target list or an unverified sender with a readable reason,
///     while keeping the database error underneath.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use anyhow::{
    Context,
    Result,
    ensure,
};
/// SQLite access for one post's transaction.
/// What:
///     `rusqlite` is the Rust binding to SQLite.
///     `Connection` is one open database,
///     `Transaction` groups statements so they commit together or roll back,
///     `OptionalExtension` adds `.optional()` making a missing row `None`,
///     and `params!` binds values to the `?` placeholders of a statement.
/// Why:
///     One post and all its deliveries are written in one transaction,
///     and a retry reads the original post row that may not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// const tx = db.transaction(() => { ... });
/// ```
use rusqlite::{
    Connection,
    OptionalExtension,
    Transaction,
    params,
};
/// The two ordered collections that sort and deduplicate routing inputs.
/// What:
///     `BTreeMap` is a map keyed by comparable values kept in key order,
///     here the index of a session in the roster;
/// its value is whether a direct target woke it.
///     `BTreeSet` is a sorted set of unique values,
/// here the target tokens.
///     The siblings a reader might expect are the hash-based `HashMap` and `HashSet`,
///     which have no order.
/// Why:
///     Repeating a target token must not insert a delivery twice,
///     and resolving the map in roster order makes the queued recipient list stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targets = new Set(tokens);
/// const resolved = new Map<number, boolean>(); // then sorted by key
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///     Creates the wall's SQLite tables and index if they are not there yet,
///     and turns on foreign keys and write-ahead logging.
/// Why:
///     The service,
///     journal follower and tests all start from an empty database
///     and must reach the same schema;
///     `init` is safe to run on every start and opens one transaction per post.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function init(db: Database): void {
///   db.exec(`PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;
///     CREATE TABLE IF NOT EXISTS posts(...); CREATE TABLE IF NOT EXISTS sessions(...);
///     CREATE TABLE IF NOT EXISTS names(...); CREATE TABLE IF NOT EXISTS deliveries(...);
///     CREATE INDEX IF NOT EXISTS waiting ON deliveries(state,run,post);`);
/// }
/// ```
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

/// What:
///     The result of routing one post's targets against the live roster:
///     warnings for unresolved targets,
///     queued and delayed recipient labels,
///     unresolved tokens and whether the sender was skipped.
/// Why:
///     `send` and `journal_post` use it to store the missed targets for `aw notify`
///     and to build the reply the CLI prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { warnings: string[]; queued: string[]; delayed: string[]; missing: string[]; skipped: boolean };
/// ```
#[derive(Default)]
struct Outcome {
    /// What:
    ///     Human sentences about unknown or ambiguous targets
    ///     and about a failed or unverified send.
    /// Why:
    ///     `send` joins them into `Response.warning`,
    ///     which the CLI writes to standard error.
    warnings: Vec<String>,
    /// What:
    ///     The `agent/id` labels of recipients whose delivery rows were inserted.
    /// Why:
    ///     The reply says how many notices were queued and lists these labels.
    queued: Vec<String>,
    /// What:
    ///     The `agent/id` labels of queued recipients that asked to wake only on a host event,
    ///     so their notice waits for the host's next normal hook.
    /// Why:
    ///     The reply says the wall is pending until a host event for them.
    delayed: Vec<String>,
    /// What:
    ///     The target tokens that matched no live session or matched ambiguously.
    /// Why:
    ///     They are stored as JSON in `posts.missing`
    ///     so `aw status` shows them and `aw notify` can retry them.
    missing: Vec<String>,
    /// What:
    ///     Whether a target resolved to the sender's own session and was left out of delivery.
    /// Why:
    ///     The reply notes that the sender was skipped
    ///     rather than reporting it as an unknown target.
    skipped: bool,
}

/// What:
///     Checks whether a non-group target token names session `s`
///     by its host id or by its nonempty wall name.
/// Why:
///     `aw send @fern` reaches a session by its wall name
///     and `aw send @claude/current` by its host id,
///     while an empty name must not match every target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directMatch(s: Session, target: string): boolean {
///   return s.id === target || (s.name !== '' && s.name === target);
/// }
/// ```
fn direct_match(
    s: &Session,
    target: &str,
) -> bool {
    return s.id == target || (!s.name.is_empty() && s.name == target);
}

/// What:
///     Resolves each target token against the live roster,
///     inserts one delivery row per resolved recipient inside transaction `tx`,
///     and reports what was queued,
///     delayed,
///     skipped or missing.
/// Why:
///     Routing is independent of message text:
///     `@everyone` and `@claude` expand to group notices with no immediate wake,
///     while `@fern` or `@claude/current` addresses one session and asks for a wake,
///     and the sender is never delivered its own post.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function route(tx: Transaction, post: number, targets: string[], excluded: [string, string][]): Outcome {
///   const live = roster(tx);
///   for (const token of new Set(targets)) {
///     const label = token.replace(/^@/, '');
///     const group = label === 'everyone' || FAMILIES.includes(label);
///     // resolve matches; warn and add to missing when none or ambiguous
///     // insert deliveries where not excluded; mark direct wake
///   }
///   return outcome;
/// }
/// ```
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

/// What:
///     Inserts one journal summary post with no body,
///     routed to the given targets and stamped by its source and severity,
///     and returns its post number.
/// Why:
///     The journal follower turns selected journal entries into wall posts in the
///     same transaction as its bookmark,
///     so a post and the position it came from are stored together or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function journalPost(tx: Transaction, source: string, severity: string, timestamp: number, targets: string[]): number {
///   const id = tx.prepare("INSERT INTO posts(timestamp,sender,body,targets,severity) VALUES(?,?,'',?,?) RETURNING id")
///     .get(timestamp, source, JSON.stringify(targets), severity).id;
///   if (targets.length > 0) { const outcome = route(tx, id, targets, []); /* store missing */ }
///   return id;
/// }
/// ```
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

/// What:
///     Stores one new post or retries the missed recipients of an existing post,
///     routes it to live sessions,
///     and returns the reply text and warning for the CLI.
/// Why:
///     `aw send` and `aw notify` go through this one transaction:
///     the sender is labelled from `identify`,
///     a verified sender is excluded from its own recipients,
///     and a retry only accepts targets from the original missed list
///     so no notice is sent twice or to a newly invented group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function send(db: Database, sender: Sender, targets: string[], body: string | null, retry: number | null): Response {
///   const tx = db.transaction(() => {
///     const post = retry !== null ? validateAndUpdateExisting(tx, retry, targets) : insertNewPost(tx, ...);
///     const report = route(tx, post, targets, excluded);
///     tx.prepare('UPDATE posts SET missing=? WHERE id=?').run(JSON.stringify(missing), post);
///   });
///   return responseText(post, verb, report);
/// }
/// ```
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

//! The selected pieces of the journal.
//! Only the local lookup asks for MESSAGE.
//! The reader owns child processes.
//! This module owns rules and writes the
//! bookmark in the same transaction as the post and any pending notices.

mod reader;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

use anyhow::{
    Context,
    Result,
    bail,
    ensure,
};
use rusqlite::{
    Connection,
    OptionalExtension,
    params,
};
use serde_json::Value;

use reader::{
    Follower,
    Query,
};

// syslog priorities run from the most to the least urgent.
const LEVELS: &[&str] = &[
    "emerg", "alert", "crit", "err", "warning", "notice", "info", "debug",
];
const US_PER_SECOND: i64 = 1_000_000;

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

fn now_us() -> Result<i64> {
    return Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_micros()
        .try_into()?);
}

#[derive(Debug)]
struct Unit {
    name: String,
    user: bool,
}

impl Unit {
    fn parse(arg: &str) -> Result<Self> {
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

    fn selector(&self) -> String {
        let flag = if self.user { "--user-unit" } else { "--unit" };
        return format!("{flag}={}", self.name);
    }

    fn matches(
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

struct Source {
    id: i64,
    unit: Unit,
    priority: usize,
    targets: Vec<String>,
    since_us: i64,
    cursor: Option<String>,
    gap: bool,
    problem: Option<String>,
}

impl Source {
    fn routing(
        &self,
        time: i64,
        live_since: i64,
    ) -> &[String] {
        if time < live_since {
            return &[];
        }
        return &self.targets;
    }

    fn resume(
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

fn sources(db: &Connection) -> Result<Vec<Source>> {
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

fn resolve(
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

fn status(db: &Connection) -> Result<String> {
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

fn selection(args: &[String]) -> Result<(Unit, usize)> {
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

fn severity(row: &Value) -> Result<usize> {
    return row["PRIORITY"]
        .as_str()
        .and_then(|n| return n.parse::<usize>().ok())
        .filter(|&n| return n < LEVELS.len())
        .context("journalctl returned an unknown priority");
}

fn save(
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
#[derive(Default)]
pub struct Journal {
    active: HashMap<i64, Follower>,
}

impl Journal {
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

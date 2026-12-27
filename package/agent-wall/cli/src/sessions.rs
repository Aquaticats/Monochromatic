//! Live agent identities.
//! A running process and its birth time bind a session to this run.
//! An inherited environment variable alone must never choose somebody else's identity.
use anyhow::{
    Context,
    Result,
    ensure,
};
use rusqlite::{
    Connection,
    params,
};
use serde::{
    Deserialize,
    Serialize,
};
use std::{
    env,
    fs,
    path::Path,
};

pub const FAMILIES: [&str; 4] = ["agy", "claude", "codex", "pi"];

#[derive(Debug, Serialize, Clone)]
pub struct Session {
    pub run: i64,
    pub agent: String,
    pub id: String,
    pub name: String,
    pub pid: u32,
    pub birth: String,
    pub wake: String,
    #[serde(skip)]
    pub endpoint: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Caller {
    pub pid: u32,
    pub hint: Option<String>,
    pub inside_agent: bool,
    pub codex_socket: Option<String>,
}

impl Caller {
    pub fn current() -> Self {
        let hint = ["AW_SESSION_ID", "CODEX_THREAD_ID", "CLAUDE_CODE_SESSION_ID"]
            .into_iter()
            .find_map(|key| return env::var(key).ok());
        let inside_agent = hint.is_some()
            || [
                "CLAUDECODE",
                "CODEX_SANDBOX",
                "PI_CODING_AGENT",
                "ANTIGRAVITY_LS_ADDRESS",
            ]
            .iter()
            .any(|key| return env::var_os(key).is_some());
        return Self {
            pid: std::process::id(),
            hint,
            inside_agent,
            codex_socket: env::var("AW_CODEX_SOCKET").ok(),
        };
    }
}

pub struct Registration<'a> {
    pub agent: &'a str,
    pub id: &'a str,
    pub name: Option<&'a str>,
    pub pid: u32,
    pub wake: &'a str,
    pub endpoint: &'a str,
}

// /proc stat's second field is parenthesized and may itself contain spaces and ')'.
fn process(pid: u32) -> Option<(u32, String, String)> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (prefix, fields) = stat.rsplit_once(") ")?;
    let comm = prefix.split_once('(')?.1.to_string();
    let mut parts = fields.split_ascii_whitespace();
    if matches!(parts.next()?, "Z" | "X") {
        return None;
    }
    let parent = parts.next()?.parse().ok()?;
    // Start time is field 22; the iterator now begins at field 5.
    let start = parts.nth(22 - 5)?.to_owned();
    static BOOT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let boot = BOOT.get_or_init(|| {
        return fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .unwrap_or_default()
            .trim()
            .to_owned();
    });
    return Some((parent, format!("{boot}:{start}"), comm));
}

pub fn alive(
    pid: u32,
    birth: &str,
) -> bool {
    return process(pid).is_some_and(|(_, stamp, _)| return stamp == birth);
}

pub fn birth(pid: u32) -> Result<String> {
    return process(pid)
        .map(|(_, stamp, _)| return stamp)
        .context("Session process is no longer running");
}

fn ancestry(pid: u32) -> Vec<(u32, String)> {
    let mut found = Vec::new();
    let mut current = pid;
    while current != 0 {
        let Some((parent, _, name)) = process(current) else {
            break;
        };
        if parent == current {
            break;
        }
        found.push((parent, name));
        current = parent;
    }
    return found;
}

pub fn parent(pid: u32) -> Result<u32> {
    return process(pid)
        .map(|(p, _, _)| return p)
        .context("Cannot determine the calling process");
}

fn is_host(
    name: &str,
    host: &str,
) -> bool {
    return name == host
        || name.starts_with(&format!("{host}-"))
        || (host == "agy" && name.starts_with("antigravity"));
}

pub fn hook_owner(
    pid: u32,
    host: &str,
) -> Result<u32> {
    let mut current = parent(pid)?;
    let mut fallback = current;
    for (above, name) in ancestry(current) {
        if is_host(&name, host) {
            return Ok(current);
        }
        if matches!(
            name.as_str(),
            "sh" | "bash" | "dash" | "zsh" | "env" | "timeout"
        ) {
            fallback = above;
        } else if !matches!(name.as_str(), "node" | "bun") {
            break;
        }
        current = above;
    }
    ensure!(fallback != 0, "Hook had no session process");
    return Ok(fallback);
}

pub enum Sender {
    Shell,
    Unknown,
    Verified(Session),
}

pub fn identify(
    caller: &Caller,
    roster: &[Session],
) -> Sender {
    let mut current = caller.pid;
    for (above, comm) in ancestry(caller.pid) {
        let mut candidates = roster
            .iter()
            .filter(|session| return session.pid == current);
        if let Some(first) = candidates.next() {
            if candidates.next().is_none() {
                if let Some(hint) = &caller.hint
                    && hint != &first.id
                {
                    return Sender::Unknown;
                }
                return Sender::Verified(first.clone());
            }
            if let Some(hint) = &caller.hint {
                let matches: Vec<_> = roster
                    .iter()
                    .filter(|s| return s.pid == current && &s.id == hint)
                    .collect();
                if let [only] = matches.as_slice() {
                    return Sender::Verified((*only).clone());
                }
            }
            return Sender::Unknown;
        }
        if FAMILIES.iter().any(|agent| return is_host(&comm, agent)) {
            return Sender::Unknown;
        }
        current = above;
    }
    if caller.inside_agent {
        return Sender::Unknown;
    }
    return Sender::Shell;
}

pub fn register(
    db: &Connection,
    r: Registration<'_>,
) -> Result<i64> {
    ensure!(FAMILIES.contains(&r.agent), "Unknown agent {}", r.agent);
    ensure!(
        !r.id.is_empty() && !r.id.chars().any(char::is_control),
        "Invalid session ID"
    );
    if let Some(name) = r.name {
        ensure!(!name.chars().any(char::is_control), "Invalid session name");
    }
    let stamp = birth(r.pid)?;
    // A new owner of the same ID gets a fresh run number, never an old pending wake.
    db.execute(
        "DELETE FROM sessions WHERE agent=? AND id=? AND (pid<>? OR birth<>?)",
        params![r.agent, r.id, r.pid, stamp],
    )?;
    return Ok(db.query_row(
        "INSERT INTO sessions(agent,id,name,pid,birth,wake,endpoint)
      VALUES(?1,?2,coalesce(?3,''),?4,?5,?6,?7) ON CONFLICT(agent,id) DO UPDATE SET
      name=coalesce(?3,sessions.name),wake=?6,endpoint=?7 RETURNING run",
        params![r.agent, r.id, r.name, r.pid, stamp, r.wake, r.endpoint],
        |row| return row.get(0),
    )?);
}

pub fn roster(db: &Connection) -> Result<Vec<Session>> {
    let mut query = db.prepare(
        "SELECT run,agent,id,coalesce(names.alias,sessions.name),pid,birth,wake,endpoint
            FROM sessions LEFT JOIN names USING(run) ORDER BY run",
    )?;
    let items = query.query_map([], |r| {
        return Ok(Session {
            run: r.get(0)?,
            agent: r.get(1)?,
            id: r.get(2)?,
            name: r.get(3)?,
            pid: r.get(4)?,
            birth: r.get(5)?,
            wake: r.get(6)?,
            endpoint: r.get(7)?,
        });
    })?;
    return Ok(items.collect::<rusqlite::Result<_>>()?);
}

pub fn signal_path(
    runtime: &Path,
    run: i64,
) -> std::path::PathBuf {
    return runtime.join(format!("session-{run}.signal"));
}

pub fn retire(
    db: &Connection,
    runtime: &Path,
    run: i64,
) -> Result<()> {
    db.execute("DELETE FROM sessions WHERE run=?", [run])?;
    let file = signal_path(runtime, run);
    if let Err(error) = fs::remove_file(file)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error.into());
    }
    return Ok(());
}

/// Remove stale registrations and report whether any clients are still connected.
pub fn prune(
    db: &Connection,
    runtime: &Path,
) -> Result<bool> {
    let mut connected = false;
    for s in roster(db)? {
        if alive(s.pid, &s.birth) {
            connected = true;
        } else {
            retire(db, runtime, s.run)?;
        }
    }
    db.execute(
        "UPDATE deliveries SET state='expired' WHERE state IN ('queued','claimed')
        AND NOT EXISTS(SELECT 1 FROM sessions WHERE sessions.run=deliveries.run)",
        [],
    )?;
    return Ok(connected);
}

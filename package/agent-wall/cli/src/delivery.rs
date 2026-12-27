//! SQLite owns pending notices.
//! The file and any host wake are only delivery mechanisms.
use crate::sessions::{
    self,
    Session,
};
use anyhow::{
    Context,
    Result,
    ensure,
};
use rusqlite::{
    Connection,
    params,
};
use serde::Serialize;
use std::{
    env,
    fs::{
        self,
        OpenOptions,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    time::{
        Duration,
        Instant,
    },
};

#[derive(Serialize)]
pub struct Notice {
    pub id: i64,
    pub wake: bool,
}

pub fn reference(id: i64) -> String {
    return format!("[wall] peer post #{id} · aw read {id}");
}

pub fn prepare_file(
    runtime: &Path,
    run: i64,
) -> Result<PathBuf> {
    let path = sessions::signal_path(runtime, run);
    OpenOptions::new().create(true).append(true).open(&path)?;
    return Ok(path);
}

pub fn lookup(
    db: &Connection,
    agent: &str,
    id: &str,
) -> Result<Session> {
    return sessions::roster(db)?
        .into_iter()
        .find(|s| return s.agent == agent && s.id == id)
        .with_context(|| format!("No live {agent} session {id:?}. Check aw who."));
}

/// One conditional update claims the entire pending batch,
/// even if both a tool hook and a file
/// hook see the same signal.
/// A passive group notice cannot make a FileChanged event wake Claude.
pub fn claim(
    db: &Connection,
    run: i64,
    pid: u32,
    direct_only: bool,
) -> Result<Vec<Notice>> {
    let birth = sessions::birth(pid)?;
    let mut query = db.prepare(
        "UPDATE deliveries SET state='claimed',claimant=?1,birth=?2,attempts=attempts+1
        WHERE run=?3 AND state='queued' AND (?4=0 OR EXISTS (
        SELECT 1 FROM deliveries WHERE run=?3 AND state='queued' AND wake=1
        )) RETURNING post,wake",
    )?;
    let mut batch = query
        .query_map(params![pid, birth, run, direct_only], |r| {
            return Ok(Notice {
                id: r.get(0)?,
                wake: r.get(1)?,
            });
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    batch.sort_unstable_by_key(|n| return std::cmp::Reverse(n.id));
    return Ok(batch);
}

pub fn ack(
    db: &Connection,
    run: i64,
    ids: &[i64],
) -> Result<()> {
    for id in ids {
        db.execute(
            "UPDATE deliveries SET state='handed off' WHERE run=? AND post=? AND state='claimed'",
            params![run, id],
        )?;
    }
    return Ok(());
}

/// A child can outlive the caller but must not hold up other sessions.
/// Never ask an unrelated
/// app server to open a cold thread.
/// The helper checks the loaded thread before submitting.
struct InFlight {
    child: Child,
    run: i64,
    id: i64,
    started: Instant,
}

impl Drop for InFlight {
    fn drop(&mut self) {
        if let Err(error) = self.child.kill() {
            eprintln!("aw: closing Codex notice helper: {error}");
        }
        if let Err(error) = self.child.wait() {
            eprintln!("aw: reaping Codex notice helper: {error}");
        }
    }
}

#[derive(Default)]
pub struct Signals {
    active: Vec<InFlight>,
}

fn codex_script() -> Result<PathBuf> {
    if let Some(path) = env::var_os("AW_CODEX_WAKE") {
        let script = PathBuf::from(path);
        ensure!(script.is_absolute(), "AW_CODEX_WAKE must be absolute");
        return Ok(script);
    }
    let exe = env::current_exe()?;
    return Ok(exe
        .parent()
        .context("aw has no parent directory")?
        .join("../lib/agent-wall/hosts/codex/wake.ts"));
}

impl Signals {
    fn finish(
        &mut self,
        db: &Connection,
    ) -> Result<()> {
        let mut index = 0;
        while index < self.active.len() {
            let job = &mut self.active[index];
            let ok = match job.child.try_wait()? {
                Some(status) => status.success(),
                // Match the app-server request deadline. A stalled helper must release the
                // notice to the recipient's next normal hook.
                None if job.started.elapsed() >= Duration::from_secs(60) => false,
                None => {
                    index += 1;
                    continue;
                }
            };
            if ok {
                ack(db, job.run, &[job.id])?;
            } else {
                eprintln!(
                    "aw: could not confirm Codex wake for #{}; awaiting its next hook",
                    job.id
                );
                db.execute(
                    "UPDATE deliveries SET state='queued',signalled=1
                    WHERE run=? AND post=? AND state='claimed'",
                    params![job.run, job.id],
                )?;
            }
            self.active.swap_remove(index);
        }
        return Ok(());
    }

    pub fn tick(
        &mut self,
        db: &Connection,
        runtime: &Path,
    ) -> Result<()> {
        self.finish(db)?;
        let mut query =
            db.prepare("SELECT run,post,claimant,birth FROM deliveries WHERE state='claimed'")?;
        let claims = query
            .query_map([], |row| {
                return Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, u32>(2)?,
                    row.get::<_, String>(3)?,
                ));
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (run, post, pid, stamp) in claims {
            if !sessions::alive(pid, &stamp) {
                // Owner decision on interrupted wakes: retry once for this same live recipient.
                db.execute("UPDATE deliveries SET state=CASE WHEN attempts<2 THEN 'queued' ELSE 'uncertain' END,
                            signalled=0 WHERE run=? AND post=? AND state='claimed'",params![run,post])?;
            }
        }
        for s in sessions::roster(db)? {
            if s.wake == "event" {
                continue;
            }
            let next:Option<i64>=db.query_row(
                "SELECT max(post) FROM deliveries WHERE state='queued' AND signalled=0 AND run=? AND (wake OR ?)",
                params![s.run,s.agent=="pi"],|row|return row.get(0))?;
            let Some(id) = next else {
                continue;
            };
            if s.wake == "codex" {
                if self.active.iter().any(|job| return job.run == s.run) {
                    continue;
                }
                let process = Command::new("node")
                    .arg(codex_script()?)
                    .arg(&s.endpoint)
                    .arg(&s.id)
                    .arg(reference(id))
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .spawn();
                match process {
                    Ok(child) => {
                        let pid = std::process::id();
                        let job = InFlight {
                            child,
                            run: s.run,
                            id,
                            started: Instant::now(),
                        };
                        db.execute("UPDATE deliveries SET state='claimed',claimant=?,birth=?,
                                attempts=attempts+1,signalled=1 WHERE run=? AND post=? AND state='queued'",
                                params![pid,sessions::birth(pid)?,s.run,id])?;
                        self.active.push(job);
                    }
                    Err(error) => {
                        eprintln!("aw: Codex notice for #{id} waits for a normal hook: {error}");
                        db.execute(
                            "UPDATE deliveries SET signalled=1 WHERE run=? AND post=?",
                            params![s.run, id],
                        )?;
                    }
                }
            } else {
                // The only bytes in a signal file are an opaque post number.
                fs::write(sessions::signal_path(runtime, s.run), id.to_string())?;
                db.execute(
                    "UPDATE deliveries SET signalled=1 WHERE run=? AND post<=? AND state='queued'",
                    params![s.run, id],
                )?;
            }
        }
        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store;

    #[test]
    fn a_lost_claim_retries_at_most_once_for_the_same_run() -> Result<()> {
        let mut db = Connection::open_in_memory()?;
        store::init(&db)?;
        let pid = std::process::id();
        let run = sessions::register(
            &db,
            sessions::Registration {
                agent: "claude",
                id: "current",
                name: Some("fern"),
                pid,
                wake: "file",
                endpoint: "",
            },
        )?;
        let runtime = tempfile::tempdir()?;
        let mut signals = Signals::default();
        store::send(
            &mut db,
            sessions::Sender::Shell,
            &["@claude".into()],
            Some("Passive"),
            None,
        )?;
        assert!(claim(&db, run, pid, true)?.is_empty());
        store::send(
            &mut db,
            sessions::Sender::Shell,
            &["@fern".into()],
            Some("Direct"),
            None,
        )?;
        let first = claim(&db, run, pid, true)?;
        assert_eq!(first.len(), 2);
        assert!(first[0].wake && !first[1].wake);
        ack(&db, run, &[first[1].id])?;
        // A PID reused by a different process must count as a lost claim.
        let interrupt = "UPDATE deliveries SET birth='previous process' WHERE state='claimed'";
        db.execute(interrupt, [])?;
        signals.tick(&db, runtime.path())?;
        let retry = claim(&db, run, pid, true)?;
        assert_eq!(retry.len(), 1);
        assert_eq!(first[0].id, retry[0].id);
        db.execute(interrupt, [])?;
        signals.tick(&db, runtime.path())?;
        assert!(claim(&db, run, pid, true)?.is_empty());
        assert!(crate::history::status(&db, first[0].id)?.contains("uncertain"));
        return Ok(());
    }
}

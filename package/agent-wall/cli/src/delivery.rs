//! SQLite owns pending notices.
//! The file and any host wake are only delivery mechanisms.
/// Live sessions and the record of one registered session.
/// What:
///     The crate's own `sessions` module keeps the roster of running agents,
///     and `Session` is the row that describes one of them:
///     its run number,
/// agent family,
/// id,
/// wall name,
/// process and wake mode.
/// Why:
///     A notice is addressed to a session and its path is named after the
///     session's run number,
///     so every delivery step reads or writes one of those rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sessions from './sessions.ts';
/// import type { Session } from './sessions.ts';
/// ```
use crate::sessions::{
    self,
    Session,
};
/// The error type and helpers every fallible step of this program uses.
/// What:
///     `Result<T>` is `anyhow::Result`,
/// an `Ok(value)` or `Err(anyhow::Error)`
///     where one error type holds every failure.
///     `Context` adds a readable sentence to an error without replacing its cause.
///     `ensure!(condition, message)` returns an error early when the condition is false.
/// Why:
///     Opening or querying the database and finding the target session can fail
///     in many ways;
///     the caller needs one error and a sentence saying which notice step failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// // Context is `throw new Error(message, { cause: error })`.
/// ```
use anyhow::{
    Context,
    Result,
    ensure,
};
/// SQLite access for the pending deliveries.
/// What:
///     `rusqlite` binds Rust to the SQLite library.
///     `Connection` is one open database handle,
///     and `params!` builds the list of values bound to the `?` placeholders of a statement.
/// Why:
///     The `deliveries` table is the single source of truth for queued and claimed notices,
///     and every update uses bound values rather than pasted text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// const statement = db.prepare('UPDATE deliveries SET state = ? WHERE run = ?');
/// statement.run('claimed', run);
/// ```
use rusqlite::{
    Connection,
    params,
};
/// JSON serialization for the notice list.
/// What:
///     `serde` is the standard serialization framework of Rust;
///     the derived `Serialize` trait lets a value be written as JSON or another format.
/// Why:
///     A pending hook or `aw pending --json` returns the notices as JSON in `Response.out`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify({ id, wake }).
/// ```
use serde::Serialize;
/// The standard library pieces delivery needs.
/// What:
///     `env` reads an environment variable (`AW_CODEX_WAKE`).
///     `fs` is the filesystem module,
///     and `OpenOptions` opens a file with explicit flags such as create and append.
///     `Path` is a borrowed filesystem path and `PathBuf` an owned one,
///     the two siblings of Rust's path types.
///     `Child` is a running child process and `Command` starts one,
///     while `Stdio` chooses what its standard streams connect to.
///     `Duration` is a length of time and `Instant` a moment on a clock that never goes back.
/// Why:
///     A signal file is created once and then written by `aw notify`,
///     a Codex wake helper runs as a child with closed streams and a sixty second deadline,
///     and every path the service returns must be an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// import { spawn } from 'node:child_process';
/// import { performance } from 'node:perf_hooks';
/// // Paths are plain strings; a duration is a number of milliseconds.
/// ```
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

/// What:
///     One pending notice as a host adapter receives it:
///     the post number and whether the recipient should be woken at once.
/// Why:
///     `aw pending` and the hook responses hand these to the host adapter,
///     which prints the reference and then acknowledges the listed post numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Notice = { id: number; wake: boolean };
/// ```
#[derive(Serialize)]
pub struct Notice {
    /// What:
    ///     The post number in the `posts` table that this notice refers to.
    /// Why:
    ///     `aw read` and `aw ack` take it as the address of the message.
    pub id: i64,
    /// What:
    ///     Whether the host should wake the recipient now,
    ///     as opposed to waiting for its next normal hook.
    /// Why:
    ///     A group notice must not force a cold Codex thread to start,
    ///     while a direct mention may.
    pub wake: bool,
}

/// What:
///     Builds the one-line reference a host shows for a post:
///     the wall marker,
///     the post number and the `aw read` command that fetches it.
/// Why:
///     Hooks must never forward the message body through the host's context;
///     they hand the agent this pointer instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reference(id: number): string {
///   return `[wall] peer post #${id} · aw read ${id}`;
/// }
/// ```
pub fn reference(id: i64) -> String {
    return format!("[wall] peer post #{id} · aw read {id}");
}

/// What:
///     Makes sure the signal file for session run `run` exists,
///     creating it if needed without truncating it,
///     and returns its path.
/// Why:
///     A watcher can only watch a path that exists at registration time,
///     and the Claude `SessionStart` hook reports this path back as its watch path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareFile(runtime: string, run: number): string {
///   const path = path.join(runtime, `session-${run}.signal`);
///   closeSync(openSync(path, 'a'));
///   return path;
/// }
/// ```
pub fn prepare_file(
    runtime: &Path,
    run: i64,
) -> Result<PathBuf> {
    let path = sessions::signal_path(runtime, run);
    OpenOptions::new().create(true).append(true).open(&path)?;
    return Ok(path);
}

/// What:
///     Finds the single live session registered by agent family `agent` with id `id`.
/// Why:
///     `aw name`,
///     `aw pending`,
///     `aw ack` and the hook flow all take an
///     `agent/id` address,
///     and a typo must say so and point at `aw who` rather than act on the wrong session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookup(db: Database, agent: string, id: string): Session {
///   const session = roster(db).find(s => s.agent === agent && s.id === id);
///   if (!session) throw new Error(`No live ${agent} session ${id}`);
///   return session;
/// }
/// ```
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

/// What:
///     Marks the listed claimed notices of recipient run `run` as handed off.
/// Why:
///     A notice is acknowledged only after the host has received its reference,
///     so a hook that fails before that still retries it.
///     The state check keeps an already expired or requeued row untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ack(db: Database, run: number, ids: number[]): void {
///   for (const id of ids) {
///     db.prepare("UPDATE deliveries SET state='handed off' WHERE run=? AND post=? AND state='claimed'").run(run, id);
///   }
/// }
/// ```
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
/// What:
///     The state of one running Codex wake helper:
///     the child process,
/// the session run and post it wakes,
/// and when it started.
/// Why:
///     A wake request may take a while and must not block other clients,
///     so the service keeps the child in this list and collects it on a later tick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InFlight = { child: ChildProcess; run: number; id: number; started: number };
/// ```
struct InFlight {
    /// What:
    ///     The spawned `node` process running the Codex wake script.
    /// Why:
    ///     The service polls it for exit and kills it if the signal tracker is dropped.
    child: Child,
    /// What:
    ///     The session run number the wake helper serves.
    /// Why:
    ///     A successful helper acknowledges this run's notice.
    ///     Only one helper may be in flight per run at a time.
    run: i64,
    /// What:
    ///     The post number the helper was told to wake the thread for.
    /// Why:
    ///     Success acknowledges this notice,
    ///     and failure puts this notice back in the queue.
    id: i64,
    /// What:
    ///     The moment the helper was spawned.
    /// Why:
    ///     A helper that has not exited within the app-server deadline is abandoned
    ///     so its notice can be delivered by the recipient's next normal hook.
    started: Instant,
}

/// What:
///     Cleanup that runs automatically when an `InFlight` value goes away.
/// Why:
///     A notice helper that outlived the service or was timed out
///     must not be left as a stray child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct equivalent; use try/finally around the child or `process.on('exit')`.
/// ```
impl Drop for InFlight {
    /// What:
    ///     Kills the helper child and waits for it to be reaped.
    /// Why:
    ///     `Drop` runs at the end of the scope of the `InFlight` value,
    ///     also when the timeout branch removes it from `active`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function drop(inFlight: InFlight): void {
    ///   inFlight.child.kill();
    ///   await inFlight.child.wait();
    /// }
    /// ```
    fn drop(&mut self) {
        if let Err(error) = self.child.kill() {
            eprintln!("aw: closing Codex notice helper: {error}");
        }
        if let Err(error) = self.child.wait() {
            eprintln!("aw: reaping Codex notice helper: {error}");
        }
    }
}

/// What:
///     The delivery driver called on every service tick:
///     it collects finished Codex wake helpers and wakes sessions with queued notices.
/// Why:
///     A post is stored immediately,
///     while the actual wake of a session happens later when the service runs this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Signals { active: InFlight[] = []; tick(db: Database, runtime: string): void; }
/// ```
#[derive(Default)]
pub struct Signals {
    /// What:
    ///     The Codex wake helpers still running,
    ///     one entry per session run at most.
    /// Why:
    ///     A finished or timed out helper must be acknowledged or requeued,
    ///     and a run with a helper already running must not start another.
    active: Vec<InFlight>,
}

/// What:
///     Locates the `wake.ts` script that submits a notice to a Codex app-server thread.
/// Why:
///     The installed service finds the script relative to its own executable,
///     while tests and custom installs may point `AW_CODEX_WAKE` at an absolute path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codexScript(): string {
///   if (process.env.AW_CODEX_WAKE) return path.resolve(process.env.AW_CODEX_WAKE);
///   return path.join(path.dirname(process.execPath), '../lib/agent-wall/hosts/codex/wake.ts');
/// }
/// ```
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

/// What:
///     The methods that advance Codex notice helpers and hand pending notices to sessions.
/// Why:
///     The service loop only knows how to call `tick`;
///     the bookkeeping of children,
///     retries and wake files stays together here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Signals {
///   finish(db: Database): void;
///   tick(db: Database, runtime: string): void;
/// }
/// ```
impl Signals {
    /// What:
    ///     Reaps every finished or timed out Codex wake helper,
    ///     acknowledging its notice on success and requeueing it on failure.
    /// Why:
    ///     The helper reports success only by its exit status,
    ///     and a failed or stalled helper must leave its notice available to the next hook.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finish(self: Signals, db: Database): void {
    ///   for (const job of [...self.active]) {
    ///     const status = job.child.tryWait();
    ///     if (status?.success) ack(db, job.run, [job.id]);
    ///     else if (status || elapsed(job) >= 60_000) requeue(db, job.run, job.id);
    ///   }
    /// }
    /// ```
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

    /// What:
    ///     Advances delivery one step:
    ///     finishes helpers,
    ///     detects claims whose recipient process died and retries them once,
    ///     then signals or spawns a wake for each session with a queued notice.
    /// Why:
    ///     The service calls this every second and after handling a request,
    ///     so a notice queued by `send` reaches its host without another client action
    ///     and an interrupted claim is retried or marked uncertain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function tick(self: Signals, db: Database, runtime: string): void {
    ///   self.finish(db);
    ///   for (const claim of claimedDeliveries(db)) if (!alive(claim.pid, claim.birth)) requeueOrMarkUncertain(db, claim);
    ///   for (const session of roster(db)) wakeQueuedNotice(self, db, runtime, session);
    /// }
    /// ```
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

/// What:
///     The unit tests of this module,
///     kept beside it in `delivery_tests.rs`.
/// Why:
///     They exercise the private claim and signal helpers,
///     so they are compiled only in a test build and as children of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Vitest collects delivery.test.ts beside delivery.ts.
/// ```
#[cfg(test)]
#[path = "delivery_tests.rs"]
mod tests;

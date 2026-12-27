//! Live agent identities.
//! A running process and its birth time bind a session to this run.
//! An inherited environment variable alone must never choose somebody else's identity.
/// The error type and helpers these identity checks return.
/// What:
///     `Result<T>` is `anyhow::Result`,
///     `Context` adds a sentence to an error from the process or database step,
///     and `ensure!(condition, message)` returns an error when a check fails.
/// Why:
///     A missing `/proc` entry must become a readable error about a dead process,
///     and an invalid family or control character in a name must refuse the registration.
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
/// SQLite access for the sessions and names tables.
/// What:
///     `rusqlite` is the Rust binding to SQLite,
///     `Connection` is one open database handle,
///     and `params!` binds values to the `?` placeholders of a statement.
/// Why:
///     Registrations,
/// names and removals are stored in SQLite,
///     and every id,
/// pid and birth stamp is passed as a bound value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// db.prepare('INSERT INTO sessions(...) VALUES(?, ...) RETURNING run').get(r.id);
/// ```
use rusqlite::{
    Connection,
    params,
};
/// JSON traits for the request caller and the session list.
/// What:
///     `serde` is Rust's serialization framework.
///     `Serialize` lets a value be written as JSON,
///     and `Deserialize` lets one be parsed from JSON,
///     as `aw who --json` writes sessions and the service reads the caller from a request.
/// Why:
///     The CLI and the service are separate processes that exchange these records as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(sessions) and JSON.parse(request) then type the result.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// The standard library pieces the identity checks read.
/// What:
///     `env` reads the host's own session variables and `AW_CODEX_SOCKET`.
///     `fs` reads `/proc` files and removes stale signal files.
///     `Path` is a borrowed filesystem path for the runtime folder.
/// Why:
///     A session's identity comes from the process tree in `/proc`,
///     not from an inherited variable alone,
///     and retiring a session removes the signal file under the runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, unlinkSync } from 'node:fs';
/// // process.env for variables; paths are plain strings.
/// ```
use std::{
    env,
    fs,
    path::Path,
};

/// What:
///     The agent families the wall knows how to address:
///     `agy`,
///     `claude`,
///     `codex` and `pi`.
/// Why:
///     `aw register` and hooks accept only one of these,
///     `store::route` treats them as group names,
///     and the process walk looks for one of them as the host process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAMILIES = ['agy', 'claude', 'codex', 'pi'] as const;
/// ```
pub const FAMILIES: [&str; 4] = ["agy", "claude", "codex", "pi"];

/// What:
///     One registered live session as stored in the `sessions` table
///     and as returned by `aw who`.
/// Why:
///     Routing,
///     delivery wake-up and acknowledgement all need to know which
///     process belongs to which address and how that host wants to be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Session = {
///   run: number; agent: string; id: string; name: string;
///   pid: number; birth: string; wake: string; endpoint: string;
/// };
/// ```
#[derive(Debug, Serialize, Clone)]
pub struct Session {
    /// What:
    ///     The SQLite autoincrement number of this registration,
    ///     the key that names and deliveries join on.
    ///     It is `i64` because SQLite integers are 64-bit rows,
    ///     not `u32` or `usize` like process ids and lengths.
    /// Why:
    ///     A removed and re-registered session gets a fresh run number,
    ///     so old notices never reach the new owner of the same session id,
    ///     and the signal file is named `session-<run>.signal`.
    pub run: i64,
    /// What:
    ///     The agent family of the session,
    ///     one of `FAMILIES`.
    /// Why:
    ///     It is the first half of the `agent/id` address,
    ///     the group name in `@claude` and the input to wake policy.
    pub agent: String,
    /// What:
    ///     The session id the host program gave this conversation or thread.
    /// Why:
    ///     `aw send @agent/id` and hooks identify a session by it within its agent family.
    pub id: String,
    /// What:
    ///     The wall name shown for the session,
    ///     from the `names` table if one was set or from the host's session title,
    ///     empty when there is none.
    /// Why:
    ///     A person addresses it as `@fern` without knowing the host id,
    ///     and `aw who` lists it.
    pub name: String,
    /// What:
    ///     The process id of the host process that owns the session,
    ///     `u32` because Linux process ids and `/proc/<pid>` are 32-bit numbers,
    ///     not `usize` or `u64`.
    /// Why:
    ///     Liveness is checked by reading `/proc/<pid>/stat`,
    ///     and hooks walk the parent chain to find the host process.
    pub pid: u32,
    /// What:
    ///     The birth stamp of that process:
    ///     the kernel boot id joined with the process's start time from `/proc/<pid>/stat`.
    /// Why:
    ///     A process id can be reused by another process after the session dies,
    ///     and the stamp tells the same owner from a new one with that id.
    pub birth: String,
    /// What:
    ///     How this host wants notices delivered:
    ///     `file` writes a signal file Claude watches,
    ///     `event` waits for the host's next normal hook,
    ///     and `codex` starts the wake helper for the Codex app server.
    /// Why:
    ///     The delivery driver chooses the wake mechanism from it,
    ///     and a group notice must not wake a host that can only be woken by an event.
    pub wake: String,
    /// What:
    ///     The Codex app-server socket path the wake helper submits to,
    ///     empty for hosts that have none.
    /// Why:
    ///     Only the delivery driver needs it to run the helper,
    ///     so `serde(skip)` keeps it out of `aw who --json`.
    #[serde(skip)]
    pub endpoint: String,
}

/// What:
///     A snapshot of the process that invoked `aw`,
///     sent from the CLI to the service inside each request.
/// Why:
///     The service must decide whether the sender is a verified session,
///     a plain shell,
///     or an unverifiable agent,
///     and it cannot read the client's environment or parent process itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Caller = { pid: number; hint: string | null; insideAgent: boolean; codexSocket: string | null };
/// ```
#[derive(Debug, Deserialize, Serialize)]
pub struct Caller {
    /// What:
    ///     The process id of the `aw` client process,
    ///     `u32` to match the process table entries it is looked up in.
    /// Why:
    ///     The service walks this process's ancestors to find the host session
    ///     and to find the parent pid of a hook's owner.
    pub pid: u32,
    /// What:
    ///     The session id the client's environment claims,
    ///     taken from `AW_SESSION_ID`,
    ///     `CODEX_THREAD_ID` or `CLAUDE_CODE_SESSION_ID`,
    ///     or `None` when none of them is set.
    /// Why:
    ///     When two live sessions share the same pid,
    ///     the hint picks the one the environment belongs to
    ///     and a mismatch marks the sender unverified.
    pub hint: Option<String>,
    /// What:
    ///     Whether the client's environment shows it runs inside an agent:
    ///     either a session id hint is set or one of the host marker variables is present.
    /// Why:
    ///     A shell started from inside an agent must not be trusted as an outside shell,
    ///     so `identify` marks it unknown when it matches no live session.
    pub inside_agent: bool,
    /// What:
    ///     The Codex app-server socket path from `AW_CODEX_SOCKET`,
    ///     or `None` when the variable is unset.
    /// Why:
    ///     A Codex hook passes it as the session endpoint
    ///     when the host did not send one in the event.
    pub codex_socket: Option<String>,
}

/// What:
///     The constructor that captures the current process as a caller.
/// Why:
///     Every request the CLI sends carries who is asking,
///     taken before the client connects so it describes the user's process,
///     not a short-lived wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function current(): Caller { return { pid: process.pid, hint: ..., insideAgent: ..., codexSocket: ... }; }
/// ```
impl Caller {
    /// What:
    ///     Reads the session id hints and host markers from the environment
    ///     and records this process's own id.
    /// Why:
    ///     `identify` and the hook owner search need the caller's pid and hint,
    ///     and the marker lets an agent's nested shell be told from a real shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function current(): Caller {
    ///   const hint = ['AW_SESSION_ID', 'CODEX_THREAD_ID', 'CLAUDE_CODE_SESSION_ID'].map(k => process.env[k]).find(Boolean);
    ///   return { pid: process.pid, hint: hint ?? null, insideAgent: ..., codexSocket: process.env.AW_CODEX_SOCKET ?? null };
    /// }
    /// ```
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

/// What:
///     The values `register` needs to create or update one session row.
/// Why:
///     The CLI's `aw register` command and the three host hooks build this from
///     their arguments or event fields,
///     and the borrowed `&str` fields are read and copied into SQLite during the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Registration = { agent: string; id: string; name: string | null; pid: number; wake: string; endpoint: string };
/// ```
pub struct Registration<'a> {
    /// What:
    ///     The agent family,
    ///     which must be one of `FAMILIES`.
    /// Why:
    ///     It is stored as the first half of the address and used for group routing.
    pub agent: &'a str,
    /// What:
    ///     The host's session or thread id.
    /// Why:
    ///     Together with the family it identifies the session to update or replace.
    pub id: &'a str,
    /// What:
    ///     An optional wall name;
    ///     `None` keeps an existing name on update.
    /// Why:
    ///     `aw register --name` can set it,
    ///     while a host hook may send a title or nothing at all.
    pub name: Option<&'a str>,
    /// What:
    ///     The host process id the session is bound to,
    ///     `u32` to match `/proc` process ids.
    /// Why:
    ///     Liveness and lost-claim detection compare this process's birth stamp.
    pub pid: u32,
    /// What:
    ///     The wake mode for the new session:
    ///     `file`,
    ///     `event` or `codex`.
    /// Why:
    ///     The delivery driver reads it to choose how to wake this session.
    pub wake: &'a str,
    /// What:
    ///     The Codex app-server socket path,
    ///     empty when the host has none.
    /// Why:
    ///     Only a Codex session with an endpoint can use the `codex` wake mode.
    pub endpoint: &'a str,
}

/// What:
///     Reads `/proc/<pid>/stat` and returns the parent pid,
///     the birth stamp and the process name of one live process.
/// Why:
///     The birth stamp tells a reused process id from the session's own process,
///     and the name lets the hook and sender walks recognize the host program.
///     `/proc` stat's second field is parenthesized and may itself contain spaces and `)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function process(pid: number): { parent: number; stamp: string; name: string } | null {
///   const stat = readFileSync(`/proc/${pid}/stat`, 'utf8');
///   // parse name, state (Z/X = dead), parent, start time; join boot id and start time
/// }
/// ```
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
    /// What:
    ///     The kernel boot id read once and kept for this process's lifetime,
    ///     in a `OnceLock` that any thread can initialize on first use;
    ///     an unreadable file becomes an empty string.
    /// Why:
    ///     Every birth stamp joins the boot id with the process start time,
    ///     so a stamp from before a reboot cannot match a process after it,
    ///     and reading the same file for every process check would be wasted work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let boot: string | undefined;
    /// const bootId = () => (boot ??= readFileSync('/proc/sys/kernel/random/boot_id', 'utf8').trim());
    /// ```
    static BOOT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let boot = BOOT.get_or_init(|| {
        return fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .unwrap_or_default()
            .trim()
            .to_owned();
    });
    return Some((parent, format!("{boot}:{start}"), comm));
}

/// What:
///     Checks that process `pid` still exists and its birth stamp equals `birth`.
/// Why:
///     `prune` retires sessions whose process is gone,
///     and the delivery driver requeues claims whose claimant process died.
///     A live process with a different stamp is a reused pid,
///     not the same owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alive(pid: number, birth: string): boolean {
///   const proc = process(pid);
///   return proc !== null && proc.stamp === birth;
/// }
/// ```
pub fn alive(
    pid: u32,
    birth: &str,
) -> bool {
    return process(pid).is_some_and(|(_, stamp, _)| return stamp == birth);
}

/// What:
///     Returns the birth stamp of live process `pid`,
///     or an error when the process is gone.
/// Why:
///     Registering a session and claiming a notice both bind the row to a process
///     that must exist at that moment,
///     so a dead pid is refused rather than stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function birth(pid: number): string {
///   const proc = process(pid);
///   if (!proc) throw new Error('Session process is no longer running');
///   return proc.stamp;
/// }
/// ```
pub fn birth(pid: u32) -> Result<String> {
    return process(pid)
        .map(|(_, stamp, _)| return stamp)
        .context("Session process is no longer running");
}

/// What:
///     Walks the parent chain upward from `pid`
///     and returns each ancestor's parent pid and process name.
/// Why:
///     Both `hook_owner` and `identify` search this chain for the host program
///     that owns a session,
///     stopping safely if `/proc` no longer has the process or the chain loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ancestry(pid: number): [number, string][] {
///   const found: [number, string][] = [];
///   while (pid !== 0) { const p = process(pid); if (!p || p.parent === pid) break; found.push([p.parent, p.name]); pid = p.parent; }
///   return found;
/// }
/// ```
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

/// What:
///     Returns the parent process id of `pid`,
///     or an error when its `/proc` entry cannot be read.
/// Why:
///     A hook event arrives from a child of the host process,
///     and `aw register` without `--pid` and `aw pending` use the caller's parent
///     as the session process to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parent(pid: number): number {
///   const proc = process(pid);
///   if (!proc) throw new Error('Cannot determine the calling process');
///   return proc.parent;
/// }
/// ```
pub fn parent(pid: u32) -> Result<u32> {
    return process(pid)
        .map(|(p, _, _)| return p)
        .context("Cannot determine the calling process");
}

/// What:
///     Checks whether a process name belongs to agent host `host`:
///     the exact name,
///     its wrapper with a suffix after `-`,
///     or `antigravity` for the `agy` family.
/// Why:
///     Hooks and senders walk process names to find the host program,
///     and the hosts name their processes with suffixes and wrappers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isHost(name: string, host: string): boolean {
///   return name === host || name.startsWith(`${host}-`) || (host === 'agy' && name.startsWith('antigravity'));
/// }
/// ```
fn is_host(
    name: &str,
    host: &str,
) -> bool {
    return name == host
        || name.starts_with(&format!("{host}-"))
        || (host == "agy" && name.starts_with("antigravity"));
}

/// What:
///     Finds the process id of the host program that owns a hook
///     by walking upward from the hook caller `pid`,
///     skipping shells and timeout wrappers and recognizing `host`'s process name.
/// Why:
///     A hook runs as a child of the host session,
///     and its session row must be bound to the host process rather than the
///     short-lived hook command,
///     so liveness and pruning follow the real owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hookOwner(pid: number, host: string): number {
///   let current = parent(pid); let fallback = current;
///   for (const [above, name] of ancestry(current)) {
///     if (isHost(name, host)) return current;
///     if (['sh', 'bash', 'dash', 'zsh', 'env', 'timeout'].includes(name)) fallback = above;
///     else if (!['node', 'bun'].includes(name)) break;
///     current = above;
///   }
///   if (fallback === 0) throw new Error('Hook had no session process');
///   return fallback;
/// }
/// ```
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

/// What:
///     How the sender of a post was identified:
///     a verified session,
///     a plain outside shell,
///     or an agent whose session could not be matched.
/// Why:
///     `store::send` labels the post and decides whether it may exclude the sender
///     from delivery or retry an unverified sender's post,
///     so trusting an inherited session id alone would let one agent impersonate another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sender = { kind: 'shell' } | { kind: 'unknown' } | { kind: 'verified'; session: Session };
/// ```
pub enum Sender {
    /// What:
    ///     The caller's process chain does not belong to any agent host
    ///     and its environment has no agent marker.
    /// Why:
    ///     The post is labelled `shell` and no recipient is excluded as its sender.
    Shell,
    /// What:
    ///     The caller runs inside an agent or matched more than one or conflicting sessions,
    ///     so it cannot be attributed to one live session.
    /// Why:
    ///     The post is labelled `unverified agent` and cannot be retried with `aw notify`.
    Unknown,
    /// What:
    ///     The caller's process chain matched exactly one live session,
    ///     whose record is carried here.
    /// Why:
    ///     The post is labelled with that session's name and address,
    ///     and that session is excluded from receiving its own post.
    Verified(
        /// What:
        ///     The one live session row that owns the caller's process chain.
        /// Why:
        ///     Its family,
        ///     id and name label the post and exclude the sender from its recipients.
        Session,
    ),
}

/// What:
///     Decides which sender a caller is from its ancestry and the live session roster.
/// Why:
///     `aw send` and `aw notify` attribute a post to a session only when exactly one
///     live session matches the caller's process chain,
///     and mark it unknown when a hint disagrees or the caller is nested in an agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identify(caller: Caller, roster: Session[]): Sender {
///   let current = caller.pid;
///   for (const [above, comm] of ancestry(caller.pid)) {
///     const matches = roster.filter(s => s.pid === current);
///     // one match: check hint and return Verified; many: disambiguate by hint; else Unknown
///     if (FAMILIES.some(agent => isHost(comm, agent))) return { kind: 'unknown' };
///     current = above;
///   }
///   return caller.inside_agent ? { kind: 'unknown' } : { kind: 'shell' };
/// }
/// ```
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

/// What:
///     Creates or updates the session row for `r`
///     and returns its run number.
///     A row with the same agent and id but a different process or birth stamp is deleted first.
/// Why:
///     A restarted session or a new owner of an old id must get a fresh run number,
///     so a pending notice for the previous owner is never delivered to it,
///     while a re-registration of the same process keeps the run and its queued notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(db: Database, r: Registration): number {
///   if (!FAMILIES.includes(r.agent)) throw new Error(`Unknown agent ${r.agent}`);
///   // validate id and name, compute birth stamp
///   db.prepare('DELETE FROM sessions WHERE agent=? AND id=? AND (pid<>? OR birth<>?)').run(...);
///   return db.prepare('INSERT INTO sessions(...) VALUES(...) ON CONFLICT(agent,id) DO UPDATE SET ... RETURNING run').get(...).run;
/// }
/// ```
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

/// What:
///     Reads every registered session,
///     replacing a session's own name with its wall alias when one is set,
///     ordered by run number.
/// Why:
///     Routing,
///     `aw who`,
///     the delivery driver and `lookup` all need the current roster,
///     and a wall alias set by `aw name` must be the name shown and matched everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roster(db: Database): Session[] {
///   return db.prepare('SELECT run,agent,id,coalesce(names.alias,sessions.name),pid,birth,wake,endpoint FROM sessions LEFT JOIN names USING(run) ORDER BY run').all();
/// }
/// ```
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

/// What:
///     The path of the signal file of session run `run` inside the runtime folder,
///     named `session-<run>.signal`.
/// Why:
///     The Claude watcher watches this file,
///     the delivery driver writes the post number into it,
///     and retiring the session removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalPath(runtime: string, run: number): string {
///   return path.join(runtime, `session-${run}.signal`);
/// }
/// ```
pub fn signal_path(
    runtime: &Path,
    run: i64,
) -> std::path::PathBuf {
    return runtime.join(format!("session-{run}.signal"));
}

/// What:
///     Deletes session run `run` from the sessions table
///     and removes its signal file,
///     ignoring a missing file.
/// Why:
///     `aw unregister`,
///     Claude's `SessionEnd` and a session replaced by a fork or resume
///     must leave no live row and no stale signal file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retire(db: Database, runtime: string, run: number): void {
///   db.prepare('DELETE FROM sessions WHERE run=?').run(run);
///   try { unlinkSync(signalPath(runtime, run)); } catch (e) { if (e.code !== 'ENOENT') throw e; }
/// }
/// ```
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

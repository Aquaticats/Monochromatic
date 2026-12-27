//! What:
//!     The journalctl side of the selected journal feature:
//!     building journalctl commands,
//!     reading one page for `preview` and `show`,
//!     and following a live journal through a nonblocking Unix socket pipe.
//! Why:
//!     Follow and bookmark verification never wait for a line on the service
//!     thread,
//!     while the explicit local reads ask for one page at most.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Spawning `journalctl`, reading its JSON lines and keeping one follower process per rule.
//! ```

/// Import the buffered line reader.
/// What:
///     `BufRead` is the trait for sources that can fill and consume a byte
///     buffer,
/// and `BufReader` wraps a reader such as `&UnixStream` so
///     `fill_buf` returns bytes currently available without blocking past them.
/// Why:
///     The live follower reads one available buffer per tick,
/// and `read_page`
///     consumes exactly the bytes it has read without growing a line string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: reading chunks from a stream with a buffer.
/// ```
use std::io::BufRead;
/// Import the buffering wrapper.
/// What:
///     `BufReader` wraps a stream and keeps an internal byte buffer for
///     `fill_buf` and `consume`.
/// Why:
///     Both the nonblocking follower and the bounded page reader need
///     `fill_buf` over a `UnixStream`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `Buffer` plus a position over a readable stream.
/// ```
use std::io::BufReader;
/// Import the would-block error kind.
/// What:
///     `ErrorKind::WouldBlock` is the error kind a nonblocking read returns
///     when no bytes are ready yet,
/// rather than an EOF or a real failure.
/// Why:
///     `Follower::poll` treats that as "no data this tick" so the service
///     thread can serve other work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `EAGAIN` / `EWOULDBLOCK` code on a nonblocking Node stream read.
/// ```
use std::io::ErrorKind;
/// Import the owned file descriptor wrapper.
/// What:
///     `OwnedFd` is an owned Unix file descriptor that closes itself when
///     dropped;
/// it is the sibling of the borrowed `BorrowedFd`.
/// Why:
///     `Pipe::start` turns one end of the socket pair into `Stdio` for the
///     child while keeping the other end in the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A `net.Socket` owns and closes its underlying descriptor.
/// ```
use std::os::fd::OwnedFd;
/// Import the Unix socket stream pair.
/// What:
///     `UnixStream` is one end of a Unix-domain socket;
/// `UnixStream::pair()`
///     creates two connected ends in one process.
/// Why:
///     journalctl writes JSON to its stdout,
/// which is one end of this pair,
/// and
///     the follower or page reader reads from the other end without reading the
///     child's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `net.Socket` over a Unix-domain socket pair.
/// ```
use std::os::unix::net::UnixStream;
/// Import the child process handle.
/// What:
///     `Child` is a spawned child process whose exit status and lifetime the
///     parent can wait on or kill.
/// Why:
///     `Pipe` keeps the journalctl child so `Drop` can stop an idle reader and
///     `poll` can see when a checking child exited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `ChildProcess` from `node:child_process`.
/// ```
use std::process::Child;
/// Import the command builder.
/// What:
///     `Command` builds a program invocation with its arguments,
/// working
///     directory and standard streams before it is spawned.
/// Why:
///     Every journalctl query builds its flags from the rule's unit and query
///     mode through this builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `spawnSync` / `spawn` arguments from `node:child_process`.
/// ```
use std::process::Command;
/// Import the standard stream configuration.
/// What:
///     `Stdio` chooses what a child process gets for stdin,
/// stdout or stderr:
///     a null device,
/// an inherited stream or a descriptor from this process.
/// Why:
///     journalctl needs no input and its stderr is discarded,
/// while stdout is
///     redirected into the socket pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `stdio: ['ignore', socket, 'ignore']` in `child_process.spawn`.
/// ```
use std::process::Stdio;
/// Import the duration and monotonic clock types.
/// What:
///     `Duration` is a span of time with its unit in the type,
/// and `Instant` is
///     a monotonic timestamp used to measure elapsed time without wall-clock jumps.
/// Why:
///     `LOOKUP_LIMIT` is a 30-second budget,
/// and each follower and page read
///     measures its own elapsed time from an `Instant`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()` for `Instant`; a number of milliseconds for `Duration`.
/// ```
use std::time::Duration;
/// Import the monotonic clock reading.
/// What:
///     `Instant` is a point on the monotonic clock that can be compared and
///     subtracted from another reading.
/// Why:
///     Timeouts must measure real elapsed time even if the wall clock changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// Import the single-row priority parser from the importer.
/// What:
///     `severity` turns one journal row's `PRIORITY` string into an index of
///     `LEVELS`,
/// refusing an unknown priority.
/// Why:
///     `preview` must decide KEEP or SKIP for each row with the same priority
///     check the importer uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { severity } from './import.ts';
/// ```
use super::import::severity;
/// Import the syslog priority table.
/// What:
///     `LEVELS` lists the priority names in numeric order from `emerg` to `debug`.
/// Why:
///     `follow_command` passes the rule's priority name to journalctl and
///     `preview` prints the name of each row's level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEVELS } from './rules.ts';
/// ```
use super::rules::LEVELS;
/// Import the saved rule record.
/// What:
///     `Source` is one configured journal rule with its unit,
/// priority,
/// cursor,
///     since time and targets already parsed.
/// Why:
///     `follow_command` and `Follower::start` build their journalctl invocation
///     from a rule's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Source } from './rules.ts';
/// ```
use super::rules::Source;
/// Import the microsecond-per-second divisor.
/// What:
///     `US_PER_SECOND` is the number of microseconds in one second.
/// Why:
///     `follow_command` turns the rule's `since_us` into the `--since=@seconds.microseconds`
///     spelling journalctl expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { US_PER_SECOND } from './rules.ts';
/// ```
use super::rules::US_PER_SECOND;
/// Import the parsed systemd unit selector.
/// What:
///     `Unit` is one exact service name and whether it belongs to the user or
///     system manager.
/// Why:
///     Each journalctl command selects a unit with its user flag and selector,
///     and `preview` and `original` compare rows against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Unit } from './rules.ts';
/// ```
use super::rules::Unit;
/// Import the error-context helper.
/// What:
///     `Context` is the `anyhow` trait whose `context` method adds a plain
///     message to a lower error,
/// such as a failed journalctl start or an
///     invalid JSON line.
/// Why:
///     Every journalctl failure must tell the person what stage failed while
///     preserving the underlying error's text.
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
///     Every reader operation returns this type so `?` can chain failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a function returns `T` or throws.
/// ```
use anyhow::Result;
/// Import the early-error macro.
/// What:
///     `bail!(message)` returns a fresh error from the current function,
/// like
///     `throw new Error(message)`.
/// Why:
///     A checking follower that times out and an unavailable original entry
///     must stop with an explicit message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `throw new Error(message);`.
/// ```
use anyhow::bail;
/// Import the condition-check macro.
/// What:
///     `ensure!(condition, message)` returns an error when the condition is
///     false,
/// like `if (!condition) throw new Error(message)`.
/// Why:
///     The reader checks that journalctl exited successfully and that no
///     partial JSON line was left at the end of a check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `if (!condition) throw new Error(message);`.
/// ```
use anyhow::ensure;
/// Import the JSON value type.
/// What:
///     `Value` is `serde_json`'s in-memory JSON tree holding one journalctl row.
/// Why:
///     `follow_command` returns rows as `Value` and `original` inspects a row's
///     `MESSAGE` and `__CURSOR` fields through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse(...)` produces this `any`-like JSON value.
/// ```
use serde_json::Value;

/// What:
///     The time budget for one journal lookup or page read.
///     `Duration` is Rust's typed span of time;
///     storing `from_secs(30)` keeps
///     the unit attached,
///     where a bare integer would be easy to misread as
///     milliseconds.
/// Why:
///     Reuses the per-query journal budget of the Garage alert reader,
///     `package/garage-file-sync/linux-client/src/alert-journal.ts`
///     (`JOURNAL_TIMEOUT_MS`);
///     a live follower can legitimately be silent for its whole lifetime,
///     so
///     only checking and one-off reads have a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOKUP_LIMIT = 30_000;
/// ```
pub(super) const LOOKUP_LIMIT: Duration = Duration::from_secs(30);

/// What:
///     Which journalctl query a follower is running:
///     `Check` verifies a saved cursor,
///     `Recover` starts again from the rule's time after a gap,
///     and `Follow` follows new entries from the start or a cursor.
/// Why:
///     `follow_command` and `Follower::start` change flags and exit handling
///     according to this mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Query = 'check' | 'recover' | 'follow';
/// ```
pub(super) enum Query {
    /// Verify that the saved cursor still points at the same entry;
    /// the child
    /// exits after delivering that page.
    Check,
    /// Start following again from the rule's configured time after a gap was
    /// recorded.
    Recover,
    /// Follow live journal entries,
    /// from a saved cursor when one exists or from
    /// the rule's time otherwise.
    Follow,
}

/// What:
///     Builds a journalctl command for one unit that prints JSON without paging,
///     selecting either the user or system manager and either only message and
///     unit fields or the priority and unit fields.
/// Why:
///     Every reader entry point needs the same base flags,
///     and asking only for
///     `MESSAGE` when the original entry is shown keeps the output small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function command(unit: Unit, original: boolean): Command
/// ```
fn command(
    unit: &Unit,
    original: bool,
) -> Command {
    let mut cmd = Command::new("journalctl");
    cmd.args(["--output=json", "--no-pager"])
        .arg(if unit.user { "--user" } else { "--system" })
        .arg(unit.selector());
    if original {
        cmd.args([
            "--all",
            "--output-fields=MESSAGE,_SYSTEMD_USER_UNIT,_SYSTEMD_UNIT",
        ]);
    } else {
        cmd.arg("--output-fields=PRIORITY,_SYSTEMD_USER_UNIT,_SYSTEMD_UNIT");
    }
    return cmd;
}

/// What:
///     Adds a cursor seek to `cmd`:
///     `--cursor=...` and `--lines=+1` so one
///     entry at or after the saved cursor is requested.
/// Why:
///     Seeking a cursor can return a nearby entry if the original has expired,
///     so the caller must compare the returned opaque cursor before using the
///     row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookup(cmd: Command, cursor: string): void {
///   cmd.arg(`--cursor=${cursor}`).arg('--lines=+1');
/// }
/// ```
fn lookup(
    cmd: &mut Command,
    cursor: &str,
) {
    // Seeking a cursor can return a nearby entry if the original has expired.
    // The caller must compare the returned opaque cursor before using the row.
    cmd.arg(format!("--cursor={cursor}")).arg("--lines=+1");
}

/// What:
///     Builds the journalctl command a follower runs for `source` and `query`:
///     a cursor seek for `Check`, or live following with `--follow --no-tail
///     --boot=all` and the rule's priority, after the saved cursor when
///     following with one or from `since_us` otherwise.
/// Why:
///     A saved cursor must be verified before trusting it, and following
///     otherwise filters to the current boot and could hide entries since it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function followCommand(source: Source, query: Query): Command
/// ```
pub(super) fn follow_command(
    source: &Source,
    query: &Query,
) -> Result<Command> {
    let mut cmd = command(&source.unit, false);
    if matches!(query, Query::Check) {
        lookup(
            &mut cmd,
            source
                .cursor
                .as_deref()
                .context("No saved journal cursor")?,
        );
        return Ok(cmd);
    }
    // Following otherwise filters to the current boot and can hide entries since the saved cursor.
    cmd.args(["--follow", "--no-tail", "--boot=all"])
        .arg(format!("--priority={}", LEVELS[source.priority]));
    if let (Query::Follow, Some(cursor)) = (query, &source.cursor) {
        cmd.arg(format!("--after-cursor={cursor}"));
    } else {
        // Inclusive for records sharing a microsecond. SQLite deduplicates by
        // cursor so repeated messages with distinct cursors remain distinct.
        let seconds = source.since_us / US_PER_SECOND;
        let fraction = source.since_us % US_PER_SECOND;
        cmd.arg(format!("--since=@{seconds}.{fraction:06}"));
    }
    return Ok(cmd);
}

/// What:
///     One running journalctl child and the parent end of the Unix socket
///     carrying its stdout JSON.
/// Why:
///     The child's stdout is redirected into a nonblocking socket so the
///     service can poll it without ever blocking on a silent journalctl.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pipe = { child: ChildProcess | null; stream: UnixSocket };
/// ```
struct Pipe {
    /// The journalctl child,
    /// or `None` once `Drop` has taken it to stop or
    /// reap it;
    /// `Option` makes that one-time move explicit.
    child: Option<Child>,
    /// The parent's nonblocking read end of the socket pair connected to the
    /// child's stdout.
    stream: UnixStream,
}

/// What:
///     Creating the socket pair and spawning journalctl into it,
///     and borrowing
///     the child for status checks.
/// Why:
///     The child must be redirected before spawning so its stdout is the socket
///     from birth,
///     and callers need the child handle to detect its exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `Pipe`.
/// ```
impl Pipe {
    /// What:
    ///     Creates a `UnixStream` pair,
    ///     spawns `cmd` with stdin null,
    ///     stdout the
    ///     child end of the pair and stderr null,
    ///     releases the parent's extra
    ///     copy of the child end,
    ///     and stores the child and read end.
    /// Why:
    ///     journalctl needs no input and its stderr would be noise;
    ///     dropping the
    ///     extra stdout writer lets the read end see EOF when the child exits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(cmd: Command): Pipe {
    ///   const [stream, output] = net.createServer-like socketPair();
    ///   const child = spawn(cmd, { stdio: ['ignore', output, 'ignore'] });
    ///   return { child, stream };
    /// }
    /// ```
    fn start(cmd: &mut Command) -> Result<Self> {
        let (stream, output) = UnixStream::pair()?;
        let child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(output)))
            .stderr(Stdio::null())
            .spawn()
            .context("Could not start journalctl. Check that it is installed and accessible")?;
        // Command also holds a writer until the next redirection or drop.
        cmd.stdout(Stdio::null());
        return Ok(Self {
            child: Some(child),
            stream,
        });
    }

    /// What:
    ///     Returns a mutable reference to the still-running child,
    ///     or an error
    ///     if `Drop` already took it.
    /// Why:
    ///     `poll` and `read_page` check the child's exit status while the pipe
    ///     is alive,
    ///     and a missing child means the reader has stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// child(): ChildProcess { if (!this.child) throw new Error('The journal reader has stopped'); return this.child; }
    /// ```
    fn child(&mut self) -> Result<&mut Child> {
        return self
            .child
            .as_mut()
            .context("The journal reader has stopped");
    }
}

/// What:
///     Stopping the journalctl child when its `Pipe` is dropped.
/// Why:
///     An idle reader could otherwise survive a rule removal indefinitely;
///     the
///     drop tries a nonblocking wait first,
///     kills the child if still running,
///     and waits on it in a detached thread so a child blocked in disk I/O
///     does not hold up the service thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `finally` / cleanup of a `Pipe` value: if still running, kill and reap it in the background.
/// ```
impl Drop for Pipe {
    /// What:
    ///     Takes the child out of the pipe,
    ///     returns if it already exited,
    ///     otherwise kills it and waits for it on a background thread.
    /// Why:
    ///     Dropping a rule's follower must end its journalctl process without
    ///     blocking the service loop on a stuck child.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: destructor of a disposable object.
    /// ```
    fn drop(&mut self) {
        // An idle reader could otherwise survive a rule removal indefinitely.
        // kill acts on this child alone, even when a stop races its normal exit.
        if let Some(mut child) = self.child.take() {
            if let Ok(Some(_)) = child.try_wait() {
                return;
            }
            let _ = child.kill();
            // A child blocked in disk I/O may take time to exit after a kill.
            // Keep that wait off the thread serving the inbox.
            let _ = std::thread::Builder::new().spawn(move || {
                let _ = child.wait();
            });
        }
    }
}

/// What:
///     One live journal reader for a configured rule:
///     its pipe,
///     the unfinished
///     JSON bytes carried between ticks,
///     when it started and whether it is
///     checking a saved cursor or following live.
/// Why:
///     A journalctl line can arrive split across reads,
///     and a checking follower
///     needs its start time for the lookup deadline while a live follower
///     remembers `live_since` to keep older entries quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Follower = {
///   pipe: Pipe; partial: Uint8Array; started: number; checking: boolean; liveSince: number;
/// };
/// ```
pub(super) struct Follower {
    /// The child process and its nonblocking JSON stream.
    pipe: Pipe,
    /// Bytes of an unfinished JSON line left from earlier ticks;
    /// an empty
    /// `Vec<u8>` is a growable byte buffer,
    /// the sibling of a fixed `[u8; N]`.
    partial: Vec<u8>,
    /// The monotonic time the follower was created,
    /// used for the checking
    /// deadline.
    started: Instant,
    /// True while this follower is verifying a saved cursor and should exit
    /// after one page;
    /// read by the importer to choose `resume`.
    pub(super) checking: bool,
    /// Microseconds since the Unix epoch when the follower started;
    /// entries
    /// before it are imported quietly without routing.
    pub(super) live_since: i64,
}

/// What:
///     Creating and polling a `Follower`.
/// Why:
///     The importer starts a follower in the mode its rule needs and polls it
///     once per service tick without blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of `Follower`.
/// ```
impl Follower {
    /// What:
    ///     Builds the command for `source` and `query` and spawns a follower
    ///     from it,
    ///     passing `checking = matches!(query, Query::Check)` and the
    ///     given `live_since`.
    /// Why:
    ///     The importer starts a checking follower for a rule with a saved
    ///     cursor and a following follower otherwise,
    ///     both from one entry point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(source: Source, query: Query, liveSince: number): Follower
    /// ```
    pub(super) fn start(
        source: &Source,
        query: Query,
        live_since: i64,
    ) -> Result<Self> {
        let mut cmd = follow_command(source, &query)?;
        return Self::spawn(&mut cmd, matches!(query, Query::Check), live_since);
    }

    /// What:
    ///     Wraps an already built command in a pipe,
    ///     sets its stream
    ///     nonblocking,
    ///     and records the start time,
    ///     empty partial buffer,
    ///     checking flag and `live_since`.
    /// Why:
    ///     Tests call it with a fake journalctl command,
    ///     and `start` delegates
    ///     the common spawn step here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawn(cmd: Command, checking: boolean, liveSince: number): Follower
    /// ```
    pub(super) fn spawn(
        cmd: &mut Command,
        checking: bool,
        live_since: i64,
    ) -> Result<Self> {
        let pipe = Pipe::start(cmd)?;
        pipe.stream.set_nonblocking(true)?;
        return Ok(Self {
            pipe,
            partial: Vec::new(),
            started: Instant::now(),
            checking,
            live_since,
        });
    }

    /// What:
    ///     Reads at most one bufferful of journal JSON from the nonblocking
    ///     stream,
    ///     joins it with bytes left from earlier ticks,
    ///     parses each
    ///     complete newline-terminated row,
    ///     and returns `None` when no data is
    ///     ready yet.
    ///     A checking follower that exceeds `LOOKUP_LIMIT` fails,
    ///     and a checking child that exited successfully with no partial line
    ///     returns an empty batch.
    /// Why:
    ///     Taking one bufferful per tick lets a busy journal not starve commands
    ///     or the other followers,
    ///     and preserving unfinished JSON across ticks
    ///     keeps split lines intact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// poll(): any[][] | null
    /// ```
    /// Take at most one bufferful per tick,
    /// so a busy journal cannot starve
    /// commands or the other followers.
    /// Preserve unfinished JSON across ticks.
    pub(super) fn poll(&mut self) -> Result<Option<Vec<Value>>> {
        if self.checking && self.started.elapsed() >= LOOKUP_LIMIT {
            bail!("Timed out checking the saved journal entry");
        }
        let mut input = BufReader::new(&self.pipe.stream);
        let bytes = match input.fill_buf() {
            Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(None),
            result => result?,
        };
        if bytes.is_empty() {
            let Some(status) = self.pipe.child()?.try_wait()? else {
                return Ok(None);
            };
            ensure!(
                self.checking && status.success(),
                "journalctl stopped ({status})"
            );
            ensure!(self.partial.is_empty(), "Incomplete journal entry");
            return Ok(Some(Vec::new()));
        }
        let mut batch = Vec::new();
        for part in bytes.split_inclusive(|&byte| return byte == b'\n') {
            self.partial.extend_from_slice(part);
            if self.partial.ends_with(b"\n") {
                batch.push(serde_json::from_slice(&self.partial).context("Invalid journal JSON")?);
                self.partial.clear();
            }
        }
        return Ok((!batch.is_empty()).then_some(batch));
    }
}

/// What:
///     Runs one short-lived journalctl command and collects its JSON rows,
///     reading stdout until EOF within `LOOKUP_LIMIT` and then waiting for the
///     child to exit within the same deadline,
///     refusing a nonzero exit or
///     invalid JSON.
/// Why:
///     `preview` and `show` wait for one page on a worker thread,
///     and a stuck
///     journalctl must not hang that thread forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPage(cmd: Command): any[]
/// ```
pub(super) fn read_page(cmd: &mut Command) -> Result<Vec<Value>> {
    let mut pipe = Pipe::start(cmd)?;
    let started = Instant::now();
    let mut bytes = Vec::new();
    let mut input = BufReader::new(&pipe.stream);
    loop {
        let left = LOOKUP_LIMIT
            .checked_sub(started.elapsed())
            .context("Timed out reading journalctl")?;
        pipe.stream.set_read_timeout(Some(left))?;
        let part = input
            .fill_buf()
            .context("Could not read the requested page from journalctl")?;
        if part.is_empty() {
            break;
        }
        bytes.extend_from_slice(part);
        let consumed = part.len();
        input.consume(consumed);
    }
    let status = loop {
        if let Some(exit) = pipe.child()?.try_wait()? {
            break exit;
        }
        // stdout can close a little before exit. Back off from the measured
        // command duration and keep the same deadline even for a stuck child.
        let elapsed = started.elapsed();
        let left = LOOKUP_LIMIT
            .checked_sub(elapsed)
            .context("Timed out waiting for journalctl to exit")?;
        std::thread::park_timeout(elapsed.min(left));
    };
    ensure!(
        status.success(),
        "journalctl exited with {status}. Check access to the selected journal"
    );
    return serde_json::Deserializer::from_slice(&bytes)
        .into_iter::<Value>()
        .collect::<serde_json::Result<_>>()
        .context("Invalid journal JSON");
}

/// What:
///     Answers `aw journal preview`:
///     reads journalctl's own default reverse
///     page,
///     keeps rows of this unit,
///     and prints `KEEP` or `SKIP` with the
///     unit name and row priority against the requested threshold.
/// Why:
///     A person can see which recent entries a rule would import before saving
///     any posts,
///     without writing anything to the wall database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preview(unit: Unit, priority: number): string
/// ```
pub(super) fn preview(
    unit: &Unit,
    priority: usize,
) -> Result<String> {
    // --lines without a count uses journalctl's own default page size.
    let rows = read_page(command(unit, false).args(["--lines", "--reverse"]))?;
    let mut output = Vec::new();
    for row in rows {
        if !unit.matches(&row) {
            continue;
        }
        let level = severity(&row)?;
        let verdict = if level <= priority { "KEEP" } else { "SKIP" };
        output.push(format!("{verdict} {} {}", unit.name, LEVELS[level]));
    }
    output.push("Preview only. No posts saved.".to_owned());
    return Ok(output.join("\n"));
}

/// What:
///     Answers `aw journal show POST_ID`:
///     seeks the saved cursor,
///     reads the
///     single original row and returns its message after terminal controls are
///     removed.
/// Why:
///     A journal summary post stores an empty body and shows the original log
///     line on demand through this lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(unit: Unit, cursor: string): string
/// ```
pub(super) fn show(
    unit: &Unit,
    cursor: &str,
) -> Result<String> {
    let mut cmd = command(unit, true);
    lookup(&mut cmd, cursor);
    return original(&read_page(&mut cmd)?, unit, cursor);
}

/// What:
///     Finds the first row matching `unit` and `cursor` and returns its
///     `MESSAGE` as text:
///     a JSON string is kept,
///     a JSON array of bytes is
///     decoded as UTF-8,
///     and control characters other than newline and tab are
///     stripped.
///     A missing row fails with the summary-stays message.
/// Why:
///     journalctl can seek to a neighbor or return binary bytes,
///     and log text
///     must not inject terminal escapes into the reader's terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function original(rows: any[], unit: Unit, cursor: string): string
/// ```
pub(super) fn original(
    rows: &[Value],
    unit: &Unit,
    cursor: &str,
) -> Result<String> {
    let Some(row) = rows.first().filter(|row| {
        return unit.matches(row) && row["__CURSOR"].as_str() == Some(cursor);
    }) else {
        bail!("Original journal entry unavailable. Its summary remains in the inbox");
    };
    let message = match &row["MESSAGE"] {
        Value::String(text) => text.clone(),
        Value::Array(bytes) => {
            let raw = bytes
                .iter()
                .map(|n| -> Result<u8> {
                    return Ok(u8::try_from(n.as_u64().context("Invalid journal byte")?)?);
                })
                .collect::<Result<Vec<_>>>()?;
            String::from_utf8_lossy(&raw).into_owned()
        }
        _ => bail!("Original journal message unavailable"),
    };
    // Keep line breaks but never send terminal control sequences from logs.
    return Ok(message
        .chars()
        .filter(|&c| return !c.is_control() || matches!(c, '\n' | '\t'))
        .collect());
}

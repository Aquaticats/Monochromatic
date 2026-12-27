//! Journal queries.
//! Follow and bookmark verification never wait for a line
//! on the service thread.
//! The explicit local reads ask for one page at most.

use std::io::{
    BufRead,
    BufReader,
    ErrorKind,
};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

use anyhow::{
    Context,
    Result,
    bail,
    ensure,
};
use serde_json::Value;

use super::{
    LEVELS,
    Source,
    US_PER_SECOND,
    Unit,
    severity,
};

// Reuse the per-query journal budget of the Garage alert reader,
// package/garage-file-sync/linux-client/src/alert-journal.ts (JOURNAL_TIMEOUT_MS).
// A live follower can legitimately be silent for its whole lifetime.
pub(super) const LOOKUP_LIMIT: Duration = Duration::from_secs(30);

pub(super) enum Query {
    Check,
    Recover,
    Follow,
}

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

fn lookup(
    cmd: &mut Command,
    cursor: &str,
) {
    // Seeking a cursor can return a nearby entry if the original has expired.
    // The caller must compare the returned opaque cursor before using the row.
    cmd.arg(format!("--cursor={cursor}")).arg("--lines=+1");
}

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

struct Pipe {
    child: Option<Child>,
    stream: UnixStream,
}

impl Pipe {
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

    fn child(&mut self) -> Result<&mut Child> {
        return self
            .child
            .as_mut()
            .context("The journal reader has stopped");
    }
}

impl Drop for Pipe {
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

pub(super) struct Follower {
    pipe: Pipe,
    partial: Vec<u8>,
    started: Instant,
    pub(super) checking: bool,
    pub(super) live_since: i64,
}

impl Follower {
    pub(super) fn start(
        source: &Source,
        query: Query,
        live_since: i64,
    ) -> Result<Self> {
        let mut cmd = follow_command(source, &query)?;
        return Self::spawn(&mut cmd, matches!(query, Query::Check), live_since);
    }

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

pub(super) fn show(
    unit: &Unit,
    cursor: &str,
) -> Result<String> {
    let mut cmd = command(unit, true);
    lookup(&mut cmd, cursor);
    return original(&read_page(&mut cmd)?, unit, cursor);
}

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

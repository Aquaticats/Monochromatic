//! What:
//! One real interactive PowerShell session on a pseudo-terminal,
//! with a small terminal responder so PSReadLine can draw.
//! Why:
//! The PowerShell hook's prompt refresh and its key bindings only show in an
//! interactive shell with a controlling terminal,
//! and no fixture may touch the account's own home.

/// What:
/// `std::fs` gives the fixture its files and descriptors.
/// Why:
/// The pseudo-terminal master and slave become files the reader and writer use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `Read` reads the pty master and `Write` writes replies and typed input.
/// Why:
/// The reader thread copies terminal output and answers cursor queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams carry read and write methods in Node.
/// ```
use std::io::{
    Read,
    Write,
};
/// What:
/// `OwnedFd` owns one descriptor,
/// `BorrowedFd` lends one and `AsRawFd` gives its number.
/// Why:
/// The pseudo-terminal sides are descriptors and the child needs the slave number before exec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: descriptors are plain numbers in Node.
/// ```
use std::os::fd::{
    AsRawFd,
    BorrowedFd,
    OwnedFd,
};
/// What:
/// `CommandExt` adds `pre_exec`,
/// code that runs in the child between fork and exec.
/// Why:
/// pwsh needs its own session and controlling terminal for PSReadLine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::CommandExt;
/// What:
/// `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
/// The fixture passes borrowed folders and receives the profile path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Child` is a started process,
/// `Command` describes it and `Stdio` chooses its streams.
/// Why:
/// The session starts pwsh with the slave descriptor as all three streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};
/// What:
/// `Arc` shares one reference-counted value across threads.
/// Why:
/// The reader thread updates the last answered cursor query and the test reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one event loop shares values across async work.
/// ```
use std::sync::Arc;
/// What:
/// `AtomicU64` is a 64-bit whole number changed safely from two threads.
/// Why:
/// The reader records the output offset of the last cursor query without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: values are shared in one thread in JS.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// What:
/// `mpsc` is a one-way queue,
/// `Receiver` its reading end and `RecvTimeoutError` its wait result.
/// Why:
/// The reader thread hands terminal bytes to the test with a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel serves this role.
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
};
/// What:
/// `std::thread::spawn` starts a function beside the caller.
/// Why:
/// Reading the pseudo-terminal blocks while the test waits with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// What:
/// `Duration` is a span of time and `Instant` a monotonic moment.
/// Why:
/// Every wait for terminal output has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now and setTimeout use milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `rustix::pty` opens the master and slave sides of a pseudo-terminal.
/// Why:
/// An interactive PowerShell needs a real controlling terminal for PSReadLine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node call; a native addon or a pty library would do this.
/// ```
use rustix::pty::{
    OpenptFlags,
    grantpt,
    ioctl_tiocgptpeer,
    openpt,
    unlockpt,
};
/// What:
/// `rustix::termios` sets a terminal's window size.
/// Why:
/// PSReadLine divides by the width it reads from the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call for a raw descriptor's window size.
/// ```
use rustix::termios::{
    Winsize,
    tcsetwinsize,
};

/// What:
/// A span used for every bounded wait.
/// Why:
/// A poll loop pauses briefly instead of spinning while it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL = 10;
/// ```
const POLL: Duration = Duration::from_millis(10);

/// What:
/// The most a test waits for one answer of PowerShell.
/// Why:
/// A test goes on as soon as the answer is there,
/// so only one that never comes costs all of it.
/// On 2026-12-27 two seconds were too few for the question about the cursor
/// on a computer whose programs waited for the disk almost half of the time:
/// the test then typed too early,
/// and PowerShell lost the Enter key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MOST_WAIT_MS = 120_000;
/// ```
pub const MOST_WAIT: Duration = Duration::from_secs(120);

/// One running interactive PowerShell session whose terminal bytes can be read.
pub struct PwshSession {
    child: Child,
    writer: Option<fs::File>,
    receiver: Receiver<Vec<u8>>,
    collected: Vec<u8>,
    waited: bool,
    last_query_offset: Arc<AtomicU64>,
}

impl PwshSession {
    /// Starts pwsh on a fresh pseudo-terminal in `folder` with the given environment.
    pub fn start(
        program: &str,
        environment: &[(String, String)],
        folder: &Path,
        columns: u16,
    ) -> PwshSession {
        let master: OwnedFd =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
                .expect("open pseudo-terminal master");
        grantpt(&master).expect("grant pseudo-terminal");
        unlockpt(&master).expect("unlock pseudo-terminal");
        let slave: OwnedFd = ioctl_tiocgptpeer(&master, OpenptFlags::RDWR | OpenptFlags::NOCTTY)
            .expect("open pseudo-terminal slave");
        let winsize: Winsize = Winsize {
            ws_row: 30,
            ws_col: columns,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        tcsetwinsize(&master, winsize).expect("set pseudo-terminal size");
        let master_file: fs::File = fs::File::from(master);
        let master_writer: fs::File = master_file.try_clone().expect("clone pty master");
        let reply_writer: fs::File = master_file.try_clone().expect("clone pty master replies");
        let slave_in: fs::File = fs::File::from(slave.try_clone().expect("clone pty slave input"));
        let slave_out: fs::File =
            fs::File::from(slave.try_clone().expect("clone pty slave output"));
        let slave_err: fs::File = fs::File::from(slave);
        let controlling_slave: OwnedFd = slave_in
            .try_clone()
            .expect("duplicate pty slave for controlling terminal")
            .into();
        let controlling_number: i32 = controlling_slave.as_raw_fd();
        let mut command: Command = Command::new(program);
        command.arg("-NoLogo");
        command.env_clear();
        for (name, value) in environment {
            command.env(name, value);
        }
        command.current_dir(folder);
        command.stdin(Stdio::from(slave_in));
        command.stdout(Stdio::from(slave_out));
        command.stderr(Stdio::from(slave_err));
        unsafe {
            command.pre_exec(move || {
                rustix::process::setsid().map_err(std::io::Error::from)?;
                let controlling: BorrowedFd<'_> = BorrowedFd::borrow_raw(controlling_number);
                rustix::process::ioctl_tiocsctty(controlling).map_err(std::io::Error::from)?;
                return Ok(());
            });
        }
        let child: Child = command.spawn().expect("start pwsh on a pseudo-terminal");
        std::mem::drop(controlling_slave);
        let (sender, receiver): (mpsc::Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let last_query_offset: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
        let offsets_for_reader: Arc<AtomicU64> = Arc::clone(&last_query_offset);
        thread::spawn(move || {
            let mut reader: fs::File = master_file;
            let mut responder: TerminalResponder = TerminalResponder::new(columns);
            let mut buffer: [u8; 4096] = [0; 4096];
            let mut stream_offset: u64 = 0;
            let mut carry: Vec<u8> = Vec::new();
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        let chunk: Vec<u8> = buffer[..count].to_vec();
                        let chunk_start: u64 = stream_offset;
                        let carry_len: u64 = carry.len() as u64;
                        let mut scanned: Vec<u8> = carry.clone();
                        scanned.extend_from_slice(&chunk);
                        let base: u64 = chunk_start.saturating_sub(carry_len);
                        let mut last_query_end: u64 = 0;
                        if scanned.len() >= 4 {
                            for index in 0..=(scanned.len() - 4) {
                                if &scanned[index..index + 4] == b"\x1b[6n" {
                                    let query_end: u64 = base + (index + 4) as u64;
                                    if query_end > last_query_end {
                                        last_query_end = query_end;
                                    }
                                }
                            }
                        }
                        carry = scanned[scanned.len().saturating_sub(3)..].to_vec();
                        stream_offset += chunk.len() as u64;
                        let reply: Vec<u8> = responder.feed(&chunk);
                        if !reply.is_empty() {
                            let mut writer = &reply_writer;
                            let _ = writer.write_all(&reply);
                            let _ = writer.flush();
                        }
                        if last_query_end > 0 {
                            offsets_for_reader.fetch_max(last_query_end, Ordering::Relaxed);
                        }
                        if sender.send(chunk).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        return PwshSession {
            child,
            writer: Some(master_writer),
            receiver,
            collected: Vec::new(),
            waited: false,
            last_query_offset,
        };
    }

    /// Writes text to the terminal input exactly as given.
    pub fn send(
        &mut self,
        text: &str,
    ) {
        let Some(writer) = self.writer.as_mut() else {
            panic!("write to a finished pwsh session");
        };
        writer
            .write_all(text.as_bytes())
            .expect("write to pseudo-terminal");
        writer.flush().expect("flush pseudo-terminal input");
    }

    /// Writes one line followed by a carriage return,
    /// as Enter does.
    pub fn send_line(
        &mut self,
        line: &str,
    ) {
        self.send(&format!("{line}\r"));
    }

    /// Waits until bytes after `start` contain `needle` and returns the index after it.
    pub fn wait_for_bytes_after(
        &mut self,
        label: &str,
        start: usize,
        needle: &[u8],
        limit: Duration,
    ) -> usize {
        let deadline: Instant = Instant::now() + limit;
        loop {
            if let Some(offset) = find_bytes(&self.collected[start..], needle) {
                return start + offset + needle.len();
            }
            if Instant::now() >= deadline {
                panic!(
                    "timed out waiting for {label}; collected: {}",
                    String::from_utf8_lossy(&self.collected)
                );
            }
            match self.receiver.recv_timeout(POLL) {
                Ok(chunk) => self.collected.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    if let Some(offset) = find_bytes(&self.collected[start..], needle) {
                        return start + offset + needle.len();
                    }
                    panic!(
                        "terminal closed while waiting for {label}; collected: {}",
                        String::from_utf8_lossy(&self.collected)
                    );
                }
            }
        }
    }

    /// Waits until the collected bytes contain `needle` and returns the index after it.
    pub fn wait_for_bytes(
        &mut self,
        label: &str,
        needle: &[u8],
        limit: Duration,
    ) -> usize {
        return self.wait_for_bytes_after(label, 0, needle, limit);
    }

    /// Collects arriving bytes until the terminal has been quiet for `quiet`,
    /// bounded by `limit`.
    /// Why:
    /// PSReadLine may still ask the terminal for the cursor after it drew a prompt,
    /// and typed input sent before that answer would be read as the answer.
    pub fn wait_until_quiet(
        &mut self,
        quiet: Duration,
        limit: Duration,
    ) {
        let deadline: Instant = Instant::now() + limit;
        loop {
            let left: Duration = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            match self.receiver.recv_timeout(quiet.min(left)) {
                Ok(chunk) => self.collected.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout) => return,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Collects more terminal bytes for `duration`.
    pub fn collect_for(
        &mut self,
        duration: Duration,
    ) {
        let deadline: Instant = Instant::now() + duration;
        while Instant::now() < deadline {
            match self.receiver.recv_timeout(POLL) {
                Ok(chunk) => self.collected.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    /// Borrows every byte collected so far.
    pub fn collected(&self) -> &[u8] {
        return &self.collected;
    }

    /// Waits for a cursor-position query that ends after `position` in the output stream,
    /// then for the terminal to be quiet.
    /// Why:
    /// PSReadLine sends a cursor-position query right after a prompt;
    /// typed input sent before that query is answered can be read as its answer.
    pub fn wait_for_query_after_position(
        &mut self,
        position: usize,
        limit: Duration,
    ) {
        let deadline: Instant = Instant::now() + limit;
        let position_number: u64 = position as u64;
        while self.last_query_offset.load(Ordering::Relaxed) <= position_number {
            // Typing without that question is what loses keys,
            // so the test ends here with the reason.
            assert!(
                Instant::now() < deadline,
                "PowerShell did not ask for the cursor after its prompt; collected: {}",
                String::from_utf8_lossy(&self.collected)
            );
            match self.receiver.recv_timeout(Duration::from_millis(2)) {
                Ok(chunk) => self.collected.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        self.wait_until_quiet(Duration::from_millis(15), Duration::from_millis(200));
    }

    /// Borrows the number of bytes collected so far.
    pub fn collected_len(&self) -> usize {
        return self.collected.len();
    }

    /// Ends the session with `exit`,
    /// or kills it after the deadline,
    /// and returns its bytes.
    pub fn finish(mut self) -> Vec<u8> {
        self.wait_until_quiet(Duration::from_millis(15), Duration::from_millis(300));
        self.send_line("exit");
        let deadline: Instant = Instant::now() + Duration::from_secs(5);
        let mut exited: bool = false;
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) => {
                    exited = true;
                    break;
                }
                Ok(None) => thread::sleep(POLL),
                Err(_) => break,
            }
        }
        if !exited {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        let _closed: Option<fs::File> = self.writer.take();
        self.collect_for(Duration::from_millis(50));
        self.waited = true;
        return self.collected.clone();
    }
}

impl Drop for PwshSession {
    fn drop(&mut self) {
        if self.waited {
            return;
        }
        let _closed: Option<fs::File> = self.writer.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Finds the first position of `needle` inside `haystack`.
pub fn find_bytes(
    haystack: &[u8],
    needle: &[u8],
) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    let last_start: usize = haystack.len() - needle.len();
    for start in 0..=last_start {
        if &haystack[start..start + needle.len()] == needle {
            return Some(start);
        }
    }
    return None;
}

/// Tracks the terminal cursor and answers cursor-position queries.
struct TerminalResponder {
    row: u32,
    col: u32,
    saved_row: u32,
    saved_col: u32,
    columns: u32,
    state: ResponderState,
    parameters: Vec<u8>,
}

/// Where the responder is in an escape sequence.
enum ResponderState {
    Text,
    Escape,
    Csi,
    Osc,
    OscEscape,
}

impl TerminalResponder {
    /// Makes a responder for a terminal of the given width.
    fn new(columns: u16) -> TerminalResponder {
        return TerminalResponder {
            row: 1,
            col: 1,
            saved_row: 1,
            saved_col: 1,
            columns: u32::from(columns),
            state: ResponderState::Text,
            parameters: Vec::new(),
        };
    }

    /// Feeds one read's bytes and returns cursor replies.
    fn feed(
        &mut self,
        bytes: &[u8],
    ) -> Vec<u8> {
        let mut replies: Vec<u8> = Vec::new();
        for byte in bytes {
            self.step(*byte, &mut replies);
        }
        return replies;
    }

    /// Handles one byte according to the state.
    fn step(
        &mut self,
        byte: u8,
        replies: &mut Vec<u8>,
    ) {
        match self.state {
            ResponderState::Escape => match byte {
                b'[' => {
                    self.parameters.clear();
                    self.state = ResponderState::Csi;
                }
                b']' => {
                    self.state = ResponderState::Osc;
                }
                b'7' => {
                    self.saved_row = self.row;
                    self.saved_col = self.col;
                    self.state = ResponderState::Text;
                }
                b'8' => {
                    self.row = self.saved_row;
                    self.col = self.saved_col;
                    self.state = ResponderState::Text;
                }
                _ => {
                    self.state = ResponderState::Text;
                }
            },
            ResponderState::Csi => {
                if (0x40..=0x7e).contains(&byte) {
                    self.finish_csi(byte, replies);
                    self.state = ResponderState::Text;
                } else {
                    self.parameters.push(byte);
                }
            }
            ResponderState::Osc => {
                if byte == 0x07 {
                    self.state = ResponderState::Text;
                } else if byte == 0x1b {
                    self.state = ResponderState::OscEscape;
                }
            }
            ResponderState::OscEscape => {
                if byte == b'\\' {
                    self.state = ResponderState::Text;
                } else {
                    self.state = ResponderState::Osc;
                }
            }
            ResponderState::Text => match byte {
                0x1b => self.state = ResponderState::Escape,
                b'\r' => self.col = 1,
                b'\n' => self.row = (self.row + 1).min(30),
                0x08 => self.col = self.col.saturating_sub(1).max(1),
                b'\t' => {
                    let step: u32 = 8 - ((self.col - 1) % 8);
                    self.col = (self.col + step).min(self.columns.max(1));
                }
                0x20..=0x7e => self.advance_cell(),
                0x80..=0xbf => {}
                _ => self.advance_cell(),
            },
        }
    }

    /// Moves the cursor one cell right,
    /// wrapping at the right edge.
    fn advance_cell(&mut self) {
        if self.col >= self.columns.max(1) {
            self.col = 1;
            self.row = (self.row + 1).min(30);
        } else {
            self.col += 1;
        }
    }

    /// Applies one complete CSI escape sequence and answers a cursor-position query.
    fn finish_csi(
        &mut self,
        final_byte: u8,
        replies: &mut Vec<u8>,
    ) {
        let parameters: String = String::from_utf8_lossy(&self.parameters).into_owned();
        if parameters.starts_with('?') {
            return;
        }
        let numbers: Vec<Option<u32>> = parameters
            .split(';')
            .map(|part| return part.parse::<u32>().ok())
            .collect();
        let first: u32 = numbers
            .first()
            .and_then(|value| return *value)
            .unwrap_or(1)
            .max(1);
        match final_byte {
            b'A' => self.row = self.row.saturating_sub(first).max(1),
            b'B' => self.row = (self.row + first).min(30),
            b'C' => self.col = (self.col + first).min(self.columns.max(1)),
            b'D' => self.col = self.col.saturating_sub(first).max(1),
            b'H' | b'f' => {
                let row: u32 = numbers
                    .first()
                    .and_then(|value| return *value)
                    .unwrap_or(1)
                    .max(1)
                    .min(30);
                let column: u32 = numbers
                    .get(1)
                    .and_then(|value| return *value)
                    .unwrap_or(1)
                    .max(1)
                    .min(self.columns.max(1));
                self.row = row;
                self.col = column;
            }
            b'G' => self.col = first.min(self.columns.max(1)),
            b'd' => self.row = first.min(30),
            b'J' => {
                if parameters.is_empty() || parameters == "2" || parameters == "3" {
                    self.row = 1;
                    self.col = 1;
                }
            }
            b'n' if parameters == "6" => {
                replies.extend_from_slice(format!("\x1b[{};{}R", self.row, self.col).as_bytes());
            }
            _ => {}
        }
    }
}

/// Quotes one path in single quotes for a PowerShell command line.
pub fn quote_pwsh_path(path: &Path) -> String {
    return format!("'{}'", path.display().to_string().replace('\'', "''"));
}

/// Writes the profile of one fixture so PowerShell starts with the chosen prelude and hook.
pub fn write_profile(
    fixture_home: &Path,
    prelude: &str,
    hook_text: &str,
) -> PathBuf {
    let folder: PathBuf = fixture_home.join(".config").join("powershell");
    fs::create_dir_all(&folder).expect("make PowerShell profile folder");
    let profile: PathBuf = folder.join("Microsoft.PowerShell_profile.ps1");
    let normalization: &str = "$__test_pshome = $PSHOME\n$__test_parts = $env:PATH.Split([char][System.IO.Path]::PathSeparator)\n$__test_kept = [System.Collections.Generic.List[string]]::new()\nforeach ($__test_entry in $__test_parts) { if (-not [string]::Equals($__test_entry, $__test_pshome, [System.StringComparison]::Ordinal)) { $__test_kept.Add($__test_entry) } }\n$env:PATH = [string]::Join([string][System.IO.Path]::PathSeparator, $__test_kept.ToArray())\n";
    let marker_wrapper: &str = "$__test_previous_prompt = (Get-Command prompt -CommandType Function -ErrorAction SilentlyContinue).ScriptBlock\nfunction global:__test_call_previous_prompt {\n  param([bool]$__test_ok, $__test_code)\n  if ($null -eq $__test_code) { $global:LASTEXITCODE = $null } else { $global:LASTEXITCODE = $__test_code }\n  if (-not $__test_ok) { Write-Error 'The last command failed.' -ErrorAction Ignore } else { $null = $true }\n  return (& $__test_previous_prompt)\n}\nfunction global:prompt {\n  $__test_ok = $?\n  $__test_code = $LASTEXITCODE\n  $__test_out = ''\n  try { $__test_out = __test_call_previous_prompt $__test_ok $__test_code } catch { }\n  return ([string]$__test_out + \"`n@@PWSH_READY@@`n\")\n}\n";
    fs::write(
        &profile,
        format!("{normalization}{prelude}\n{hook_text}\n{marker_wrapper}"),
    )
    .expect("write PowerShell profile");
    return profile;
}

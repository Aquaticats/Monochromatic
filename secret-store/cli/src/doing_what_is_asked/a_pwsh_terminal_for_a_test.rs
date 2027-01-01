#![allow(dead_code)]
//! What:
//! A real interactive PowerShell on a pseudo-terminal with its own home folder.
//! Why:
//! A hook that runs before each command can only be proven where PSReadLine,
//! a controlling terminal and a real prompt are there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/pwsh-terminal.ts
//! export function pwshBinary(): string;
//! export class PwshTerminal { sendLine(line: string): void;
//! waitFor(label: string,
//! start: number,
//! needle: Uint8Array): number }
//! ```

/// Import the file functions.
/// What:
/// `fs` creates its own home folder,
/// writes the profile and reads nothing of this computer.
/// Why:
/// The test's PowerShell must never read or change the account's own profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync,
/// writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the reading and writing traits.
/// What:
/// `Read` and `Write` move bytes between the test and the pseudo-terminal.
/// Why:
/// The test types lines and reads what PowerShell prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams carry these methods in Node.
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the descriptor types and raw descriptor access.
/// What:
/// `OwnedFd` owns a terminal descriptor,
/// `BorrowedFd` lends it and `AsRawFd` reads its number.
/// Why:
/// The child needs the slave descriptor as its controlling terminal.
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

/// Import the pre-exec extension.
/// What:
/// `CommandExt` adds the `pre_exec` hook that runs between fork and exec.
/// Why:
/// The child has to start its own session and take the slave as its controlling terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::CommandExt;

/// Import the path types.
/// What:
/// `Path` borrows a path and `PathBuf` owns one.
/// Why:
/// Fixtures take borrowed folders and return owned paths for files they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import starting another program and its streams.
/// What:
/// `Child` is a started program,
/// `Command` describes it and `Stdio` picks its streams.
/// Why:
/// The test starts the real pwsh on the pseudo-terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn,
/// type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import a channel between the reader thread and the test.
/// What:
/// `mpsc::channel` makes a one-way queue,
/// `Receiver` reads it and `RecvTimeoutError` tells why a wait ended.
/// Why:
/// Reading a terminal blocks,
/// so one thread reads while the test waits with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in,
/// so there is nothing to import: MessageChannel serves this role.
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
};

/// Import the thread starter.
/// What:
/// `thread::spawn` runs a function beside the caller in this process.
/// Why:
/// The terminal's output is read while the test types and waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import time spans and moments.
/// What:
/// `Duration` is a span and `Instant` a monotonic moment.
/// Why:
/// Every wait has a deadline so no test waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout takes milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the cursor responder.
/// What:
/// `TerminalResponder` answers the console's cursor-position queries.
/// Why:
/// PSReadLine waits for those answers before it draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalResponder } from './a_terminal_cursor_responder_for_a_test.ts';
/// ```
#[path = "a_terminal_cursor_responder_for_a_test.rs"]
mod cursor_responder;

/// Import the finder of the installed PowerShell 7 program.
/// What:
/// This module holds the search along `PATH` and the checkout's toolchain folder.
/// Why:
/// The terminal and the speed test share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as findingPwsh from './finding_pwsh_for_a_test.ts';
/// ```
#[path = "finding_pwsh_for_a_test.rs"]
mod finding_pwsh_for_a_test;

/// Import the cursor responder.
/// What:
/// `TerminalResponder` answers the console's cursor-position queries.
/// Why:
/// PSReadLine waits for those answers before it draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalResponder } from './a_terminal_cursor_responder_for_a_test.ts';
/// ```
use cursor_responder::TerminalResponder;

/// Import the calls that open a pseudo-terminal and set its size.
/// What:
/// `openpt`,
/// `grantpt`,
/// `unlockpt` and `ioctl_tiocgptpeer` open the master and slave sides,
/// and `tcsetwinsize` and `Winsize` set its size.
/// Why:
/// PSReadLine needs a real terminal and a window width to draw its prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent;
/// a native addon or a pty library would do this.
/// ```
use rustix::{
    process::{
        ioctl_tiocsctty,
        setsid,
    },
    pty::{
        OpenptFlags,
        grantpt,
        ioctl_tiocgptpeer,
        openpt,
        unlockpt,
    },
    termios::{
        Winsize,
        tcsetwinsize,
    },
};

/// What:
/// How many columns the test terminal has.
/// Why:
/// PowerShell wraps long output at the terminal width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COLUMNS = 160;
/// ```
const COLUMNS: u16 = 160;

/// What:
/// How many rows the test terminal has.
/// Why:
/// A terminal starts with a fixed height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROWS = 24;
/// ```
const ROWS: u16 = 24;

/// What:
/// How long a test waits for one prompt or output.
/// Why:
/// A pwsh start takes a moment on a busy computer,
/// and no wait may last forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT = 15000;
/// ```
const WAIT: Duration = Duration::from_secs(15);

/// What:
/// How long the wait loop pauses between two looks.
/// Why:
/// Polling with a small pause does not spin the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL = 10;
/// ```
const POLL: Duration = Duration::from_millis(10);

/// What:
/// The mode that makes a script executable.
/// Why:
/// The test's stand-in for the installed command has to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE = 0o755;
/// ```
pub const EXECUTABLE: u32 = 0o755;

/// Import the finder of the installed PowerShell 7 program.
/// What:
/// `pwsh_binary` hands back the path of the installed pwsh.
/// Why:
/// The terminal and the speed test start a real pwsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pwshBinary } from './finding_pwsh_for_a_test.ts';
/// ```
pub(super) use finding_pwsh_for_a_test::pwsh_binary;

/// What:
/// One interactive pwsh on a pseudo-terminal.
/// Why:
/// Tests type commands and read the terminal bytes while the hook runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PwshTerminal { ...
/// }
/// ```
pub struct PwshTerminal {
    /// The started pwsh process.
    child: Child,
    /// The writing side of the pseudo-terminal.
    writer: Option<fs::File>,
    /// The queue of terminal bytes from the reader thread.
    receiver: Receiver<Vec<u8>>,
    /// Every terminal byte collected so far.
    collected: Vec<u8>,
    /// The thread that reads the pseudo-terminal and answers its queries.
    reader: Option<thread::JoinHandle<()>>,
    /// Whether the session has already ended and been waited for.
    waited: bool,
}

/// What:
/// The methods that drive one pwsh session.
/// Why:
/// Tests type lines,
/// wait for output and end the session through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PwshTerminal { /* ... */ }
/// ```
impl PwshTerminal {
    /// What:
    /// Starts pwsh with its profile in this home folder and no inherited environment.
    /// Why:
    /// The profile is what loads the hook,
    /// and a fixture must not see the account's variables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startPwsh(home: string,
    /// work: string,
    /// variables: [string,
    /// string][]): PwshTerminal
    /// ```
    pub fn start(
        home: &Path,
        work: &Path,
        variables: &[(&str, &str)],
    ) -> PwshTerminal {
        let master: OwnedFd =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
                .expect("open pseudo-terminal master");
        grantpt(&master).expect("grant pseudo-terminal");
        unlockpt(&master).expect("unlock pseudo-terminal");
        let slave: OwnedFd = ioctl_tiocgptpeer(&master, OpenptFlags::RDWR | OpenptFlags::NOCTTY)
            .expect("open pseudo-terminal slave");
        let winsize = Winsize {
            ws_row: ROWS,
            ws_col: COLUMNS,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        tcsetwinsize(&master, winsize).expect("set pseudo-terminal size");
        let master_file: fs::File = fs::File::from(master);
        let master_writer: fs::File = master_file.try_clone().expect("clone pty master");
        let reply_writer: fs::File = master_file.try_clone().expect("clone pty master replies");
        let slave_in: fs::File =
            fs::File::from(slave.try_clone().expect("clone pty slave for stdin"));
        let slave_out: fs::File =
            fs::File::from(slave.try_clone().expect("clone pty slave for stdout"));
        let slave_err: fs::File = fs::File::from(slave);
        let controlling: OwnedFd = slave_in
            .try_clone()
            .expect("duplicate pty slave for controlling terminal")
            .into();
        let controlling_number: i32 = controlling.as_raw_fd();
        let runtime: PathBuf = home.join("runtime");
        let mut command: Command = Command::new(pwsh_binary());
        command.arg("-NoLogo");
        command.env_clear();
        command.env("HOME", home);
        command.env("XDG_CONFIG_HOME", home.join(".config"));
        command.env("XDG_STATE_HOME", home.join(".local").join("state"));
        command.env("XDG_RUNTIME_DIR", runtime);
        command.env("PATH", "/usr/bin:/bin");
        command.env("TERM", "xterm-256color");
        command.env("LANG", "C.UTF-8");
        command.env("LC_ALL", "C.UTF-8");
        for (name, value) in variables {
            command.env(name, value);
        }
        command.current_dir(work);
        command.stdin(Stdio::from(slave_in));
        command.stdout(Stdio::from(slave_out));
        command.stderr(Stdio::from(slave_err));
        unsafe {
            command.pre_exec(move || {
                setsid().map_err(std::io::Error::from)?;
                let borrowed: BorrowedFd<'_> = BorrowedFd::borrow_raw(controlling_number);
                ioctl_tiocsctty(borrowed).map_err(std::io::Error::from)?;
                return Ok(());
            });
        }
        let child: Child = command.spawn().expect("start pwsh on a pseudo-terminal");
        std::mem::drop(controlling);
        let (sender, receiver): (mpsc::Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        let reader: thread::JoinHandle<()> = thread::spawn(move || {
            let mut reader_file: fs::File = master_file;
            let mut responder: TerminalResponder = TerminalResponder::new(COLUMNS);
            let mut buffer: [u8; 4096] = [0; 4096];
            loop {
                match reader_file.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(count) => {
                        let chunk: Vec<u8> = buffer[..count].to_vec();
                        let reply: Vec<u8> = responder.feed(&chunk);
                        if !reply.is_empty() {
                            let mut writer = &reply_writer;
                            let _ = writer.write_all(&reply);
                            let _ = writer.flush();
                        }
                        if sender.send(chunk).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        return PwshTerminal {
            child,
            writer: Some(master_writer),
            receiver,
            collected: Vec::new(),
            reader: Some(reader),
            waited: false,
        };
    }

    /// What:
    /// The number of bytes collected so far.
    /// Why:
    /// A wait starts after the caller's own mark,
    /// so old output cannot satisfy it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function mark(): number { return this.collected.length;
    /// }
    /// ```
    pub fn mark(&self) -> usize {
        return self.collected.len();
    }

    /// What:
    /// Sends one line followed by a carriage return,
    /// as Enter does.
    /// Why:
    /// PSReadLine accepts a command on carriage return.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendLine(line: string): void { this.send(line + '\r');
    /// }
    /// ```
    pub fn send_line(
        &mut self,
        line: &str,
    ) {
        let Some(writer) = self.writer.as_mut() else {
            panic!("write to a finished pwsh session");
        };
        writer
            .write_all(format!("{line}\r").as_bytes())
            .expect("write to pseudo-terminal");
        writer.flush().expect("flush pseudo-terminal input");
    }

    /// What:
    /// Waits until the bytes after `start` contain `needle` and returns the index after it.
    /// Why:
    /// Tests wait for a prompt or a command's output with a bounded deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitFor(label: string,
    /// start: number,
    /// needle: Uint8Array): number
    /// ```
    pub fn wait_for_after(
        &mut self,
        label: &str,
        start: usize,
        needle: &[u8],
    ) -> usize {
        let deadline: Instant = Instant::now() + WAIT;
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
                    panic!(
                        "terminal closed while waiting for {label}; collected: {}",
                        String::from_utf8_lossy(&self.collected)
                    );
                }
            }
        }
    }

    /// What:
    /// Reads terminal bytes for a short time and returns what arrived.
    /// Why:
    /// A test proves that something did not happen by collecting for a moment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collectFor(milliseconds: number): void
    /// ```
    pub fn collect_for(
        &mut self,
        how_long: Duration,
    ) {
        let deadline: Instant = Instant::now() + how_long;
        while Instant::now() < deadline {
            match self.receiver.recv_timeout(POLL) {
                Ok(chunk) => self.collected.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    /// What:
    /// Every terminal byte collected so far.
    /// Why:
    /// Tests look for prompts and output in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collected(): Uint8Array { return this.buffer;
    /// }
    /// ```
    pub fn collected(&self) -> &[u8] {
        return &self.collected;
    }

    /// What:
    /// The process number of pwsh,
    /// which is also its process group because it opened a session.
    /// Why:
    /// A test proves that nothing was left behind when the terminal ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function processGroup(): number { return this.child.pid;
    /// }
    /// ```
    pub fn process_group(&self) -> i32 {
        return i32::try_from(self.child.id()).expect("process number fits");
    }

    /// What:
    /// Ends pwsh with `exit` and returns every byte it printed.
    /// Why:
    /// Every test must leave no shell running after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finish(): Uint8Array
    /// ```
    pub fn finish(mut self) -> Vec<u8> {
        self.send_line("exit");
        let deadline: Instant = Instant::now() + Duration::from_secs(5);
        let mut exited: bool = false;
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_status)) => {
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
        self.waited = true;
        self.writer = None;
        self.collect_for(Duration::from_millis(50));
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        return self.collected.clone();
    }
}

/// What:
/// Ends a session that a test did not finish.
/// Why:
/// A panicking assertion still drops the session and leaves no shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // finalizer
/// ```
impl Drop for PwshTerminal {
    /// What:
    /// Ends pwsh when a test failed before it finished.
    /// Why:
    /// A failed assertion must not leave a shell running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // finalizer: close writer,
    /// kill child,
    /// wait
    /// ```
    fn drop(&mut self) {
        if self.waited {
            return;
        }
        self.writer = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// Finds the first position of `needle` inside `haystack`.
/// Why:
/// A wait needs a simple byte search over the collected output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findBytes(haystack: Uint8Array,
/// needle: Uint8Array): number | undefined
/// ```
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

//! What:
//! Starts a real program on a fresh pseudo-terminal in a working folder,
//! with the environment the caller gives it,
//! and feeds every output byte to an emulated terminal.
//! Why:
//! Only a real interactive shell with a controlling terminal runs its prompt hook as a person's does,
//! and the emulated terminal turns its bytes into the screen rows a person sees.

/// Import the sorted environment map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` allows repeated keys.
/// Why:
/// The caller supplies the complete environment its shell receives in one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system text type.
/// What:
/// `OsString` owns text whose bytes may be any the operating system allows;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// Environment variable names and values are passed as the operating system gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the file type.
/// What:
/// `File` owns the master descriptor and the reader thread reads it.
/// Why:
/// The pseudo-terminal master becomes owned files shared by the writer and the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the read trait.
/// What:
/// `Read` gives `read` on the master descriptor.
/// Why:
/// One reader thread reads the terminal output while the test waits with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a stream carries read().
/// ```
use std::io::Read;

/// Import the raw and owned descriptor types.
/// What:
/// `OwnedFd` owns one operating system descriptor and `BorrowedFd` lends one without closing it;
/// `AsRawFd` gives an owned descriptor's number.
/// Why:
/// The pseudo-terminal master and slave become files and the child's pre-exec step borrows the slave number.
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

/// Import the Unix command extension trait.
/// What:
/// `CommandExt` adds `pre_exec`,
/// code that runs in the child between fork and exec.
/// Why:
/// The shell needs its own session and controlling terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::CommandExt;

/// Import the borrowed and owned path types.
/// What:
/// `PathBuf` owns a path whose text can grow (sibling:
/// `&Path`,
/// borrowed).
/// Why:
/// The program and working folder are kept until the shell starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the child process and stream types.
/// What:
/// `Child` is a started process handle,
/// `Command` describes a program and `Stdio` picks the child's streams.
/// Why:
/// The shell starts with all three streams on the pseudo-terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import the message channel.
/// What:
/// `mpsc::channel` makes a one-way queue between threads,
/// here from the reader thread to the test thread.
/// Why:
/// Reading the pseudo-terminal blocks,
/// so one thread reads while the test waits with a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel serves this role.
/// ```
use std::sync::mpsc;

/// Import the shared lock and reference counter.
/// What:
/// `Arc` counts references shared between threads and `Mutex` lets one thread hold the terminal writer at a time.
/// Why:
/// The test writes typed input and the terminal's listener writes query answers through the same master.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's event loop serializes writes on the same stream on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Import the thread starter.
/// What:
/// `std::thread::spawn` starts a function beside the caller in the same process.
/// Why:
/// Reading the pseudo-terminal blocks,
/// so one thread reads while the test waits with a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the pseudo-terminal calls.
/// What:
/// `openpt`,
/// `grantpt`,
/// `unlockpt` and `ioctl_tiocgptpeer` open the master and slave sides of a terminal.
/// Why:
/// An interactive shell needs a real controlling terminal,
/// and its bytes must reach the terminal emulator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon or a pty library would do this.
/// ```
use rustix::pty::{
    OpenptFlags,
    grantpt,
    ioctl_tiocgptpeer,
    openpt,
    unlockpt,
};

/// Import the terminal window-size call and its structure.
/// What:
/// `tcsetwinsize` sets a terminal's row and column counts,
/// and `Winsize` carries them.
/// Why:
/// The shell reads the width for its prompt layout and the emulated terminal must have the same size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call for terminal window size on a raw descriptor.
/// ```
use rustix::termios::{
    Winsize,
    tcsetwinsize,
};

/// Import the terminal settings and terminal type.
/// What:
/// `Config` holds scrollback and mode settings,
/// and `Term` is the terminal grid that parses bytes into rows.
/// Why:
/// Every byte the shell prints is fed to one `Term` whose screen the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS terminal emulator; xterm.js has this role in browsers.
/// ```
use alacritty_terminal::term::{
    Config,
    Term,
};

/// Import the terminal size value used by the terminal's constructor.
/// What:
/// `TermSize` is a small dimensions record living in the crate's public test module.
/// Why:
/// `Term::new` takes any `Dimensions`,
/// and this one carries the exact columns and screen rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TermSize = { columns: number; screenLines: number };
/// ```
use alacritty_terminal::term::test::TermSize;

/// Import the byte parser that drives the terminal.
/// What:
/// `Processor` is `vte`'s ANSI parser that calls `Term`'s handler methods as bytes arrive.
/// Why:
/// The harness feeds each output chunk to this one parser so escape sequences reach the grid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS parser; xterm.js bundles one.
/// ```
use alacritty_terminal::vte::ansi::Processor;

/// Import the listener that answers shell queries.
/// What:
/// `AnsweringShellQueries` writes answers to cursor position,
/// color and size queries back to the shell.
/// Why:
/// The terminal type holds this listener so a shell waiting for an answer is not stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnsweringShellQueries } from './answers_to_what_a_shell_asks_its_terminal.ts';
/// ```
use crate::answers_to_what_a_shell_asks_its_terminal::AnsweringShellQueries;

/// Import the session type.
/// What:
/// `ScreenSession` owns the started shell and its emulated screen.
/// Why:
/// This file returns it so the test can type and read the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenSession } from './a_shell_session_on_a_pseudo_terminal.ts';
/// ```
use crate::a_shell_session_on_a_pseudo_terminal::ScreenSession;

/// What:
/// Everything needed to start one program on a fresh pseudo-terminal.
/// Why:
/// Each test's fixture decides the shell,
/// its arguments,
/// its complete environment,
/// its working folder and its screen size,
/// and the library only puts those on the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShellToStart = {
///   program: string;
///   arguments: string[];
///   environment: Map<string, string>;
///   workingFolder: string;
///   columns: number;
///   rows: number;
/// };
/// ```
pub struct ShellToStart {
    /// The program to run,
    /// such as `bash` or a path to `pwsh`.
    pub program: PathBuf,
    /// The arguments that make the program interactive.
    pub arguments: Vec<String>,
    /// The complete environment the program receives.
    pub environment: BTreeMap<OsString, OsString>,
    /// The folder the program starts in.
    pub working_folder: PathBuf,
    /// The terminal width in columns.
    pub columns: u16,
    /// The terminal height in screen rows.
    pub rows: u16,
}

/// What:
/// Starts a real program on a fresh pseudo-terminal and feeds every output byte to an emulated terminal.
/// `shell` is taken whole because its values are moved into the command.
/// Why:
/// Only a real interactive shell with a controlling terminal runs the prompt hook as a person's does,
/// and the emulated terminal turns its bytes into the screen rows a person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startShell(shell: ShellToStart): ScreenSession
/// ```
pub fn start_shell(shell: ShellToStart) -> ScreenSession {
    // The pseudo-terminal master and slave are opened like the existing hook fixtures open them.
    let master: OwnedFd = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
        .expect("open pseudo-terminal master");
    grantpt(&master).expect("grant pseudo-terminal");
    unlockpt(&master).expect("unlock pseudo-terminal");
    let slave: OwnedFd = ioctl_tiocgptpeer(&master, OpenptFlags::RDWR | OpenptFlags::NOCTTY)
        .expect("open pseudo-terminal slave");
    // The terminal keeps the requested screen rows and column count.
    let winsize: Winsize = Winsize {
        ws_row: shell.rows,
        ws_col: shell.columns,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    tcsetwinsize(&master, winsize).expect("set pseudo-terminal size");
    let master_file: File = File::from(master);
    let master_writer: File = master_file.try_clone().expect("clone pty master");
    // One shared writer carries both typed input and the terminal emulator's query answers.
    let writer: Arc<Mutex<Option<File>>> = Arc::new(Mutex::new(Some(master_writer)));
    let slave_in: File = File::from(slave.try_clone().expect("clone pty slave for stdin"));
    let slave_out: File = File::from(slave.try_clone().expect("clone pty slave for stdout"));
    let slave_err: File = File::from(slave);
    let controlling_slave: OwnedFd = slave_in
        .try_clone()
        .expect("duplicate pty slave for controlling terminal")
        .into();
    let controlling_number: i32 = controlling_slave.as_raw_fd();
    // `Command::new(&shell.program)` describes starting the chosen program.
    let mut command: Command = Command::new(&shell.program);
    command.args(&shell.arguments);
    command.env_clear();
    command.envs(&shell.environment);
    command.current_dir(&shell.working_folder);
    command.stdin(Stdio::from(slave_in));
    command.stdout(Stdio::from(slave_out));
    command.stderr(Stdio::from(slave_err));
    // `unsafe { command.pre_exec(...) }` gives the shell its own session and controlling terminal.
    unsafe {
        command.pre_exec(move || {
            rustix::process::setsid().map_err(std::io::Error::from)?;
            let controlling: BorrowedFd<'_> = BorrowedFd::borrow_raw(controlling_number);
            rustix::process::ioctl_tiocsctty(controlling).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    // `command.spawn()` starts the shell on the pseudo-terminal.
    let child: Child = command.spawn().expect("start shell on a pseudo-terminal");
    // The parent keeps no copy of the controlling slave descriptor.
    std::mem::drop(controlling_slave);
    // A channel carries terminal output chunks from the reader thread to the test thread.
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut reader: File = master_file;
        let mut buffer: [u8; 4096] = [0; 4096];
        loop {
            let read_result: std::io::Result<usize> = reader.read(&mut buffer);
            match read_result {
                // Nothing more will come once the shell has ended.
                Ok(0) => break,
                // `buffer[..count].to_vec()` copies the bytes into an owned chunk for the channel.
                Ok(count) => {
                    if sender.send(buffer[..count].to_vec()).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    let columns_usize: usize = usize::from(shell.columns);
    let rows_usize: usize = usize::from(shell.rows);
    let config: Config = Config::default();
    let size: TermSize = TermSize::new(columns_usize, rows_usize);
    // The listener answers shell queries through the same master writer.
    let listener: AnsweringShellQueries = AnsweringShellQueries {
        writer: Arc::clone(&writer),
        columns: shell.columns,
        rows: shell.rows,
    };
    let terminal: Term<AnsweringShellQueries> = Term::new(config, &size, listener);
    let parser: Processor = Processor::new();
    // The session takes every part and returns it to the test.
    return ScreenSession::from_parts(
        child,
        writer,
        receiver,
        terminal,
        parser,
        columns_usize,
        rows_usize,
    );
}

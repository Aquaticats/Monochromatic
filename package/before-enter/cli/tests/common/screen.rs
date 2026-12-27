#![allow(dead_code)]
//! What:
//! A disposable PowerShell 7 session on a pseudo-terminal whose bytes feed an `alacritty_terminal` screen.
//! Why:
//! Only the rows a person sees show whether before-enter's words and lines stand apart,
//! and searching raw output for words stayed green while the screen was cut.

/// Import the container of sorted environment variables.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` allows repeated keys.
/// Why:
/// The session keeps the complete environment its pwsh receives in one map.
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

/// Import the file functions.
/// What:
/// `fs` reads and writes fixture files,
/// sets modes and removes disposable folders.
/// Why:
/// Every fixture creates rules,
/// marker files and a hook link for the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the read and write traits.
/// What:
/// `Read` gives `read` on the pseudo-terminal master and `Write` gives `write_all` and `flush`.
/// Why:
/// Tests read the terminal output and type commands and keys into the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams carry these methods in Node.
/// ```
use std::io::{
    Read,
    Write,
};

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

/// Import the Unix file permission and command extension traits.
/// What:
/// `PermissionsExt` adds numeric modes and `symlink` makes a file that points to another one;
/// `CommandExt` adds `pre_exec`,
/// code that runs in the child between fork and exec.
/// Why:
/// The runtime folder is owner-only,
/// the shell finds the built program in its own `bin` folder,
/// and the shell needs its own session and controlling terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::os::unix::process::CommandExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers take borrowed folders and return owned paths for fixture files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process and stream types.
/// What:
/// `Child` is a started process handle,
/// `Command` describes a program,
/// `Stdio` picks the child's streams.
/// Why:
/// Tests run plain `git` and start pwsh on a pseudo-terminal.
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

/// Import the atomic counter.
/// What:
/// `AtomicU64` is a 64-bit whole number changed safely from several threads.
/// Why:
/// Each scratch folder gets a unique number even when tests run beside each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS runs on one thread.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the message channel and timeout error.
/// What:
/// `mpsc::channel` makes a one-way queue between threads;
/// `Receiver` is its reading end and `RecvTimeoutError` says whether a wait timed out or ended.
/// Why:
/// A reader thread waits on the pseudo-terminal while the test feeds bytes to the terminal emulator with a deadline.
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

/// Import the shared lock and reference counter.
/// What:
/// `Arc` counts references shared between threads and `Mutex` lets one thread hold the terminal writer at a time.
/// Why:
/// The test writes typed input and the terminal's event listener writes query answers through the same pseudo-terminal master.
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

/// Import the clock and span types.
/// What:
/// `Duration` is a span of time,
/// `Instant` a monotonic moment and `SystemTime` the time of day.
/// Why:
/// Every wait in these tests has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout use milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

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

/// Import the terminal event type and its listener trait.
/// What:
/// `Event` is one message from the terminal emulator to its host,
/// and `EventListener` is the host callback that receives them.
/// Why:
/// The emulated terminal answers shell queries through `Event::PtyWrite`,
/// which a real terminal writes back to the shell's input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS type; an event callback takes the emulator's event objects.
/// ```
use alacritty_terminal::event::{
    Event,
    EventListener,
};

/// Import the terminal grid index types.
/// What:
/// `Line` is a row index,
/// `Column` a column index and `Point` pairs them.
/// Why:
/// Reading a row's text and the cursor's position uses those typed grid coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Point = { line: number; column: number };
/// ```
use alacritty_terminal::index::{
    Column,
    Line,
    Point,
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

/// Import the cell flag set.
/// What:
/// `Flags` is the bit set on each terminal cell for attributes such as bold,
/// dim and underline.
/// Why:
/// The screen snapshot marks rows whose text runs on in the next row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS terminal emulator; cell attributes live on xterm.js cells.
/// ```
use alacritty_terminal::term::cell::Flags;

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

/// Import which shell is wanted and where its program lies.
/// What:
/// `Shell::Pwsh` names PowerShell 7 or newer in the shared shell driver,
/// and `shell_path` finds it on the test's search path or in this checkout's toolchain folder.
/// Why:
/// The tests run a real pwsh and must fail rather than pass when none is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// import { shellPath } from './hooks.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// Import the built before-enter program.
/// What:
/// `before_enter_binary` gives the path of the program built beside this test.
/// Why:
/// The hook the fixture loads is the one this checkout built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binary = process.env.CARGO_BIN_EXE_before_enter;
/// ```
use super::hooks::before_enter_binary;
use super::hooks::shell_path;

/// What:
/// The mode that keeps the fixture runtime folder owner-only.
/// Why:
/// The runtime folder stands in for `$XDG_RUNTIME_DIR`,
/// which only its owner may enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FOLDER_MODE = 0o700;
/// ```
const PRIVATE_FOLDER_MODE: u32 = 0o700;

/// What:
/// The sleep between two looks in a bounded wait.
/// Why:
/// The pause avoids spinning while still noticing terminal output quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL = 20;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// What:
/// The counter that gives each scratch folder a unique number in its process.
/// Why:
/// Two tests running beside each other must never share one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = 0n;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// One snapshot of the emulated screen:
/// every row's text and the cursor's row and column.
/// Why:
/// Tests assert what a person sees at one moment without keeping the live terminal borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScreenSnapshot = { rows: string[]; rowsThatContinue: boolean[]; cursorRow: number; cursorColumn: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenSnapshot {
    /// The text of every screen row from top to bottom.
    pub rows: Vec<String>,
    /// What:
    /// One flag for each row of `rows`:
    /// `true` when the text of that row ran past the right edge and goes on in the next row.
    /// `Vec<bool>` is an owned growable list
    /// (sibling:
    /// `[bool; N]`,
    /// a fixed length known while compiling,
    /// which a screen size chosen by each test is not).
    /// Why:
    /// A line wider than the window stands on two rows,
    /// and a check for a text has to see it whole wherever the window happened to cut it.
    pub rows_that_continue: Vec<bool>,
    /// The cursor's zero-based screen row.
    pub cursor_row: usize,
    /// The cursor's zero-based column.
    pub cursor_column: usize,
}

impl ScreenSnapshot {
    /// What:
    /// Joins every row's text with line feeds for whole-screen checks.
    /// Why:
    /// Tests check whether a text or a notice appears anywhere on the screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function text(self: ScreenSnapshot): string { return self.rows.join('\n'); }
    /// ```
    pub fn text(&self) -> String {
        // `.join("\n")` makes one owned text with a line feed between rows.
        return self.rows.join("\n");
    }

    /// What:
    /// Joins the rows the way the program wrote them:
    /// a row that continues in the next one is joined to it with nothing between,
    /// and every other row ends with a line feed.
    /// `String` is owned text
    /// (sibling:
    /// `&str`,
    /// borrowed).
    /// Why:
    /// A long message or a long line is cut by the window,
    /// and where it is cut depends on the window's width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function textWithWrappedRowsJoined(self: ScreenSnapshot): string {
    ///   return self.rows.map((row, index) => self.rowsThatContinue[index] ? row : row + '\n').join('');
    /// }
    /// ```
    pub fn text_with_wrapped_rows_joined(&self) -> String {
        // `String::new()` starts the owned text the rows are added to.
        let mut text: String = String::new();
        // `.iter().zip(...)` walks each row together with its flag, both lent.
        for (row, continues) in self.rows.iter().zip(&self.rows_that_continue) {
            // `push_str` adds the row's text to the end.
            text.push_str(row);
            // `!*continues` reads the lent flag; a row that ends here gets its line feed.
            if !*continues {
                text.push('\n');
            }
        }
        return text;
    }
}

/// What:
/// One fresh scratch folder with its own home,
/// runtime,
/// configuration,
/// state and stand-in `bin` folder.
/// Why:
/// Tests share one helper so no fixture touches a real home or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScreenScratch {
///   root: string;
///   home(): string;
///   writeRules(rules: [string, string][]): void;
///   startShell(columns: number, rows: number, prompt: string): ScreenSession;
/// }
/// ```
pub struct ScreenScratch {
    /// The root folder of this test's disposable files.
    root: PathBuf,
    /// The disposable home folder.
    home: PathBuf,
    /// The private runtime folder standing in for `$XDG_RUNTIME_DIR`.
    runtime: PathBuf,
    /// The disposable `$XDG_CONFIG_HOME` root.
    config_home: PathBuf,
    /// The disposable `$XDG_STATE_HOME` root.
    state_home: PathBuf,
    /// The disposable `$XDG_DATA_HOME` root.
    data_home: PathBuf,
    /// The folder of stand-in programs placed first on `PATH`.
    bin: PathBuf,
    /// The complete environment each shell receives before its prompt is named.
    environment: BTreeMap<OsString, OsString>,
}

impl ScreenScratch {
    /// What:
    /// Makes a fresh disposable fixture folder for one named test.
    /// `name` is borrowed;
    /// the returned value owns every folder it made.
    /// Why:
    /// Every test gets its own folders and removes them when dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): ScreenScratch
    /// ```
    pub fn new(name: &str) -> ScreenScratch {
        // `env!("CARGO_MANIFEST_DIR")` is this package's folder known at compile time.
        let scratch_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("screen-reading-test-scratch");
        // `fs::create_dir_all(&scratch_root)` makes the root and any missing parents.
        fs::create_dir_all(&scratch_root).expect("make screen reading scratch root");
        // A time number and counter keep parallel test processes apart.
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let next: u64 = NEXT_FOLDER_NUMBER.fetch_add(1, Ordering::Relaxed);
        let root: PathBuf = scratch_root.join(format!(
            "{name}-{}-{time_number}-{next}",
            std::process::id()
        ));
        let home: PathBuf = root.join("home");
        let runtime: PathBuf = root.join("runtime");
        let config_home: PathBuf = root.join("config-home");
        let state_home: PathBuf = root.join("state-home");
        let data_home: PathBuf = root.join("data-home");
        let bin: PathBuf = root.join("bin");
        // `for folder in [...]` creates each fixture folder and its parents.
        for folder in [&home, &runtime, &config_home, &state_home, &data_home, &bin] {
            fs::create_dir_all(folder).expect("make screen reading fixture folder");
        }
        // The runtime folder is private like `$XDG_RUNTIME_DIR`.
        fs::set_permissions(&runtime, fs::Permissions::from_mode(PRIVATE_FOLDER_MODE))
            .expect("keep fixture runtime folder private");
        // The built program is linked into `bin` so the hook finds it on `PATH`.
        symlink(before_enter_binary(), bin.join("before-enter")).expect("link before-enter binary");
        // The child environment starts from this process's variables.
        let mut environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
        // Every Git variable is removed so an inherited one cannot point at another repository.
        let git_names: Vec<OsString> = environment
            .keys()
            .filter(|key| return key.to_string_lossy().starts_with("GIT_"))
            .cloned()
            .collect();
        for key in git_names {
            environment.remove(&key);
        }
        // The session bus variable is pointed at a place nothing listens on.
        environment.insert(
            OsString::from("DBUS_SESSION_BUS_ADDRESS"),
            format!("unix:path={}", home.join("no-session-bus").display()).into(),
        );
        // The shell sees only the fixture's folders and no inherited check switch.
        environment.remove(&OsString::from("BEFORE_ENTER"));
        environment.insert(OsString::from("HOME"), home.clone().into_os_string());
        environment.insert(
            OsString::from("XDG_RUNTIME_DIR"),
            runtime.clone().into_os_string(),
        );
        environment.insert(
            OsString::from("XDG_CONFIG_HOME"),
            config_home.clone().into_os_string(),
        );
        environment.insert(
            OsString::from("XDG_STATE_HOME"),
            state_home.clone().into_os_string(),
        );
        environment.insert(
            OsString::from("XDG_DATA_HOME"),
            data_home.clone().into_os_string(),
        );
        environment.insert(OsString::from("TERM"), OsString::from("xterm-256color"));
        environment.insert(OsString::from("LANG"), OsString::from("C.UTF-8"));
        environment.insert(OsString::from("LC_ALL"), OsString::from("C.UTF-8"));
        environment.insert(OsString::from("USER"), OsString::from("test"));
        environment.insert(OsString::from("LOGNAME"), OsString::from("test"));
        // The fixture bin comes first and the machine's folders follow.
        environment.insert(
            OsString::from("PATH"),
            format!("{}:/usr/bin:/bin", bin.display()).into(),
        );
        return ScreenScratch {
            root,
            home,
            runtime,
            config_home,
            state_home,
            data_home,
            bin,
            environment,
        };
    }

    /// What:
    /// Borrows the fixture's root folder.
    /// `&Path` is borrowed (sibling:
    /// `PathBuf`,
    /// owned).
    /// Why:
    /// Tests place marker files beside the fixture's own folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get root(): string { return this.rootPath; }
    /// ```
    pub fn root(&self) -> &Path {
        return &self.root;
    }

    /// What:
    /// Borrows the fixture's home folder.
    /// Why:
    /// Rules,
    /// the hook and the commands' files live under it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get home(): string { return this.homeFolder; }
    /// ```
    pub fn home(&self) -> &Path {
        return &self.home;
    }

    /// What:
    /// Removes the built before-enter program from the fixture's search path.
    /// Why:
    /// One test shows the sentence a person gets when the program is missing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function removeBeforeEnter(): void { rmSync(join(this.bin, 'before-enter')); }
    /// ```
    pub fn remove_before_enter(&self) {
        // `fs::remove_file` deletes the link in the fixture's own bin folder.
        fs::remove_file(self.bin.join("before-enter"))
            .expect("remove the before-enter link from the fixture");
    }

    /// What:
    /// Writes one file below the fixture,
    /// making its parent folders first.
    /// `path` and `content` are borrowed.
    /// Why:
    /// Tests place rule and marker files at known paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeFile(path: string, content: string): void
    /// ```
    pub fn write_file(
        &self,
        path: &Path,
        content: &str,
    ) {
        // `if let Some(parent) = path.parent()` borrows the parent folder when there is one.
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make fixture file parent folder");
        }
        // `fs::write` writes the borrowed text as the file's whole bytes.
        fs::write(path, content).expect("write screen reading fixture file");
    }

    /// What:
    /// Writes the fixture's rule files into the folder before-enter reads.
    /// `rules` is borrowed;
    /// each name and content pair becomes one `.jsonc` file.
    /// Why:
    /// The program reads `${XDG_CONFIG_HOME}/monochromatic-dev/before-enter/` at every Enter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeRules(rules: [string, string][]): void
    /// ```
    pub fn write_rules(
        &self,
        rules: &[(&str, &str)],
    ) {
        let folder: PathBuf = self
            .config_home
            .join("monochromatic-dev")
            .join("before-enter");
        for (name, content) in rules {
            self.write_file(&folder.join(name), content);
        }
    }

    /// What:
    /// Starts a real interactive PowerShell 7 without a profile,
    /// with the prompt the test names and the hook loaded,
    /// and feeds every output byte to an `alacritty_terminal` terminal.
    /// `columns` and `rows` size the terminal;
    /// `prompt` is returned by the shell's prompt function;
    /// `hooks` says whether the before-enter hook is loaded.
    /// Why:
    /// Only a real interactive shell with a controlling terminal runs PSReadLine as a person's does,
    /// and the emulated terminal turns its bytes into the screen rows a person sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startShell(columns: number, rows: number, prompt: string, hooks: boolean): ScreenSession
    /// ```
    pub fn start_shell(
        &self,
        columns: u16,
        rows: u16,
        prompt: &str,
        hooks: bool,
    ) -> ScreenSession {
        // The pseudo-terminal master and slave are opened like the other screen tests open them.
        let master: OwnedFd =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
                .expect("open pseudo-terminal master");
        grantpt(&master).expect("grant pseudo-terminal");
        unlockpt(&master).expect("unlock pseudo-terminal");
        let slave: OwnedFd = ioctl_tiocgptpeer(&master, OpenptFlags::RDWR | OpenptFlags::NOCTTY)
            .expect("open pseudo-terminal slave");
        // The terminal keeps the requested screen rows and column count.
        let winsize: Winsize = Winsize {
            ws_row: rows,
            ws_col: columns,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        tcsetwinsize(&master, winsize).expect("set pseudo-terminal size");
        let master_file: std::fs::File = std::fs::File::from(master);
        let master_writer: std::fs::File = master_file.try_clone().expect("clone pty master");
        // One shared writer carries both typed input and the terminal emulator's query answers.
        let writer: Arc<Mutex<Option<std::fs::File>>> = Arc::new(Mutex::new(Some(master_writer)));
        let slave_in: std::fs::File =
            std::fs::File::from(slave.try_clone().expect("clone pty slave for stdin"));
        let slave_out: std::fs::File =
            std::fs::File::from(slave.try_clone().expect("clone pty slave for stdout"));
        let slave_err: std::fs::File = std::fs::File::from(slave);
        let controlling_slave: OwnedFd = slave_in
            .try_clone()
            .expect("duplicate pty slave for controlling terminal")
            .into();
        let controlling_number: i32 = controlling_slave.as_raw_fd();
        // `Shell::Pwsh` is the shell every screen test here runs.
        let program: PathBuf = shell_path(Shell::Pwsh)
            .expect("pwsh is installed: it is on PATH or in this checkout's .cache/chromapm-bin");
        // The startup script names the prompt, turns off history suggestions, and loads the hook.
        let hook_load: &str = if hooks {
            "Invoke-Expression (& before-enter init pwsh | Out-String)\n"
        } else {
            ""
        };
        let startup: String = format!(
            "Import-Module PSReadLine\nSet-PSReadLineOption -PredictionSource None -HistorySaveStyle SaveNothing\nfunction global:prompt {{ return $env:SCREEN_TEST_PROMPT }}\n{hook_load}"
        );
        // `Command::new(&program)` describes starting the chosen shell without a profile.
        let mut command: Command = Command::new(&program);
        command.args(["-NoLogo", "-NoProfile", "-NoExit", "-Command", &startup]);
        command.env_clear();
        command.envs(&self.environment);
        command.env("SCREEN_TEST_PROMPT", prompt);
        command.current_dir(&self.home);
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
        let child: Child = command.spawn().expect("start pwsh on a pseudo-terminal");
        std::mem::drop(controlling_slave);
        // A channel carries terminal output chunks from the reader thread to the test thread.
        let (sender, receiver): (mpsc::Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        thread::spawn(move || {
            let mut reader: std::fs::File = master_file;
            let mut buffer: [u8; 4096] = [0; 4096];
            loop {
                let read_result: std::io::Result<usize> = reader.read(&mut buffer);
                match read_result {
                    Ok(0) => break,
                    Ok(count) => {
                        if sender.send(buffer[..count].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        let columns_usize: usize = usize::from(columns);
        let rows_usize: usize = usize::from(rows);
        let config: Config = Config::default();
        let size: TermSize = TermSize::new(columns_usize, rows_usize);
        // The listener answers shell queries through the same master writer.
        let listener: AnsweringShellQueries = AnsweringShellQueries {
            writer: Arc::clone(&writer),
        };
        let terminal: Term<AnsweringShellQueries> = Term::new(config, &size, listener);
        let parser: Processor = Processor::new();
        return ScreenSession {
            child,
            writer,
            receiver,
            terminal,
            parser,
            columns: columns_usize,
            screen_lines: rows_usize,
            collected: Vec::new(),
            waited: false,
        };
    }
}

impl Drop for ScreenScratch {
    /// What:
    /// Removes the fixture folder and everything inside it when the test ends.
    /// Why:
    /// A failed assertion still drops the fixture,
    /// so no test leaves folders under the build directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // rmSync(this.root, { recursive: true, force: true });
    /// ```
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// What:
/// The terminal's event listener that writes query answers back to the shell.
/// Why:
/// `alacritty_terminal` reports requests such as device attributes as `Event::PtyWrite`,
/// and a real terminal answers them so a shell waiting for an answer is not stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AnsweringShellQueries {
///   writer: File;
///   onEvent(event: Event) { if (event.kind === 'ptyWrite') this.writer.write(event.text); }
/// }
/// ```
struct AnsweringShellQueries {
    /// The shared pseudo-terminal master writer.
    writer: Arc<Mutex<Option<std::fs::File>>>,
}

impl EventListener for AnsweringShellQueries {
    /// What:
    /// Handles one terminal event,
    /// writing query answers to the pseudo-terminal master.
    /// Why:
    /// Only `PtyWrite` asks the host to send bytes back to the shell;
    /// other events need no action in tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendEvent(event: Event): void {
    ///   if (event.kind === 'ptyWrite') this.writer.write(Buffer.from(event.text));
    /// }
    /// ```
    fn send_event(
        &self,
        event: Event,
    ) {
        // `if let Event::PtyWrite(text) = event` takes the answer text from the one event kind the host must write.
        if let Event::PtyWrite(text) = event {
            // `self.writer.lock()` borrows the shared writer for this one write.
            let Ok(mut guard) = self.writer.lock() else {
                return;
            };
            // `if let Some(file) = guard.as_mut()` borrows the open master file while the session is alive.
            if let Some(file) = guard.as_mut() {
                let _ = file.write_all(text.as_bytes());
                let _ = file.flush();
            }
        }
    }
}

/// What:
/// One running PowerShell whose pseudo-terminal bytes feed an emulated terminal screen.
/// Why:
/// Tests type into the real shell,
/// read the screen a person would see,
/// and check rows and cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScreenSession {
///   send(text: string): void;
///   sendLine(line: string): void;
///   snapshot(): ScreenSnapshot;
///   waitForScreen(label: string, limitMs: number, ready: (screen: ScreenSnapshot) => boolean): ScreenSnapshot;
///   waitForFile(label: string, path: string, limitMs: number): void;
///   collectFor(durationMs: number): void;
///   finish(): Uint8Array;
/// }
/// ```
pub struct ScreenSession {
    /// The running shell process.
    child: Child,
    /// The shared pseudo-terminal master writer,
    /// or `None` after finishing.
    writer: Arc<Mutex<Option<std::fs::File>>>,
    /// The receiving end of the reader thread's output chunks.
    receiver: Receiver<Vec<u8>>,
    /// The emulated terminal holding the screen grid.
    terminal: Term<AnsweringShellQueries>,
    /// The parser that feeds output bytes into `terminal`.
    parser: Processor,
    /// The terminal width in columns.
    columns: usize,
    /// The terminal height in screen rows.
    screen_lines: usize,
    /// Every byte collected from the pseudo-terminal,
    /// for failure messages.
    collected: Vec<u8>,
    /// Whether the shell was already waited for and cleaned up.
    waited: bool,
}

impl ScreenSession {
    /// What:
    /// Feeds one output chunk to the terminal parser and keeps its bytes for failure messages.
    /// `chunk` is owned;
    /// its bytes are parsed and then remembered.
    /// Why:
    /// Every byte the session prints must reach the terminal before its screen is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function feed(self: ScreenSession, chunk: Uint8Array): void {
    ///   this.parser.advance(this.terminal, chunk);
    ///   this.collected.push(...chunk);
    /// }
    /// ```
    fn feed(
        &mut self,
        chunk: Vec<u8>,
    ) {
        // `&chunk` lends the bytes to the parser while `&mut self.terminal` lends the terminal to fill.
        self.parser.advance(&mut self.terminal, &chunk);
        self.collected.extend_from_slice(&chunk);
    }

    /// What:
    /// Feeds every chunk already waiting on the channel to the terminal.
    /// Why:
    /// Before each screen check,
    /// bytes the reader thread already received must not wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function feedPending(self: ScreenSession): void {
    ///   while (true) { const chunk = self.receiver.tryRecv(); if (chunk === undefined) break; this.feed(chunk); }
    /// }
    /// ```
    fn feed_pending(&mut self) {
        // `loop { ... }` drains chunks until `try_recv` reports the queue empty.
        loop {
            match self.receiver.try_recv() {
                Ok(chunk) => self.feed(chunk),
                Err(_) => break,
            }
        }
    }

    /// What:
    /// Reads every screen row's text from the emulated terminal.
    /// `Vec<String>` is the owned list of row texts from top to bottom.
    /// Why:
    /// A screen test compares the rows a person sees before and after a rewrite.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rows(self: ScreenSession): string[] {
    ///   return Array.from({ length: self.screenLines }, (_, row) => self.rowText(row));
    /// }
    /// ```
    pub fn rows(&self) -> Vec<String> {
        // `Vec::new()` starts the owned list of row texts.
        let mut rows: Vec<String> = Vec::new();
        for row in 0..self.screen_lines {
            // `Line(row as i32)` and `Column(...)` name the row's first and last cells.
            let start: Point = Point::new(Line(row as i32), Column(0));
            let end: Point = Point::new(Line(row as i32), Column(self.columns - 1));
            // `bounds_to_string` returns the row text while skipping wide spacers and keeping combining marks.
            rows.push(self.terminal.bounds_to_string(start, end));
        }
        return rows;
    }

    /// What:
    /// Reads for every screen row whether its text goes on in the next row.
    /// The terminal marks the last cell of such a row with `Flags::WRAPLINE`
    /// when a character past the right edge moves to the next row.
    /// Why:
    /// The snapshot keeps the flags beside the row texts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rowsThatContinue(self: ScreenSession): boolean[] {
    ///   return Array.from({ length: self.screenLines }, (_, row) => self.terminal.grid()[row].at(-1).wraps);
    /// }
    /// ```
    fn rows_that_continue(&self) -> Vec<bool> {
        // `self.terminal.grid()` borrows the terminal's cell grid.
        let grid = self.terminal.grid();
        // `Vec::new()` starts the owned list of flags.
        let mut continues: Vec<bool> = Vec::new();
        for row in 0..self.screen_lines {
            // `Point::new` names the row's last cell.
            let last: Point = Point::new(Line(row as i32), Column(self.columns - 1));
            // `grid[last]` borrows that cell, and `contains` asks for the wrap mark.
            continues.push(grid[last].flags.contains(Flags::WRAPLINE));
        }
        return continues;
    }

    /// What:
    /// Reads the cursor's zero-based screen row and column.
    /// `(usize, usize)` is the pair (siblings:
    /// a `Point`,
    /// borrowed or owned).
    /// Why:
    /// Tests check where the cursor stands after a rewrite or an answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function cursor(self: ScreenSession): [number, number] {
    ///   const point = self.terminal.renderableContent().cursor.point;
    ///   return [point.line, point.column];
    /// }
    /// ```
    pub fn cursor(&self) -> (usize, usize) {
        // `renderable_content().cursor` shifts a cursor on a wide spacer onto the wide character.
        let point: Point = self.terminal.renderable_content().cursor.point;
        // `usize::try_from` turns the signed row into a screen row; `expect` reports a negative row.
        let row: usize = usize::try_from(point.line.0).expect("cursor row is inside the screen");
        return (row, point.column.0);
    }

    /// What:
    /// Feeds every waiting output chunk,
    /// then takes one owned snapshot of every row and the cursor position.
    /// Why:
    /// Tests compare two moments of the screen without holding a borrow of the session.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function snapshot(self: ScreenSession): ScreenSnapshot {
    ///   self.feedPending();
    ///   const [cursorRow, cursorColumn] = self.cursor();
    ///   return { rows: self.rows(), rowsThatContinue: self.rowsThatContinue(), cursorRow, cursorColumn };
    /// }
    /// ```
    pub fn snapshot(&mut self) -> ScreenSnapshot {
        self.feed_pending();
        // `self.cursor()` reads the cursor row and column before building the record.
        let (cursor_row, cursor_column): (usize, usize) = self.cursor();
        return ScreenSnapshot {
            rows: self.rows(),
            rows_that_continue: self.rows_that_continue(),
            cursor_row,
            cursor_column,
        };
    }

    /// What:
    /// Sends text exactly as given to the terminal input.
    /// `text` is borrowed;
    /// the bytes are written to the pseudo-terminal master.
    /// Why:
    /// Typed commands and control keys reach the shell as the test's bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function send(self: ScreenSession, text: string): void {
    ///   this.writer.write(Buffer.from(text));
    /// }
    /// ```
    pub fn send(
        &mut self,
        text: &str,
    ) {
        // `self.writer.lock()` borrows the shared writer for this one write.
        let mut guard = self.writer.lock().expect("lock pty writer");
        // `let Some(writer) = guard.as_mut()` borrows the open master file or panics after finish.
        let Some(writer) = guard.as_mut() else {
            panic!("write to a finished shell session");
        };
        writer
            .write_all(text.as_bytes())
            .expect("write to pseudo-terminal");
        writer.flush().expect("flush pseudo-terminal input");
    }

    /// What:
    /// Sends one line followed by a carriage return,
    /// as Enter does.
    /// Why:
    /// The shell's line editor accepts a command or an empty line on carriage return.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendLine(self: ScreenSession, line: string): void { this.send(line + '\r'); }
    /// ```
    pub fn send_line(
        &mut self,
        line: &str,
    ) {
        // `format!("{line}\r")` builds the line text and the Enter key.
        let text: String = format!("{line}\r");
        self.send(&text);
    }

    /// What:
    /// Waits until the screen satisfies `ready`,
    /// feeding every arriving byte to the terminal.
    /// `label` and `ready` are borrowed;
    /// `limit` is copied;
    /// the returned snapshot is the matching screen.
    /// Why:
    /// Screen tests wait with a deadline for a prompt or a message without guessing sleeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForScreen(self: ScreenSession, label: string, limitMs: number, ready: (s: ScreenSnapshot) => boolean): ScreenSnapshot
    /// ```
    pub fn wait_for_screen(
        &mut self,
        label: &str,
        limit: Duration,
        mut ready: impl FnMut(&ScreenSnapshot) -> bool,
    ) -> ScreenSnapshot {
        // `Instant::now() + limit` sets the deadline for this whole wait.
        let deadline: Instant = Instant::now() + limit;
        loop {
            self.feed_pending();
            // `self.snapshot()` builds the owned screen view the predicate reads.
            let snapshot: ScreenSnapshot = self.snapshot();
            if ready(&snapshot) {
                return snapshot;
            }
            let now: Instant = Instant::now();
            if now >= deadline {
                panic!(
                    "timed out waiting for {label}; screen:\n{}\ncollected: {}",
                    snapshot.text(),
                    String::from_utf8_lossy(&self.collected)
                );
            }
            let wait: Duration = std::cmp::min(deadline - now, POLL_INTERVAL);
            match self.receiver.recv_timeout(wait) {
                Ok(chunk) => self.feed(chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    self.feed_pending();
                    let last_snapshot: ScreenSnapshot = self.snapshot();
                    if ready(&last_snapshot) {
                        return last_snapshot;
                    }
                    panic!(
                        "terminal closed while waiting for {label}; screen:\n{}\ncollected: {}",
                        last_snapshot.text(),
                        String::from_utf8_lossy(&self.collected)
                    );
                }
            }
        }
    }

    /// What:
    /// Waits until a file exists while feeding terminal bytes to the emulated terminal,
    /// or fails with the waited-for label and path after `limit`.
    /// `label` and `path` are borrowed;
    /// `limit` is copied.
    /// Why:
    /// A real terminal answers shell queries while a person waits,
    /// so waiting on a marker file must keep the emulated terminal fed and its replies sent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForFile(self: ScreenSession, label: string, path: string, limitMs: number): void
    /// ```
    pub fn wait_for_file(
        &mut self,
        label: &str,
        path: &Path,
        limit: Duration,
    ) {
        // `format!` builds the wait label with the marker path for a failure message that names it.
        let described_label: String = format!("{label}: {}", path.display());
        // `wait_for_screen` keeps feeding terminal bytes and answers shell queries until the file exists.
        let _snapshot: ScreenSnapshot =
            self.wait_for_screen(&described_label, limit, |_screen| return path.exists());
    }

    /// What:
    /// Collects terminal bytes for a fixed span and feeds them all to the terminal.
    /// Why:
    /// Tests check that nothing arrives in a quiet span or while a command runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collectFor(self: ScreenSession, durationMs: number): void
    /// ```
    pub fn collect_for(
        &mut self,
        duration: Duration,
    ) {
        // `Instant::now() + duration` sets the end of the collection span.
        let deadline: Instant = Instant::now() + duration;
        while Instant::now() < deadline {
            let wait: Duration = std::cmp::min(deadline - Instant::now(), POLL_INTERVAL);
            match self.receiver.recv_timeout(wait) {
                Ok(chunk) => self.feed(chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        self.feed_pending();
    }

    /// What:
    /// Ends the shell session cleanly and returns every collected terminal byte.
    /// `Vec<u8>` is the owned byte list (sibling:
    /// `&[u8]`,
    /// borrowed).
    /// Why:
    /// Exiting leaves no shell process after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finish(self: ScreenSession): Uint8Array
    /// ```
    pub fn finish(mut self) -> Vec<u8> {
        // Asking the shell to exit closes it and its pseudo-terminal.
        self.send_line("exit");
        // `Instant::now() + 3s` bounds the wait for the shell's exit.
        let deadline: Instant = Instant::now() + Duration::from_secs(3);
        let mut exited: bool = false;
        while Instant::now() < deadline {
            self.feed_pending();
            match self.child.try_wait() {
                Ok(Some(_status)) => {
                    exited = true;
                    break;
                }
                Ok(None) => match self.receiver.recv_timeout(POLL_INTERVAL) {
                    Ok(chunk) => self.feed(chunk),
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                Err(_) => break,
            }
        }
        if !exited {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        // Closing the shared writer ends the terminal pair when no listener holds another copy.
        {
            let mut guard = self.writer.lock().expect("lock pty writer");
            let _closed: Option<std::fs::File> = guard.take();
        }
        self.collect_for(Duration::from_millis(50));
        self.waited = true;
        return self.collected.clone();
    }
}

impl Drop for ScreenSession {
    /// What:
    /// Ends and reaps the shell session if a test failed before it finished.
    /// Why:
    /// A failed assertion must not leave a shell process running after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // finalizer: close writer, kill child, wait
    /// ```
    fn drop(&mut self) {
        if self.waited {
            return;
        }
        {
            let mut guard = self.writer.lock().expect("lock pty writer during drop");
            let _closed: Option<std::fs::File> = guard.take();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

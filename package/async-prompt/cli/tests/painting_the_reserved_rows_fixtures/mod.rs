#![allow(dead_code)]
//! What:
//! Shared fixtures for the reserved-row painting tests:
//! disposable folders under the package's build folder,
//! stand-in commands and a configuration writer,
//! and a real `bash --norc --noprofile -i` session on a pseudo-terminal that records every byte.
//! Why:
//! No test writes under `/tmp` or touches a real home,
//! and checking the bytes the worker writes needs a real controlling terminal owned by the shell.

/// Import the shared fixture search path builder.
/// What:
/// `a_search_path_without_an_installed_async_prompt` builds a fixture `PATH` from the machine's folders
/// with every installed `async-prompt` copy left out of reach.
/// Why:
/// The missing-program test must find no `async-prompt` on the fixture's `PATH`,
/// although the machine has one installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withOnlyTheFixturesAsyncPrompt } from './a_search_path_without_an_installed_async_prompt/mod.ts';
/// ```
#[path = "../a_search_path_without_an_installed_async_prompt/mod.rs"]
mod a_search_path_without_an_installed_async_prompt;

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the file functions.
/// What:
/// `fs` makes folders,
/// writes files,
/// sets permissions and removes the disposable folder.
/// Why:
/// Every fixture creates real configuration,
/// state and stand-in files for the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the operating system text type.
/// What:
/// `OsString` is an owned string whose bytes may be any the operating system allows.
/// Its sibling `String` is always valid UTF-8.
/// Why:
/// Child environments and `PATH` entries are kept as the operating system gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;

/// Import the raw and owned descriptor types.
/// What:
/// `OwnedFd` owns one operating system descriptor and `BorrowedFd` lends one without closing it.
/// Why:
/// The pseudo-terminal master and slave become files and the child's pre-exec step borrows the slave number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: descriptors are plain numbers in Node.
/// ```
use std::os::fd::{
    BorrowedFd,
    OwnedFd,
};

/// Import the Unix permission constructor.
/// What:
/// `PermissionsExt` adds numeric modes such as `0o700` and `0o755` to file permissions.
/// Why:
/// The runtime folder stands in for `$XDG_RUNTIME_DIR` and a stand-in command must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's chmodSync sets the same permission bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the Unix command extension trait.
/// What:
/// `CommandExt` adds `pre_exec`,
/// code that runs in the child between fork and exec.
/// Why:
/// The bash child must become a session leader and take the pseudo-terminal as its controlling terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::os::unix::process::CommandExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Fixture helpers take borrowed folders and return owned paths they built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process types and stream selections.
/// What:
/// `Child` is a started program handle,
/// `Command` describes a program and `Stdio` picks its streams.
/// Why:
/// The bash session starts with its three streams on the pseudo-terminal and is ended deterministically.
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
/// // Built in, so there is nothing to import: JS runs on one thread.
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
/// A reader thread waits on the pseudo-terminal while the test waits with a deadline for bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: MessageChannel serves this role.
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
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
/// `Duration` is a span of time and `Instant` a monotonic moment.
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
};

/// Import the read and write traits.
/// What:
/// `Read` gives `read` on the pseudo-terminal master and `Write` gives `write_all` and `flush`.
/// Why:
/// The test reads the terminal output and types commands into the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams carry these methods in Node.
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the epoch clock and constant.
/// What:
/// `SystemTime` is the wall clock and `UNIX_EPOCH` the moment it counts from.
/// Why:
/// A scratch folder name includes a time number so runs in parallel processes do not collide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() gives milliseconds.
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the pseudo-terminal calls.
/// What:
/// `openpt`,
/// `grantpt`,
/// `unlockpt` and `ioctl_tiocgptpeer` open the master and slave sides of a terminal.
/// Why:
/// The worker opens `/dev/tty`,
/// so the shell needs a real controlling terminal whose bytes the test can read.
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
/// The prompt layout tests need a known window width for wrapping and cutting rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call for terminal window size on a raw descriptor.
/// ```
use rustix::termios::{
    Winsize,
    tcsetwinsize,
};

/// What:
/// The shell script that starts a painted worker in the interactive shell.
/// `include_str!` copies the script into the test binary while it is built,
/// so it is read from a file with its own extension rather than written inside a Rust string.
/// Why:
/// The liveness pipe and controlling terminal must belong to the real interactive shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startScript = readFileSync(new URL('./start_a_painted_worker_in_bash.bash', import.meta.url), 'utf8');
/// ```
const START_A_PAINTED_WORKER: &str = include_str!("start_a_painted_worker_in_bash.bash");

/// What:
/// The mode that keeps the fixture runtime folder owner-only.
/// `u32` is the whole number type `Permissions::from_mode` takes (siblings:
/// `u64`,
/// `i32`).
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
/// The mode that makes a script executable.
/// `u32` is used for the same reason as `PRIVATE_FOLDER_MODE`.
/// Why:
/// The bash fixture script and stand-in commands need execute bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
const EXECUTABLE_MODE: u32 = 0o755;

/// What:
/// The sleep between two looks in a bounded wait.
/// Why:
/// The pause avoids spinning while still noticing a fast file or process change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL = 10;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
/// The prompt text every fixture bash session shows.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// The test waits for this text to know bash is ready for its next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_TEXT = 'P> ';
/// ```
pub const PROMPT_TEXT: &str = "P> ";

/// What:
/// The initial frame every fixture gets its own number from.
/// Why:
/// The counter starts at zero and gives every scratch folder a unique suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = 0n;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// One fresh scratch folder with its own home,
/// runtime,
/// configuration,
/// state and stand-in folders.
/// Why:
/// Tests share one helper so no fixture touches a real home,
/// runtime folder or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PaintedPromptScratch {
///   path: string;
///   environment: Map<string, string>;
///   dir(relative: string): string;
/// }
/// ```
pub struct PaintedPromptScratch {
    root: PathBuf,
    home: PathBuf,
    runtime: PathBuf,
    config_home: PathBuf,
    state_home: PathBuf,
    bin: PathBuf,
    environment: std::collections::BTreeMap<OsString, OsString>,
    start_script: PathBuf,
}

impl PaintedPromptScratch {
    /// What:
    /// Makes a fresh disposable fixture folder for one named test.
    /// Why:
    /// Every test gets its own folders and removes them when dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): PaintedPromptScratch
    /// ```
    pub fn new(name: &str) -> PaintedPromptScratch {
        // `env!("CARGO_MANIFEST_DIR")` is this package's folder known at compile time.
        let scratch_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("painted-prompt-test-scratch");
        // `fs::create_dir_all(&scratch_root)` makes the root and any missing parents.
        fs::create_dir_all(&scratch_root).expect("make painted prompt scratch root");
        // A time number and counter keep parallel test processes apart.
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let next: u64 = NEXT_FOLDER_NUMBER.fetch_add(1, Ordering::Relaxed);
        let folder_name: String = format!("{name}-{}-{time_number}-{next}", std::process::id());
        let root: PathBuf = scratch_root.join(folder_name);
        let home: PathBuf = root.join("home");
        let runtime: PathBuf = root.join("runtime");
        let config_home: PathBuf = root.join("config-home");
        let state_home: PathBuf = root.join("state-home");
        let bin: PathBuf = root.join("bin");
        // `for folder in [...]` creates each fixture folder and its parents.
        for folder in [&home, &runtime, &config_home, &state_home, &bin] {
            fs::create_dir_all(folder).expect("make painted prompt fixture folder");
        }
        // The runtime folder is private like `$XDG_RUNTIME_DIR`.
        fs::set_permissions(&runtime, fs::Permissions::from_mode(PRIVATE_FOLDER_MODE))
            .expect("keep fixture runtime folder private");
        // The child environment starts from this process's variables.
        let mut environment: std::collections::BTreeMap<OsString, OsString> =
            std::env::vars_os().collect();
        // Every Git variable is removed so an inherited one cannot point at another repository.
        let git_names: Vec<OsString> = environment
            .keys()
            .filter(|key| return key.to_string_lossy().starts_with("GIT_"))
            .cloned()
            .collect();
        for key in git_names {
            environment.remove(&key);
        }
        // The session bus variable is removed so no fixture child reaches the session bus.
        environment.remove(&OsString::from("DBUS_SESSION_BUS_ADDRESS"));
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
        environment.insert(OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1"));
        environment.insert(
            OsString::from("GIT_CEILING_DIRECTORIES"),
            root.clone().into_os_string(),
        );
        environment.insert(
            OsString::from("CARGO_TARGET_DIR"),
            root.clone().into_os_string(),
        );
        environment.insert(OsString::from("TERM"), OsString::from("xterm"));
        environment.insert(OsString::from("LANG"), OsString::from("C.UTF-8"));
        environment.insert(OsString::from("LC_ALL"), OsString::from("C.UTF-8"));
        environment.insert(OsString::from("PS1"), OsString::from(PROMPT_TEXT));
        let old_path: OsString = environment
            .get(&OsString::from("PATH"))
            .cloned()
            .unwrap_or_else(|| return OsString::from("/usr/bin:/bin"));
        // What: `with_only_the_fixtures_async_prompt(&bin, old_path.as_os_str(), &root)` builds the fixture `PATH` (each `&` borrows a path, `.as_os_str()` borrows the owned `PATH` as `OsStr`).
        // Why: the fixture bin comes first and the machine folders must hold no installed `async-prompt`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newPath = withOnlyTheFixturesAsyncPrompt(bin, oldPath, root);
        // environment.set('PATH', newPath);
        // ```
        let new_path: OsString =
            a_search_path_without_an_installed_async_prompt::with_only_the_fixtures_async_prompt(
                &bin,
                old_path.as_os_str(),
                &root,
            );
        environment.insert(OsString::from("PATH"), new_path);
        // The start script is written into the fixture and made executable.
        let start_script: PathBuf = root.join("start_a_painted_worker_in_bash.bash");
        fs::write(&start_script, START_A_PAINTED_WORKER).expect("write start script");
        fs::set_permissions(&start_script, fs::Permissions::from_mode(EXECUTABLE_MODE))
            .expect("make start script executable");
        return PaintedPromptScratch {
            root,
            home,
            runtime,
            config_home,
            state_home,
            bin,
            environment,
            start_script,
        };
    }

    /// What:
    /// Borrows the fixture's root folder.
    /// Why:
    /// Tests join relative names onto it for working folders and marker files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.root; }
    /// ```
    pub fn path(&self) -> &Path {
        return &self.root;
    }

    /// What:
    /// Borrows the fixture's private runtime folder.
    /// Why:
    /// Tests find the prompt's results folder under this stand-in for `$XDG_RUNTIME_DIR`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get runtime(): string { return this.runtime; }
    /// ```
    pub fn runtime(&self) -> &Path {
        return &self.runtime;
    }

    /// What:
    /// Gives the folder under `XDG_STATE_HOME` where the worker writes folder state.
    /// Why:
    /// Tests read the recorded row count from this folder's state file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get stateDirectory(): string { return join(this.state_home, 'monochromatic-dev', 'async-prompt'); }
    /// ```
    pub fn state_directory(&self) -> PathBuf {
        return self
            .state_home
            .join("monochromatic-dev")
            .join("async-prompt");
    }

    /// What:
    /// Borrows the command-line environment every fixture child receives.
    /// Why:
    /// Bash and the worker start with the same disposable home,
    /// runtime,
    /// configuration and state folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get environment(): Map<string, string> { return this.environment; }
    /// ```
    pub fn environment(&self) -> &std::collections::BTreeMap<OsString, OsString> {
        return &self.environment;
    }

    /// What:
    /// Sets one variable in the fixture's environment map.
    /// Why:
    /// A test tells a stand-in where to write its started marker or where to wait for a trigger.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function setVariable(name: string, value: string): void { this.environment.set(name, value); }
    /// ```
    pub fn set_variable(
        &mut self,
        name: &str,
        value: &str,
    ) {
        self.environment
            .insert(OsString::from(name), OsString::from(value));
    }

    /// What:
    /// Makes a folder below the fixture root and returns its path.
    /// Why:
    /// Working folders and marker folders are built inside the disposable fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dir(relative: string): string
    /// ```
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        let folder: PathBuf = self.root.join(relative);
        fs::create_dir_all(&folder).expect("make painted prompt folder");
        return folder;
    }

    /// What:
    /// Writes a file below the fixture,
    /// making its parent folders first.
    /// Why:
    /// Tests place marker files,
    /// configuration files and scripts at known paths.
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
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make fixture file parent folder");
        }
        fs::write(path, content).expect("write painted prompt fixture file");
    }

    /// What:
    /// Writes one executable stand-in command into the fixture's `bin` folder.
    /// Why:
    /// A configured slow segment finds and runs this stand-in first on the fixture's `PATH`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeStandIn(name: string, body: string): void
    /// ```
    pub fn write_stand_in(
        &self,
        name: &str,
        body: &str,
    ) {
        let script: String = format!("#!/bin/sh\n{body}\n");
        let path: PathBuf = self.bin.join(name);
        fs::write(&path, script).expect("write stand-in command");
        fs::set_permissions(&path, fs::Permissions::from_mode(EXECUTABLE_MODE))
            .expect("make stand-in command executable");
    }

    /// What:
    /// Writes the fixture's `.jsonc` configuration file.
    /// Why:
    /// The worker reads configuration from `${XDG_CONFIG_HOME}/monochromatic-dev/async-prompt/`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeConfiguration(content: string): void
    /// ```
    pub fn write_configuration(
        &self,
        content: &str,
    ) {
        let folder: PathBuf = self
            .config_home
            .join("monochromatic-dev")
            .join("async-prompt");
        self.write_file(&folder.join("prompt.jsonc"), content);
    }

    /// What:
    /// Starts a real `bash --norc --noprofile -i` session on a fresh pseudo-terminal in `working_folder`.
    /// `columns` is the terminal width in columns.
    /// Why:
    /// Only a real interactive bash with a controlling terminal runs the prompt worker the way a person's shell does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startBash(workingFolder: string, columns: number): InteractiveBash
    /// ```
    pub fn start_bash(
        &self,
        working_folder: &Path,
        columns: u16,
    ) -> InteractiveBash {
        // The pseudo-terminal master and slave are opened in the same way as the render tests' bash helper.
        let master: OwnedFd =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC)
                .expect("open pseudo-terminal master");
        grantpt(&master).expect("grant pseudo-terminal");
        unlockpt(&master).expect("unlock pseudo-terminal");
        let slave: OwnedFd = ioctl_tiocgptpeer(&master, OpenptFlags::RDWR | OpenptFlags::NOCTTY)
            .expect("open pseudo-terminal slave");
        // The terminal keeps 24 rows and the requested column count.
        let winsize: Winsize = Winsize {
            ws_row: 24,
            ws_col: columns,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        tcsetwinsize(&master, winsize).expect("set pseudo-terminal size");
        let master_file: std::fs::File = std::fs::File::from(master);
        let master_writer: std::fs::File = master_file.try_clone().expect("clone pty master");
        let slave_in: std::fs::File =
            std::fs::File::from(slave.try_clone().expect("clone pty slave for stdin"));
        let slave_out: std::fs::File =
            std::fs::File::from(slave.try_clone().expect("clone pty slave for stdout"));
        let slave_err: std::fs::File = std::fs::File::from(slave);
        let controlling_slave: OwnedFd = slave_in
            .try_clone()
            .expect("duplicate pty slave for controlling terminal")
            .into();
        let controlling_number: i32 = std::os::fd::AsRawFd::as_raw_fd(&controlling_slave);
        let mut command: Command = Command::new("bash");
        command.args(["--norc", "--noprofile", "-i"]);
        command.env_clear();
        command.envs(self.environment());
        command.current_dir(working_folder);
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
        let child: Child = command.spawn().expect("start bash on a pseudo-terminal");
        std::mem::drop(controlling_slave);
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
        return InteractiveBash {
            child,
            writer: Some(master_writer),
            receiver,
            collected: Vec::new(),
            waited: false,
        };
    }

    /// What:
    /// Borrows the path of the sourced start script inside this fixture.
    /// Why:
    /// A test types a `source` command naming this script to start a worker in the interactive shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get startScript(): string { return this.start_script; }
    /// ```
    pub fn start_script(&self) -> &Path {
        return &self.start_script;
    }
}

impl Drop for PaintedPromptScratch {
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
/// One running `bash --norc --noprofile -i` session whose terminal bytes this test can read.
/// Why:
/// The worker paints through `/dev/tty`,
/// so the test must keep the pty reader and writer alive while typing commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InteractiveBash {
///   sendLine(line: string): void;
///   waitForBytes(needle: Uint8Array, timeoutMs: number): number;
///   collected(): Uint8Array;
///   finish(): Uint8Array;
/// }
/// ```
pub struct InteractiveBash {
    child: Child,
    writer: Option<std::fs::File>,
    receiver: Receiver<Vec<u8>>,
    collected: Vec<u8>,
    waited: bool,
}

impl InteractiveBash {
    /// What:
    /// Sends text exactly as given to the terminal input.
    /// Why:
    /// Typed commands and keys reach bash's readline as the test's bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function send(text: string): void { writer.write(Buffer.from(text)); }
    /// ```
    pub fn send(
        &mut self,
        text: &str,
    ) {
        // What:
        // `let Some(writer) = self.writer.as_mut()` borrows the master writer or panics after finish.
        // Why:
        // Tests write only while the session is open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.write(Buffer.from(text));
        // ```
        let Some(writer) = self.writer.as_mut() else {
            panic!("write to a finished bash session");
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
    /// Bash's readline accepts a command on carriage return.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendLine(line: string): void { send(line + '\r'); }
    /// ```
    pub fn send_line(
        &mut self,
        line: &str,
    ) {
        // `format!("{line}\r")` builds the command and Enter key.
        let text: String = format!("{line}\r");
        self.send(&text);
    }

    /// What:
    /// Waits until the collected terminal bytes contain `needle` and returns the index after it.
    /// Why:
    /// Tests wait for the prompt,
    /// a paint sequence or a command's output with a bounded deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForBytes(needle: Uint8Array, limitMs: number): number
    /// ```
    pub fn wait_for_bytes(
        &mut self,
        label: &str,
        needle: &[u8],
        limit: Duration,
    ) -> usize {
        return self.wait_for_bytes_after(label, 0, needle, limit);
    }

    /// What:
    /// Waits until the collected terminal bytes from `start` on contain `needle` and returns the index after it.
    /// Why:
    /// A test wants the prompt or marker that comes after a particular command rather than an earlier one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForBytesAfter(start: number, needle: Uint8Array, limitMs: number): number
    /// ```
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
            match self.receiver.recv_timeout(Duration::from_millis(20)) {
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

    /// What:
    /// Collects terminal bytes for `duration` and then returns.
    /// Why:
    /// A test checks that no late paint arrives in a quiet span after the pipe closes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collectFor(durationMs: number): void
    /// ```
    pub fn collect_for(
        &mut self,
        duration: Duration,
    ) {
        let deadline: Instant = Instant::now() + duration;
        while Instant::now() < deadline {
            match self.receiver.recv_timeout(Duration::from_millis(20)) {
                Ok(chunk) => self.collected.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    /// What:
    /// Borrows every terminal byte collected so far.
    /// Why:
    /// Tests check paint sequences and confirm no paint appears after a recorded point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collected(): Uint8Array { return this.collected; }
    /// ```
    pub fn collected(&self) -> &[u8] {
        return &self.collected;
    }

    /// What:
    /// Ends the bash session cleanly and returns every collected terminal byte.
    /// Why:
    /// Exiting closes the shell's liveness pipe and leaves no process after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finish(): Uint8Array
    /// ```
    pub fn finish(mut self) -> Vec<u8> {
        // Asking bash to exit closes the shell and its liveness pipe.
        self.send_line("exit");
        let deadline: Instant = Instant::now() + A_HANG;
        let mut exited: bool = false;
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_status)) => {
                    exited = true;
                    break;
                }
                Ok(None) => thread::sleep(POLL_INTERVAL),
                Err(_) => break,
            }
        }
        if !exited {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        // Closing the writer ends the terminal pair and lets the reader thread finish.
        let _closed: Option<std::fs::File> = self.writer.take();
        self.collect_for(Duration::from_millis(50));
        self.waited = true;
        // A shell that never ends costs its test the whole limit every time and shows it nowhere else,
        // as when the test left typed text on the line that `exit` then joined.
        assert!(
            exited || Instant::now() < deadline,
            "the shell did not end after `exit`; collected: {}",
            String::from_utf8_lossy(&self.collected)
        );
        return self.collected.clone();
    }
}

impl Drop for InteractiveBash {
    /// What:
    /// Ends and reaps the bash session if a test failed before it finished.
    /// Why:
    /// A failed assertion must not leave a shell and worker process running after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // finalizer: close writer, kill child, wait
    /// ```
    fn drop(&mut self) {
        if self.waited {
            return;
        }
        let _closed: Option<std::fs::File> = self.writer.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// One cursor-save-to-restore paint sequence read from terminal bytes.
/// Why:
/// Tests check how many rows were painted,
/// what each row showed and that the cursor was restored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PaintSequence = { movedDownRows: number; movedUpRows: number; insertedRows: number; rows: string[]; raw: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaintSequence {
    /// How many index-down moves came before the save when rows were inserted.
    pub moved_down_rows: usize,
    /// The row count the CSI A move named.
    pub moved_up_rows: usize,
    /// How many insert-line rows the CSI L sequence named,
    /// zero when none.
    pub inserted_rows: usize,
    /// Each painted row's visible text with style sequences removed.
    pub rows: Vec<String>,
    /// The whole raw sequence from the first move through ESC 8.
    pub raw: Vec<u8>,
}

/// What:
/// Finds the first position of `needle` inside `haystack`.
/// `Option<usize>` is the byte index or `None` when absent.
/// Why:
/// Waiting for bytes and parsing paint sequences both need a simple byte search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findBytes(haystack: Uint8Array, needle: Uint8Array): number | undefined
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

/// What:
/// Tests whether `bytes` from `start` on contains `needle`.
/// Why:
/// A test asks whether any paint sequence appears after the pipe closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containsBytesAfter(bytes: Uint8Array, start: number, needle: Uint8Array): boolean
/// ```
pub fn contains_bytes_after(
    bytes: &[u8],
    start: usize,
    needle: &[u8],
) -> bool {
    return find_bytes(&bytes[start..], needle).is_some();
}

/// What:
/// Removes ANSI CSI style sequences from row bytes and decodes the visible text.
/// Why:
/// Tests check painted row text and the cut mark without style bytes getting in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visible_row(bytes: Uint8Array): string
/// ```
fn visible_row(bytes: &[u8]) -> String {
    let mut visible: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == 0x1b && bytes.get(index + 1) == Some(&b'[') {
            let mut cursor: usize = index + 2;
            while cursor < bytes.len() && !(0x40..=0x7e).contains(&bytes[cursor]) {
                cursor += 1;
            }
            index = cursor.saturating_add(1);
            continue;
        }
        visible.push(bytes[index]);
        index += 1;
    }
    return String::from_utf8(visible).expect("painted row is UTF-8");
}

/// What:
/// Reads every paint sequence from the collected terminal bytes in order.
/// Why:
/// The test checks the exact rows and reserved row count the worker wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintSequences(bytes: Uint8Array): PaintSequence[]
/// ```
pub fn paint_sequences(bytes: &[u8]) -> Vec<PaintSequence> {
    let mut sequences: Vec<PaintSequence> = Vec::new();
    let mut position: usize = 0;
    while position < bytes.len() {
        let prefix = b"\x1b7\x1b[";
        let save_position: usize = match find_bytes(&bytes[position..], b"\x1b7\x1b[") {
            Some(offset) => position + offset,
            None => break,
        };
        let mut raw_start: usize = save_position;
        while raw_start >= position + 2 && &bytes[raw_start - 2..raw_start] == b"\x1bD" {
            raw_start -= 2;
        }
        // Only count the index moves directly before the save.
        let moved_down_rows: usize = (save_position - raw_start) / 2;
        if !bytes[save_position..].starts_with(prefix) {
            position = save_position + 1;
            continue;
        }
        let digits_start: usize = save_position + prefix.len();
        let mut cursor: usize = digits_start;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        if cursor == digits_start || bytes.get(cursor) != Some(&b'A') {
            position = save_position + 1;
            continue;
        }
        let digits_text: &str =
            std::str::from_utf8(&bytes[digits_start..cursor]).expect("digit text is UTF-8");
        let moved_up_rows: usize = digits_text.parse().expect("row count is a number");
        let mut row_cursor: usize = cursor + 1;
        let mut inserted_rows: usize = 0;
        if bytes.get(row_cursor) == Some(&0x1b) && bytes.get(row_cursor + 1) == Some(&b'[') {
            let count_start: usize = row_cursor + 2;
            let mut count_cursor: usize = count_start;
            while count_cursor < bytes.len() && bytes[count_cursor].is_ascii_digit() {
                count_cursor += 1;
            }
            if count_cursor > count_start && bytes.get(count_cursor) == Some(&b'L') {
                let count_text: &str = std::str::from_utf8(&bytes[count_start..count_cursor])
                    .expect("digit text is UTF-8");
                inserted_rows = count_text.parse().expect("insert count is a number");
                row_cursor = count_cursor + 1;
            }
        }
        let mut rows: Vec<String> = Vec::new();
        let mut parsed: bool = true;
        for index in 0..moved_up_rows {
            // What:
            // `b"\r\x1b[K"` is the carriage return and erase-to-end that precedes each row's text.
            // `&[u8]` is borrowed bytes (sibling: `Vec<u8>`, owned).
            // Why:
            // The worker erases at column zero before writing a row so no erase follows a full-width row.
            if !bytes[row_cursor..].starts_with(b"\r\x1b[K") {
                parsed = false;
                break;
            }
            row_cursor += b"\r\x1b[K".len();
            let row_start: usize = row_cursor;
            // What:
            // `row_end` is where this row's text ends before the next row move or the cursor restore.
            // `usize` indexes the borrowed paint bytes (siblings: `u32`, `u64`).
            // Why:
            // The parser reads each row's text between its erase and its terminator.
            let row_end: usize = if index + 1 < moved_up_rows {
                let Some(offset) = find_bytes(&bytes[row_cursor..], b"\x1b[1B") else {
                    parsed = false;
                    break;
                };
                let end: usize = row_cursor + offset;
                row_cursor = end + b"\x1b[1B".len();
                end
            } else {
                let Some(offset) = find_bytes(&bytes[row_cursor..], b"\x1b8") else {
                    parsed = false;
                    break;
                };
                let end: usize = row_cursor + offset;
                row_cursor = end;
                end
            };
            rows.push(visible_row(&bytes[row_start..row_end]));
        }
        if parsed
            && bytes.get(row_cursor) == Some(&0x1b)
            && bytes.get(row_cursor + 1) == Some(&b'8')
        {
            let raw_end: usize = row_cursor + 2;
            sequences.push(PaintSequence {
                moved_down_rows,
                moved_up_rows,
                inserted_rows,
                rows,
                raw: bytes[raw_start..raw_end].to_vec(),
            });
            position = raw_end;
            continue;
        }
        position = save_position + 1;
    }
    return sequences;
}

/// What:
/// Waits until `condition` is true or the given limit passes,
/// failing the test on the deadline.
/// `Duration` is the span of time the wait may take.
/// Why:
/// Every wait in these tests is bounded and names what it was waiting for when it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntil(label: string, limitMs: number, condition: () => boolean): void
/// ```
pub fn wait_until(
    label: &str,
    limit: Duration,
    mut condition: impl FnMut() -> bool,
) {
    let deadline: Instant = Instant::now() + limit;
    loop {
        if condition() {
            return;
        }
        if Instant::now() >= deadline {
            panic!("timed out waiting for {label}");
        }
        thread::sleep(POLL_INTERVAL);
    }
}

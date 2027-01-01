#![allow(dead_code)]
//! What:
//! Shared fixtures for the PowerShell on Windows screen tests:
//! a disposable home and folders,
//! a copied `async-prompt` program on `PATH`,
//! a generated hook loaded by PowerShell's profile,
//! stand-in slow segment processes,
//! and a real interactive `pwsh` on a ConPTY whose bytes feed an `alacritty_terminal` screen.
//! Why:
//! Only real PowerShell bytes read through an emulated terminal show whether a result
//! repaints with no key pressed and whether typed text and worker processes behave.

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

/// Import the environment readers.
/// What:
/// `std::env` reads this test process's own path and variables,
/// and builds child environments.
/// Why:
/// The helper roles learn their marker paths from variables and find `pwsh` through `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env holds the variables.
/// ```
use std::env;

/// Import the owned environment text type.
/// What:
/// `OsString` owns operating system text that is not necessarily UTF-8;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// The fixture builds a complete environment map and hands its variables to portable-pty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` creates folders,
/// copies the built program and writes and reads fixture files.
/// Why:
/// Configuration,
/// hook files,
/// marker files and the copied binary all live in the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the read and write traits.
/// What:
/// `Read` gives `read` on the pseudo-console output reader and `Write` gives `write_all` and `flush`.
/// Why:
/// A reader thread reads terminal bytes while tests type keys into the pseudo-console writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams carry these methods in Node.
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers borrow fixture folders and return owned paths for files,
/// markers and processes.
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
/// `Command` describes a helper program,
/// `Child` is its running handle and `Stdio` selects its streams.
/// Why:
/// The fixture starts helper processes as slow segments and as their grandchildren.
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
/// `AtomicU64` is a 64-bit whole number changed safely by parallel tests;
/// its sibling `Mutex<u64>` would add a lock nobody needs.
/// Why:
/// Each scratch folder gets a unique number inside this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS runs on one thread.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the message channel and its timeout error.
/// What:
/// `mpsc::channel` makes a one-way byte queue between the reader thread and the test;
/// `RecvTimeoutError` says whether a wait timed out or the channel ended.
/// Why:
/// Reading a pseudo-console blocks,
/// so the test reads terminal bytes with a deadline.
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
/// `Arc` keeps one value alive across threads and `Mutex` lets one thread hold it at a time.
/// Why:
/// The test writes typed keys and the terminal query listener writes answers through one writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's event loop serializes writes on one stream on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Import the thread starter and sleep function.
/// What:
/// `thread::spawn` starts a function beside the caller and `thread::sleep` pauses a helper or wait.
/// Why:
/// Terminal reading runs on its own thread and bounded waits pause between checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// // Built in: setTimeout pauses.
/// ```
use std::thread;

/// Import the clock types.
/// What:
/// `Duration` is a span of time and `Instant` a moment on the monotonic clock.
/// Why:
/// Every wait and process check has a deadline so a fault fails instead of hanging.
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

/// Import portable-pty's child trait.
/// What:
/// `Child` is the started shell process with `try_wait` and `kill`;
/// `std::process::Child` is another type for ordinary child processes.
/// Why:
/// The test waits for the shell to exit and ends it when a test fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type IPty } from 'node-pty';
/// ```
use portable_pty::Child as PtyChild;

/// Import portable-pty's command builder.
/// What:
/// `CommandBuilder` holds a program,
/// its arguments,
/// its folder and its environment for a pseudo-console spawn.
/// Why:
/// Starting `pwsh` on ConPTY needs the builder's pseudo-console process creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::CommandBuilder;

/// Import portable-pty's master side trait.
/// What:
/// `MasterPty` is the device side of a pseudo-console,
/// with a reader,
/// a writer and a window size.
/// Why:
/// The test keeps the master alive while reading output and writing keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type IPty } from 'node-pty';
/// ```
use portable_pty::MasterPty;

/// Import portable-pty's terminal size record.
/// What:
/// `PtySize` is the row,
/// column,
/// pixel width and pixel height of a pseudo-console.
/// Why:
/// The fixture fixes the console's rows and columns for the prompt layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::PtySize;

/// Import portable-pty's native pseudo-terminal constructor.
/// What:
/// `native_pty_system` chooses the operating system's pseudo-terminal,
/// ConPTY on Windows.
/// Why:
/// A real interactive PowerShell needs a console to run its line editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::native_pty_system;

/// Import the terminal event and listener trait.
/// What:
/// `Event` is one message from the emulator to its host and `EventListener` is the host callback.
/// Why:
/// The emulator forwards terminal queries as `Event::PtyWrite` replies through the console writer.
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
/// `Line`,
/// `Column` and `Point` name cells in the terminal's grid.
/// Why:
/// Reading a row's text and the cursor position uses those typed coordinates.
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

/// Import the emulator settings and terminal type.
/// What:
/// `Config` holds emulator modes and `Term` is the grid that parses terminal bytes into rows.
/// Why:
/// Every byte PowerShell prints feeds one `Term` whose screen the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS terminal emulator; xterm.js has this role in browsers.
/// ```
use alacritty_terminal::term::{
    Config,
    Term,
};

/// Import the emulator size record used by its constructor.
/// What:
/// `TermSize` carries the exact columns and screen rows for `Term::new`.
/// Why:
/// The emulated terminal must have the same size as the pseudo-console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TermSize = { columns: number; screenLines: number };
/// ```
use alacritty_terminal::term::test::TermSize;

/// Import the ANSI byte parser.
/// What:
/// `Processor` turns terminal byte chunks into calls on `Term`.
/// Why:
/// Each output chunk must pass through this parser before a screen check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS parser; xterm.js bundles one.
/// ```
use alacritty_terminal::vte::ansi::Processor;

/// Import Win32 handle closing.
/// What:
/// `CloseHandle` releases a kernel handle opened by a liveness check or a process snapshot.
/// Why:
/// Each process check must close its handles so no kernel handle leaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native handle is closed after the check.
/// ```
use windows::Win32::Foundation::CloseHandle;

/// Import the process liveness calls and right.
/// What:
/// `OpenProcess` opens a handle to a process,
/// `GetExitCodeProcess` reads its status,
/// and `PROCESS_QUERY_LIMITED_INFORMATION` requests only the query right.
/// Why:
/// The tests check worker,
/// helper and grandchild processes are alive before an ending and gone after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon would call OpenProcess and GetExitCodeProcess.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcessId,
    GetExitCodeProcess,
    OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Import the process snapshot calls.
/// What:
/// `CreateToolhelp32Snapshot`,
/// `Process32FirstW`,
/// `Process32NextW` and `PROCESSENTRY32W` walk every process to find one process's parent number.
/// Why:
/// A slow segment helper's parent is the `async-prompt` worker,
/// so the test learns the worker's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon would enumerate processes.
/// ```
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot,
    PROCESSENTRY32W,
    Process32FirstW,
    Process32NextW,
    TH32CS_SNAPPROCESS,
};

/// What:
/// The environment variable that switches the configured slow segments on.
/// Why:
/// The configuration names it in `when-env` so only these tests run the helper processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_SWITCH_VARIABLE = 'ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW';
/// ```
pub const SLOW_SWITCH_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW";

/// What:
/// The environment variable naming the file the result helper writes when it starts.
/// Why:
/// The test waits for that marker before typing or triggering the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_STARTED_VARIABLE = 'ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_STARTED';
/// ```
pub const SLOW_STARTED_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_STARTED";

/// What:
/// The environment variable naming the file whose creation releases the result helper.
/// Why:
/// The test chooses when the slow result arrives without sending a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_TRIGGER_VARIABLE = 'ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_TRIGGER';
/// ```
pub const SLOW_TRIGGER_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_TRIGGER";

/// What:
/// The environment variable holding the text the result helper prints.
/// Why:
/// Each test chooses the exact result text its screen wait looks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_VALUE_VARIABLE = 'ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_VALUE';
/// ```
pub const SLOW_VALUE_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_VALUE";

/// What:
/// The environment variable naming the file where the stay-alive helper appends process numbers.
/// Why:
/// Each prompt's worker tree writes one line naming the worker,
/// helper and grandchild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_PIDS_VARIABLE = 'ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_PIDS';
/// ```
pub const SLOW_PIDS_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_PWSH_TEST_SLOW_PIDS";

/// What:
/// The environment variable that tells the stay-alive helper to start its grandchild.
/// Why:
/// The grandchild process runs only when the stay-alive helper spawns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRANDCHILD_VARIABLE = 'ASYNC_PROMPT_WINDOWS_PWSH_TEST_GRANDCHILD';
/// ```
pub const GRANDCHILD_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_PWSH_TEST_GRANDCHILD";

/// What:
/// The prefix the result helper prints before its configured result text.
/// Why:
/// The test binary's own harness also prints lines,
/// so the configuration's output pattern picks only the text after this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_MARKER = 'ASYNC_PROMPT_RESULT:';
/// ```
pub const RESULT_MARKER: &str = "ASYNC_PROMPT_RESULT:";

/// What:
/// The exact test name the configuration runs as the triggered slow segment.
/// Why:
/// The slow segment command runs this one helper test in a fresh test binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_HELPER_TEST_NAME = 'windows_powershell_hook_helper_result_segment';
/// ```
pub const RESULT_HELPER_TEST_NAME: &str = "windows_powershell_hook_helper_result_segment";

/// What:
/// The exact test name the configuration runs as the stay-alive slow segment.
/// Why:
/// This helper records its worker tree and stays alive until the job object ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAY_ALIVE_HELPER_TEST_NAME = 'windows_powershell_hook_helper_stay_alive_segment';
/// ```
pub const STAY_ALIVE_HELPER_TEST_NAME: &str = "windows_powershell_hook_helper_stay_alive_segment";

/// What:
/// The exact test name the stay-alive helper runs as its grandchild.
/// Why:
/// The grandchild proves the worker's job object ends processes below the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRANDCHILD_HELPER_TEST_NAME = 'windows_powershell_hook_helper_grandchild';
/// ```
pub const GRANDCHILD_HELPER_TEST_NAME: &str = "windows_powershell_hook_helper_grandchild";

/// What:
/// The working folder name every fixture prompt shows.
/// Why:
/// Tests wait for this text to know the hook's rendered prompt appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORK_FOLDER_NAME = 'windows-pwsh-screen-work-folder';
/// ```
pub const WORK_FOLDER_NAME: &str = "windows-pwsh-screen-work-folder";

/// What:
/// The sleep between polls in a bounded wait.
/// Why:
/// A poll loop pauses instead of spinning while waiting for a file,
/// screen or process ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL = 20;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// What:
/// The longest a wait may take in these tests.
/// Why:
/// PowerShell startup on a guest is slow,
/// and a broken prompt must fail with its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = A_HANG;
/// ```
pub const WAIT_LIMIT: Duration = A_HANG;

/// What:
/// The number of screen rows every test terminal has.
/// Why:
/// A tall screen keeps several prompts and outputs visible at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCREEN_ROWS = 24;
/// ```
const SCREEN_ROWS: usize = 24;

/// What:
/// The folder under the package's target folder holding these test folders.
/// Why:
/// Rule `ATH` forbids scratch under the system temporary folder,
/// so fixtures live under the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SCRATCH_FOLDER = 'windows-powershell-hook-test-scratch';
/// ```
const TEST_SCRATCH_FOLDER: &str = "windows-powershell-hook-test-scratch";

/// What:
/// The Windows process still-running exit code.
/// It is the `STILL_ACTIVE` value (259) from the Windows API documentation for `GetExitCodeProcess`.
/// Why:
/// `GetExitCodeProcess` returns this value only while the process has not ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STILL_ACTIVE_EXIT_CODE = 259;
/// ```
const STILL_ACTIVE_EXIT_CODE: u32 = 259;

/// What:
/// The counter giving each scratch folder a unique number in this test process.
/// Why:
/// Parallel tests must never share one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = 0n;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// One shot's worker,
/// helper and grandchild process numbers.
/// Why:
/// The tests check all three are alive before an ending and gone after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlowProcesses = { worker: number; helper: number; grandchild: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct SlowProcesses {
    /// The `async-prompt` worker process number.
    pub worker: u32,
    /// The stay-alive slow segment helper process number.
    pub helper: u32,
    /// The grandchild process number the helper started.
    pub grandchild: u32,
}

/// What:
/// Quotes one path in single quotes for a PowerShell command line.
/// Why:
/// PowerShell single-quoted strings escape an embedded single quote by doubling it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotePwshPath(path: string): string { return `'${path.replaceAll("'", "''")}'`; }
/// ```
pub fn quote_pwsh_path(path: &Path) -> String {
    // `.replace('\'', "''")` doubles each quote in the displayed path before wrapping it.
    return format!("'{}'", path.display().to_string().replace('\'', "''"));
}

/// What:
/// Escapes one path as a JSON string literal for the configuration file.
/// Why:
/// Windows paths hold backslashes,
/// which a raw JSON string would read as escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonString = (text: string): string => JSON.stringify(text);
/// ```
pub fn json_string(text: &str) -> String {
    // `serde_json::to_string` writes a quoted JSON string; `expect` takes it out or fails the test.
    return serde_json::to_string(text).expect("serialize test JSON string");
}

/// What:
/// One disposable fixture with its own Windows folders and environment.
/// Why:
/// No test touches a real home,
/// temporary folder,
/// configuration or running worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WindowsPwshScratch {
///   root: string;
///   work: string;
///   environment: Map<string, string>;
///   startShell(columns: number): ScreenSession;
/// }
/// ```
pub struct WindowsPwshScratch {
    /// The root folder of this test's disposable files.
    root: PathBuf,
    /// The disposable home folder used as `HOME` and `USERPROFILE`.
    home: PathBuf,
    /// The disposable per-user temporary folder used as `TEMP` and `TMP`.
    temp: PathBuf,
    /// The disposable `APPDATA` folder.
    appdata: PathBuf,
    /// The disposable `LOCALAPPDATA` folder.
    local_appdata: PathBuf,
    /// The folder holding the fixture's `async-prompt` copy.
    bin: PathBuf,
    /// The working folder the shell starts in.
    work: PathBuf,
    /// The complete environment each shell,
    /// worker and helper receives.
    environment: std::collections::BTreeMap<OsString, OsString>,
    /// The built `async-prompt` executable path.
    real_binary: PathBuf,
    /// The installed PowerShell executable path.
    pwsh: PathBuf,
}

impl WindowsPwshScratch {
    /// What:
    /// Makes a fresh disposable fixture folder for one named test.
    /// Why:
    /// Every test gets its own folders,
    /// hook,
    /// configuration and helper markers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): WindowsPwshScratch
    /// ```
    pub fn new(name: &str) -> WindowsPwshScratch {
        // `env!("CARGO_MANIFEST_DIR")` is this package's folder known at compile time.
        let scratch_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(TEST_SCRATCH_FOLDER);
        // `fs::create_dir_all(&scratch_root)` makes the root and any missing parents.
        fs::create_dir_all(&scratch_root).expect("make Windows PowerShell hook test scratch root");
        // `SystemTime::now` and the process number make a unique folder name.
        let unique: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let next: u64 = NEXT_FOLDER_NUMBER.fetch_add(1, Ordering::Relaxed);
        let root: PathBuf =
            scratch_root.join(format!("{name}-{}-{unique}-{next}", std::process::id()));
        let home: PathBuf = root.join("home");
        let temp: PathBuf = root.join("temp");
        let appdata: PathBuf = root.join("appdata");
        let local_appdata: PathBuf = root.join("local-appdata");
        let bin: PathBuf = root.join("bin");
        let work: PathBuf = root.join(WORK_FOLDER_NAME);
        // `for folder in [...]` creates every fixture folder and its parents.
        for folder in [&home, &temp, &appdata, &local_appdata, &bin, &work] {
            fs::create_dir_all(folder).expect("make Windows PowerShell hook fixture folder");
        }
        // What:
        // `std::env::vars_os().collect()` starts the child environment from this test process's variables.
        // Why:
        // The child still needs `SystemRoot` and other system variables while its home and Windows folders are replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = new Map(Object.entries(process.env));
        // ```
        let mut environment: std::collections::BTreeMap<OsString, OsString> =
            env::vars_os().collect();
        // What:
        // `git_names` collects every inherited `GIT_` variable name before removing them.
        // Why:
        // A Git variable from the test's own checkout could redirect discovery into another repository.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gitNames = [...environment.keys()].filter((key) => key.startsWith('GIT_'));
        // ```
        let git_names: Vec<OsString> = environment
            .keys()
            .filter(|key| return key.to_string_lossy().starts_with("GIT_"))
            .cloned()
            .collect();
        // `for key in git_names` owns each copied name and removes that Git variable.
        for key in git_names {
            // `.remove(&key)` drops that inherited variable.
            environment.remove(&key);
        }
        // `for removed_variable in [...]` drops inherited XDG, session-bus and temporary variables.
        for removed_variable in [
            "DBUS_SESSION_BUS_ADDRESS",
            "XDG_RUNTIME_DIR",
            "XDG_CONFIG_HOME",
            "XDG_STATE_HOME",
            "XDG_DATA_HOME",
            "TEMP",
            "TMP",
        ] {
            // `.remove` drops that inherited variable when present.
            remove_environment_variable(&mut environment, removed_variable);
        }
        set_environment_variable(&mut environment, "HOME", home.clone().into_os_string());
        set_environment_variable(
            &mut environment,
            "USERPROFILE",
            home.clone().into_os_string(),
        );
        set_environment_variable(&mut environment, "TEMP", temp.clone().into_os_string());
        set_environment_variable(&mut environment, "TMP", temp.clone().into_os_string());
        set_environment_variable(
            &mut environment,
            "APPDATA",
            appdata.clone().into_os_string(),
        );
        set_environment_variable(
            &mut environment,
            "LOCALAPPDATA",
            local_appdata.clone().into_os_string(),
        );
        set_environment_variable(&mut environment, "GIT_CONFIG_NOSYSTEM", OsString::from("1"));
        set_environment_variable(
            &mut environment,
            "GIT_CEILING_DIRECTORIES",
            root.clone().into_os_string(),
        );
        set_environment_variable(&mut environment, "TERM", OsString::from("xterm-256color"));
        // What:
        // `old_path` is this test process's `PATH` or an empty value when it has none.
        // Why:
        // The fixture prepends its own `bin` folder while keeping `pwsh` and `git` reachable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const oldPath = process.env.PATH ?? '';
        // ```
        let old_path: OsString = environment_variable(&environment, "PATH")
            .cloned()
            .unwrap_or_default();
        // What:
        // `path_folders` starts with the fixture `bin` folder and then every inherited `PATH` folder.
        // Why:
        // The hook must find the fixture's copied `async-prompt` first, while `pwsh` and `git` stay usable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathFolders = [bin, ...oldPath.split(';')];
        // ```
        let mut path_folders: Vec<PathBuf> = vec![bin.clone()];
        path_folders.extend(env::split_paths(&old_path));
        // `env::join_paths(path_folders)` builds the platform-separated `PATH` text.
        let new_path: OsString = env::join_paths(path_folders).expect("join fixture PATH");
        set_environment_variable(&mut environment, "PATH", new_path);
        // Find the real `pwsh.exe` through the fixture's `PATH` before adding helper variables.
        let pwsh: PathBuf = find_pwsh_in_environment(&environment);
        // The helper markers default below the fixture root; tests may override the paths and value.
        set_environment_variable(&mut environment, SLOW_SWITCH_VARIABLE, OsString::from("1"));
        set_environment_variable(
            &mut environment,
            SLOW_STARTED_VARIABLE,
            root.join("result-started").into_os_string(),
        );
        set_environment_variable(
            &mut environment,
            SLOW_TRIGGER_VARIABLE,
            root.join("result-trigger").into_os_string(),
        );
        set_environment_variable(
            &mut environment,
            SLOW_VALUE_VARIABLE,
            OsString::from("RESULT-VALUE"),
        );
        set_environment_variable(
            &mut environment,
            SLOW_PIDS_VARIABLE,
            root.join("slow-pids").into_os_string(),
        );
        // What:
        // `real_binary` is the built `async-prompt` program path Cargo gives the test.
        // Why:
        // The fixture copies it into its own `bin` folder so the hook finds it on the fixture's `PATH`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const realBinary = process.env.CARGO_BIN_EXE_async_prompt!;
        // ```
        let real_binary: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_async-prompt"));
        // `fs::copy` copies the built program into the fixture's `bin` folder under its ordinary name.
        fs::copy(&real_binary, bin.join("async-prompt.exe"))
            .expect("copy async-prompt binary into fixture bin");
        // The hook text comes from the built program's own `init pwsh` output.
        let hook_output = Command::new(&real_binary)
            .args(["init", "pwsh"])
            .output()
            .expect("run async-prompt init pwsh");
        assert!(
            hook_output.status.success(),
            "async-prompt init pwsh failed: {}",
            String::from_utf8_lossy(&hook_output.stderr)
        );
        // `fs::write` places the printed hook in the fixture root.
        let hook_file: PathBuf = root.join("async-prompt-hook.ps1");
        fs::write(&hook_file, &hook_output.stdout).expect("write async-prompt hook");
        // PowerShell reads this profile from `USERPROFILE\Documents\PowerShell`.
        let profile_folder: PathBuf = home.join("Documents").join("PowerShell");
        fs::create_dir_all(&profile_folder).expect("make PowerShell profile folder");
        // `profile_file` is the Windows PowerShell profile path.
        let profile_file: PathBuf = profile_folder.join("Microsoft.PowerShell_profile.ps1");
        fs::write(
            &profile_file,
            format!(
                "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)\n$OutputEncoding = [System.Text.Encoding]::UTF8\n. {}\n",
                quote_pwsh_path(&hook_file)
            ),
        )
        .expect("write PowerShell profile sourcing the hook");
        return WindowsPwshScratch {
            root,
            home,
            temp,
            appdata,
            local_appdata,
            bin,
            work,
            environment,
            real_binary,
            pwsh,
        };
    }

    /// What:
    /// Borrows this fixture's root folder.
    /// Why:
    /// Tests place extra marker files beside the fixture folders.
    pub fn root(&self) -> &Path {
        return &self.root;
    }

    /// What:
    /// Borrows this fixture's working folder.
    /// Why:
    /// The shell starts here and the prompt shows its name.
    pub fn work(&self) -> &Path {
        return &self.work;
    }

    /// What:
    /// Gives the default result helper's started marker path.
    /// Why:
    /// A test waits for the slow segment to have started before triggering its result.
    pub fn result_started(&self) -> PathBuf {
        return self.root.join("result-started");
    }

    /// What:
    /// Gives the default result helper's trigger path.
    /// Why:
    /// A test creates this file to release the slow segment's result without a key press.
    pub fn result_trigger(&self) -> PathBuf {
        return self.root.join("result-trigger");
    }

    /// What:
    /// Gives the default stay-alive helper's process-number marker path.
    /// Why:
    /// A test reads one appended line per prompt's worker tree from this file.
    pub fn slow_pids(&self) -> PathBuf {
        return self.root.join("slow-pids");
    }

    /// What:
    /// Sets one variable in the fixture's environment map.
    /// Why:
    /// A test chooses the slow result text or points a helper at its own marker.
    pub fn set_variable(
        &mut self,
        name: &str,
        value: &str,
    ) {
        // `set_environment_variable` replaces any case-insensitive spelling of this name.
        set_environment_variable(&mut self.environment, name, OsString::from(value));
    }

    /// What:
    /// Writes a file below the fixture,
    /// making its parent folders first.
    /// Why:
    /// Tests place marker files and configuration at known paths.
    pub fn write_file(
        &self,
        path: &Path,
        content: &str,
    ) {
        // `if let Some(parent) = path.parent()` borrows the parent folder when one exists.
        if let Some(parent) = path.parent() {
            // `fs::create_dir_all(parent)` makes the parent and any missing ancestors.
            fs::create_dir_all(parent).expect("make fixture file parent folder");
        }
        // `fs::write` writes the borrowed text as the whole file.
        fs::write(path, content).expect("write fixture file");
    }

    /// What:
    /// Writes the fixture's `.jsonc` configuration under `%APPDATA%`.
    /// Why:
    /// On Windows the worker and render read configuration from `%APPDATA%\monochromatic-dev\async-prompt`.
    pub fn write_configuration(
        &self,
        content: &str,
    ) {
        // `self.appdata.join(...)` names the Windows configuration folder.
        let folder: PathBuf = self.appdata.join("monochromatic-dev").join("async-prompt");
        self.write_file(&folder.join("prompt.jsonc"), content);
    }

    /// What:
    /// Starts a real interactive `pwsh` on a fresh ConPTY in this fixture's working folder.
    /// Why:
    /// Only a real interactive PowerShell under its profile runs the hook's prompt and key handlers.
    pub fn start_shell(
        &self,
        columns: u16,
    ) -> ScreenSession {
        // What:
        // `native_pty_system().openpty(...)` creates a ConPTY with the requested size.
        // Why:
        // PowerShell's line editor needs a console, and the terminal width decides prompt layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pair = nativePtySystem().openpty({ rows: 24, cols: 120 });
        // ```
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: SCREEN_ROWS as u16,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("open pseudo console");
        // `CommandBuilder::new(&self.pwsh)` describes the PowerShell program to start.
        let mut command: CommandBuilder = CommandBuilder::new(&self.pwsh);
        // `.arg("-NoLogo")` starts PowerShell without its logo banner.
        command.arg("-NoLogo");
        // What:
        // `.env_clear()` drops inherited variables and the loop adds this fixture's environment.
        // Why:
        // The shell sees only the fixture's home, folders and `PATH`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = fixtureEnvironment;
        // ```
        command.env_clear();
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        // `.cwd(&self.work)` starts PowerShell in the fixture's working folder.
        command.cwd(&self.work);
        // What:
        // `pair.slave.spawn_command(command)` starts `pwsh` attached to the ConPTY.
        // Why:
        // The child then reads input and writes output through the pseudo-console pipes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = pair.slave.spawnCommand(commandBuilder);
        // ```
        let child = pair
            .slave
            .spawn_command(command)
            .expect("spawn PowerShell in pseudo console");
        // `pair.master.try_clone_reader()` gives the output reader; `take_writer()` gives the input writer.
        let mut reader = pair
            .master
            .try_clone_reader()
            .expect("clone pseudo console reader");
        let writer = pair
            .master
            .take_writer()
            .expect("take pseudo console writer");
        // Dropping the slave side leaves the master holding the pseudo console open.
        drop(pair.slave);
        // `(sender, receiver)` carries output chunks from the reader thread to the test thread.
        let (sender, receiver): (mpsc::Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
        // `thread::spawn(move || { ... })` reads every output chunk until the console closes.
        thread::spawn(move || {
            let mut buffer: [u8; 4096] = [0; 4096];
            loop {
                match reader.read(&mut buffer) {
                    // `Ok(0)` means the console closed its output.
                    Ok(0) => break,
                    // `Ok(count)` sends the newly read bytes to the test.
                    Ok(count) => {
                        if sender.send(buffer[..count].to_vec()).is_err() {
                            break;
                        }
                    }
                    // Any read error ends the reader thread.
                    Err(_) => break,
                }
            }
        });
        // What:
        // `writer` is shared between typed input and terminal query answers.
        // Why:
        // Both write to the same ConPTY input pipe from possibly different threads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sharedWriter = new SharedWriter(writer);
        // ```
        let shared_writer: Arc<Mutex<Option<Box<dyn Write + Send>>>> =
            Arc::new(Mutex::new(Some(writer)));
        // `Config::default()` makes the emulator settings; `TermSize` gives its exact dimensions.
        let config: Config = Config::default();
        let size: TermSize = TermSize::new(usize::from(columns), SCREEN_ROWS);
        // `AnsweringShellQueries` forwards terminal query replies through the shared writer.
        let listener: AnsweringShellQueries = AnsweringShellQueries {
            writer: Arc::clone(&shared_writer),
        };
        // `Term::new` builds the emulated terminal grid.
        let terminal: Term<AnsweringShellQueries> = Term::new(config, &size, listener);
        // `Processor::new()` builds the ANSI parser that feeds bytes into the terminal.
        let parser: Processor = Processor::new();
        return ScreenSession {
            child,
            _master: pair.master,
            writer: shared_writer,
            receiver,
            terminal,
            parser,
            columns: usize::from(columns),
            screen_lines: SCREEN_ROWS,
            collected: Vec::new(),
            waited: false,
        };
    }
}

impl Drop for WindowsPwshScratch {
    /// What:
    /// Removes the fixture folder and everything inside it when the test ends.
    /// Why:
    /// A failed assertion leaves no folders under the build directory.
    fn drop(&mut self) {
        // `let _ = ...` discards a cleanup failure so it cannot hide the test's own failure.
        let _removed: std::io::Result<()> = fs::remove_dir_all(&self.root);
    }
}

/// What:
/// Finds the real `pwsh.exe` through one environment's `PATH`.
/// Why:
/// The shell is started by absolute path and a missing PowerShell must fail every test clearly.
fn find_pwsh_in_environment(
    environment: &std::collections::BTreeMap<OsString, OsString>
) -> PathBuf {
    // `environment_variable(environment, "PATH")` borrows the search path text whatever its Windows spelling.
    let Some(path_value) = environment_variable(environment, "PATH") else {
        panic!("the fixture environment has no PATH to find pwsh.exe");
    };
    // `std::env::split_paths` walks each folder on the search path.
    for directory in env::split_paths(path_value) {
        // Try the ordinary Windows name first, then the bare name.
        for name in ["pwsh.exe", "pwsh"] {
            // `directory.join(name)` names the candidate program in this folder.
            let candidate: PathBuf = directory.join(name);
            // `candidate.is_file()` asks whether this candidate can be started.
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    panic!("pwsh.exe was not found on PATH");
}

/// What:
/// Removes every spelling of one environment variable name,
/// ignoring case on Windows.
/// Why:
/// Windows environments often spell `Path` with only its first letter capital,
/// and a second `PATH` key would be overwritten unpredictably when passed on.
fn remove_environment_variable(
    environment: &mut std::collections::BTreeMap<OsString, OsString>,
    name: &str,
) {
    // `matching_names` collects keys whose text equals `name` ignoring ASCII case.
    let matching_names: Vec<OsString> = environment
        .keys()
        .filter(|key| {
            return key.to_string_lossy().eq_ignore_ascii_case(name);
        })
        .cloned()
        .collect();
    // Remove each matched key after the borrow above has ended.
    for key in matching_names {
        let _removed: Option<OsString> = environment.remove(&key);
    }
}

/// What:
/// Stores one environment variable under its one spelling,
/// replacing any other casing.
/// Why:
/// The fixture environment is case-sensitive in Rust but Windows treats variable names case-insensitively.
fn set_environment_variable(
    environment: &mut std::collections::BTreeMap<OsString, OsString>,
    name: &str,
    value: OsString,
) {
    remove_environment_variable(environment, name);
    environment.insert(OsString::from(name), value);
}

/// What:
/// Reads one environment variable's value whatever case its key has.
/// Why:
/// A Windows environment commonly names the search path `Path` rather than `PATH`.
fn environment_variable<'a>(
    environment: &'a std::collections::BTreeMap<OsString, OsString>,
    name: &str,
) -> Option<&'a OsString> {
    // `environment.iter()` checks each key's text ignoring ASCII case.
    for (key, value) in environment {
        if key.to_string_lossy().eq_ignore_ascii_case(name) {
            return Some(value);
        }
    }
    return None;
}

/// What:
/// Finds the `async-prompt` program in this test's own copied fixture and reports it as a JSON run array.
/// Why:
/// Each slow segment's configuration names the test executable and one exact helper test.
pub fn helper_run_json(
    test_executable: &Path,
    helper_test_name: &str,
) -> String {
    // `words` is the command array: the test executable, the exact helper and no capture.
    let words: Vec<String> = vec![
        test_executable.display().to_string(),
        String::from("--exact"),
        String::from(helper_test_name),
        String::from("--nocapture"),
    ];
    // `serde_json::to_string` writes the words as one valid JSON array.
    return serde_json::to_string(&words).expect("serialize helper run array");
}

/// What:
/// The terminal listener that answers shell queries through the shared console writer.
/// Why:
/// `alacritty_terminal` reports terminal requests as `Event::PtyWrite`,
/// and a real terminal answers them.
struct AnsweringShellQueries {
    /// The shared pseudo-console writer.
    writer: Arc<Mutex<Option<Box<dyn Write + Send>>>>,
}

impl EventListener for AnsweringShellQueries {
    /// What:
    /// Writes one terminal query answer back to the console input.
    /// Why:
    /// Only `PtyWrite` asks the host to send bytes to the program;
    /// other events need no reply.
    fn send_event(
        &self,
        event: Event,
    ) {
        // `if let Event::PtyWrite(text) = event` takes the reply text from the one event kind to answer.
        if let Event::PtyWrite(text) = event {
            // `self.writer.lock()` borrows the shared writer for this one write.
            let Ok(mut guard) = self.writer.lock() else {
                return;
            };
            // `if let Some(writer) = guard.as_mut()` borrows the open writer while the session lives.
            if let Some(writer) = guard.as_mut() {
                let _ = writer.write_all(text.as_bytes());
                let _ = writer.flush();
            }
        }
    }
}

/// What:
/// One snapshot of the emulated screen:
/// every row's text and the cursor's row and column.
/// Why:
/// Tests assert what a person sees at one moment without keeping the live terminal borrowed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenSnapshot {
    /// The text of every screen row from top to bottom.
    pub rows: Vec<String>,
    /// The cursor's zero-based screen row.
    pub cursor_row: usize,
    /// The cursor's zero-based column.
    pub cursor_column: usize,
}

impl ScreenSnapshot {
    /// What:
    /// Joins every row's text with line feeds for whole-screen checks.
    /// Why:
    /// Tests check whether a result or typed text appears anywhere on the screen.
    pub fn text(&self) -> String {
        // `.join("\n")` makes one owned text with a line feed between rows.
        return self.rows.join("\n");
    }
}

/// What:
/// One running PowerShell whose pseudo-console bytes feed an emulated terminal screen.
/// Why:
/// Tests type keys,
/// read the screen a person would see,
/// and compare screens before and after a result.
pub struct ScreenSession {
    /// The running PowerShell process on the pseudo-console.
    child: Box<dyn PtyChild + Send + Sync>,
    /// The kept master side that holds the ConPTY open.
    _master: Box<dyn MasterPty + Send>,
    /// The shared console writer,
    /// or `None` after finishing.
    writer: Arc<Mutex<Option<Box<dyn Write + Send>>>>,
    /// The receiving end of the reader thread's output chunks.
    receiver: Receiver<Vec<u8>>,
    /// The emulated terminal holding the screen grid.
    terminal: Term<AnsweringShellQueries>,
    /// The parser feeding output bytes into the terminal.
    parser: Processor,
    /// The terminal width in columns.
    columns: usize,
    /// The terminal height in rows.
    screen_lines: usize,
    /// Every byte collected from the console,
    /// for failure messages.
    collected: Vec<u8>,
    /// Whether the shell was already waited for and cleaned up.
    waited: bool,
}

impl ScreenSession {
    /// What:
    /// Feeds one output chunk to the terminal parser and remembers its bytes.
    /// Why:
    /// Every byte the console prints must reach the terminal before its screen is read.
    fn feed(
        &mut self,
        chunk: Vec<u8>,
    ) {
        // `&chunk` lends the bytes to the parser while `&mut self.terminal` lends the terminal to fill.
        self.parser.advance(&mut self.terminal, &chunk);
        self.collected.extend_from_slice(&chunk);
    }

    /// What:
    /// Feeds every output chunk already waiting on the channel to the terminal.
    /// Why:
    /// Before each screen check,
    /// bytes already received must not wait.
    fn feed_pending(&mut self) {
        // `loop` drains chunks until `try_recv` reports the queue empty.
        loop {
            match self.receiver.try_recv() {
                Ok(chunk) => self.feed(chunk),
                Err(_) => break,
            }
        }
    }

    /// What:
    /// Reads every screen row's text from the emulated terminal.
    /// Why:
    /// Screen tests compare the rows a person sees.
    pub fn rows(&self) -> Vec<String> {
        // `Vec::new()` starts the owned list of row texts.
        let mut rows: Vec<String> = Vec::new();
        for row in 0..self.screen_lines {
            // `Point::new` names this row's first and last cells.
            let start: Point = Point::new(Line(row as i32), Column(0));
            let end: Point = Point::new(Line(row as i32), Column(self.columns - 1));
            // `bounds_to_string` returns the row text while skipping wide spacers and keeping combining marks.
            rows.push(self.terminal.bounds_to_string(start, end));
        }
        return rows;
    }

    /// What:
    /// Reads the cursor's zero-based screen row and column.
    /// Why:
    /// Tests check that a repaint leaves the cursor where typing left it.
    pub fn cursor(&self) -> (usize, usize) {
        // `renderable_content().cursor` shifts a cursor on a wide spacer onto the wide character.
        let point: Point = self.terminal.renderable_content().cursor.point;
        // `usize::try_from` turns the signed row into a screen row.
        let row: usize = usize::try_from(point.line.0).expect("cursor row is inside the screen");
        return (row, point.column.0);
    }

    /// What:
    /// Feeds waiting output,
    /// then takes one snapshot of every row and the cursor position.
    /// Why:
    /// Tests compare two moments of the screen without holding a borrow of the session.
    pub fn snapshot(&mut self) -> ScreenSnapshot {
        self.feed_pending();
        // `self.cursor()` reads the cursor row and column before building the record.
        let (cursor_row, cursor_column): (usize, usize) = self.cursor();
        return ScreenSnapshot {
            rows: self.rows(),
            cursor_row,
            cursor_column,
        };
    }

    /// What:
    /// Sends text exactly as given to the console input.
    /// Why:
    /// Typed text,
    /// empty Enters and control keys reach PowerShell as the test's bytes.
    pub fn send(
        &mut self,
        text: &str,
    ) {
        // `self.writer.lock()` borrows the shared writer for this one write.
        let mut guard = self.writer.lock().expect("lock console writer");
        // `let Some(writer) = guard.as_mut()` borrows the open writer or panics after finish.
        let Some(writer) = guard.as_mut() else {
            panic!("write to a finished shell session");
        };
        writer
            .write_all(text.as_bytes())
            .expect("write to pseudo console");
        writer.flush().expect("flush pseudo console input");
    }

    /// What:
    /// Sends one line followed by a carriage return,
    /// as Enter does.
    /// Why:
    /// PowerShell's line editor accepts a command or an empty line on carriage return.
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
    /// Why:
    /// Screen tests wait with a deadline for a prompt,
    /// result or output without guessing sleeps.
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
    /// Ends the shell session cleanly and returns every collected console byte.
    /// Why:
    /// Exiting PowerShell closes its pipe to the worker and leaves no shell after the test.
    pub fn finish(mut self) -> Vec<u8> {
        // Asking the shell to exit closes its handles, including the worker's standard-input pipe.
        self.send_line("exit");
        // `Instant::now() + A_HANG` bounds the wait for the shell's exit.
        let deadline: Instant = Instant::now() + A_HANG;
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
        // Closing the shared writer drops the test's copy of the console input pipe.
        {
            let mut guard = self.writer.lock().expect("lock console writer");
            let _closed: Option<Box<dyn Write + Send>> = guard.take();
        }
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

    /// What:
    /// Ends the shell process from outside without typing an exit line,
    /// collecting remaining bytes.
    /// Why:
    /// This checks the worker ends because the shell process exited and closed its ends of the pipes,
    /// not because the Enter handler ended it first.
    pub fn end_shell_process(mut self) -> Vec<u8> {
        // `self.child.kill()` terminates PowerShell from outside; the OS closes its handles.
        let _ = self.child.kill();
        // `self.child.wait()` reaps the ended shell.
        let _ = self.child.wait();
        // Close the shared writer so no test copy of the console input stays open.
        {
            let mut guard = self.writer.lock().expect("lock console writer");
            let _closed: Option<Box<dyn Write + Send>> = guard.take();
        }
        self.waited = true;
        return self.collected.clone();
    }
}

impl Drop for ScreenSession {
    /// What:
    /// Ends and reaps the shell when a test failed before it finished.
    /// Why:
    /// A failed assertion must not leave PowerShell and its worker running after the test.
    fn drop(&mut self) {
        if self.waited {
            return;
        }
        {
            let mut guard = self.writer.lock().expect("lock console writer during drop");
            let _closed: Option<Box<dyn Write + Send>> = guard.take();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// Checks whether a Windows process number still names a running process.
/// Why:
/// The tests check worker,
/// helper and grandchild processes are alive before an ending and gone after it.
pub fn process_is_alive(process_id: u32) -> bool {
    // What:
    // `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)` opens a query handle.
    // The `unsafe` block is required because the Win32 call takes and returns raw handles.
    // Why:
    // A process that ended cannot be opened or reports an exit code other than `STILL_ACTIVE`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, processId);
    // ```
    let opened = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) };
    // `match opened` takes the handle out or answers `false` when the process is gone.
    let process_handle = match opened {
        // `Ok(handle)` is the opened query handle.
        Ok(handle) => handle,
        // `Err(_)` means no process with that number can be opened.
        Err(_) => return false,
    };
    // `exit_code` is the storage `GetExitCodeProcess` fills with the process's status.
    let mut exit_code: u32 = 0;
    // `GetExitCodeProcess(process_handle, &mut exit_code)` reads the current exit code.
    let query = unsafe { GetExitCodeProcess(process_handle, &mut exit_code) };
    // `CloseHandle(process_handle)` releases the query handle.
    let _closed: windows::core::Result<()> = unsafe { CloseHandle(process_handle) };
    // `query.is_ok() && exit_code == STILL_ACTIVE_EXIT_CODE` answers whether it still runs.
    return query.is_ok() && exit_code == STILL_ACTIVE_EXIT_CODE;
}

/// What:
/// Finds this process's parent process number through a Windows process snapshot.
/// Why:
/// A slow segment helper's parent is the `async-prompt` worker,
/// so the test learns the worker's number.
fn parent_process_id() -> u32 {
    // `CreateToolhelp32Snapshot` opens a process snapshot handle for every running process.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
        .expect("create process snapshot");
    // `current_id` is this helper process's own number.
    let current_id: u32 = unsafe { GetCurrentProcessId() };
    // `entry` starts with the structure size `Process32FirstW` requires.
    let mut entry: PROCESSENTRY32W = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // `Process32FirstW` reads the first process entry and returns whether one exists.
    if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
        loop {
            if entry.th32ProcessID == current_id {
                // `parent` copies the parent number before the handle is closed.
                let parent: u32 = entry.th32ParentProcessID;
                let _closed: windows::core::Result<()> = unsafe { CloseHandle(snapshot) };
                return parent;
            }
            if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                break;
            }
        }
    }
    let _closed: windows::core::Result<()> = unsafe { CloseHandle(snapshot) };
    panic!("this process is absent from its own process snapshot");
}

/// What:
/// Waits until a condition is true or fails the test after the deadline.
/// Why:
/// Every marker,
/// screen and process wait has a bound so a fault fails with a clear message.
pub fn wait_until(
    description: &str,
    mut condition: impl FnMut() -> bool,
) {
    // `Instant::now() + WAIT_LIMIT` is the moment after which the wait fails.
    let deadline: Instant = Instant::now() + WAIT_LIMIT;
    loop {
        if condition() {
            return;
        }
        if Instant::now() >= deadline {
            panic!("timed out waiting for {description}");
        }
        thread::sleep(POLL_INTERVAL);
    }
}

/// What:
/// Waits until one file exists.
/// Why:
/// Tests wait for a slow segment's started marker before taking their next step.
pub fn wait_for_file(
    label: &str,
    path: &Path,
) {
    // `wait_until` repeats until the named file exists.
    wait_until(label, || {
        return path.exists();
    });
}

/// What:
/// Reads every complete process-number line from the stay-alive helper's marker.
/// Why:
/// A test compares two prompts' worker trees by the lines their helpers appended.
pub fn slow_processes(path: &Path) -> Vec<SlowProcesses> {
    // `fs::read_to_string` reads the marker or answers an error while it is absent.
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    // `Vec::new()` starts the list of parsed worker trees.
    let mut processes: Vec<SlowProcesses> = Vec::new();
    // `for line in text.lines()` reads each line the helpers appended.
    for line in text.lines() {
        // `split_whitespace` gives the three process numbers when the line is complete.
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() != 3 {
            continue;
        }
        // Parse all three numbers; a partly written line is skipped until its next read.
        let Ok(worker) = fields[0].parse::<u32>() else {
            continue;
        };
        let Ok(helper) = fields[1].parse::<u32>() else {
            continue;
        };
        let Ok(grandchild) = fields[2].parse::<u32>() else {
            continue;
        };
        processes.push(SlowProcesses {
            worker,
            helper,
            grandchild,
        });
    }
    return processes;
}

/// What:
/// Waits until the stay-alive helper has appended at least `count` worker-tree lines.
/// Why:
/// Each new prompt starts a new worker whose helper writes one line.
pub fn wait_for_slow_processes(
    path: &Path,
    count: usize,
) -> Vec<SlowProcesses> {
    // `wait_until` waits for at least the requested complete lines.
    wait_until("slow segment process marker lines", || {
        return slow_processes(path).len() >= count;
    });
    return slow_processes(path);
}

/// What:
/// Waits until every process of one recorded worker tree has ended.
/// Why:
/// The tests prove closing the shell's pipe or a new prompt leaves no worker,
/// helper or grandchild.
pub fn wait_for_processes_ended(
    label: &str,
    processes: SlowProcesses,
) {
    // `wait_until` waits until none of the three process numbers is alive.
    wait_until(label, || {
        return !process_is_alive(processes.worker)
            && !process_is_alive(processes.helper)
            && !process_is_alive(processes.grandchild);
    });
}

/// What:
/// Runs the result-producing slow helper when its marker variable is set.
/// Why:
/// The test spawns the same test binary as a configured slow segment that waits for a trigger and prints its value.
pub fn run_result_segment_if_asked() {
    // `env::var(SLOW_STARTED_VARIABLE)` tells whether this process is the configured result helper.
    let Ok(started_path) = env::var(SLOW_STARTED_VARIABLE) else {
        return;
    };
    // `env::var(SLOW_TRIGGER_VARIABLE)` names the file whose creation releases the result.
    let trigger_path: PathBuf =
        PathBuf::from(env::var(SLOW_TRIGGER_VARIABLE).expect("result helper has trigger variable"));
    // `value` is the exact text this helper prints as the segment's result.
    let value: String = env::var(SLOW_VALUE_VARIABLE).expect("result helper has value variable");
    // What:
    // The result helper only acts when its configuration switched it on.
    // Why:
    // The same helper test also runs during an ordinary test sweep and must do nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[SLOW_SWITCH_VARIABLE] !== '1') return;
    // ```
    let switched_on: bool =
        env::var(SLOW_SWITCH_VARIABLE).is_ok_and(|switch_value| return switch_value == "1");
    if !switched_on {
        return;
    }
    // Write the started marker so the test knows this helper runs.
    fs::write(&started_path, "started").expect("write result helper started marker");
    // Wait for the trigger file without a key press in the shell.
    while !trigger_path.exists() {
        thread::sleep(POLL_INTERVAL);
    }
    // What:
    // `stdout.write_all(marked.as_bytes())` prints the result marker and the configured result text.
    // Why:
    // The worker reads the helper's standard output, and the segment's output pattern keeps only the value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write(`${RESULT_MARKER}${value}\n`);
    // ```
    let marked: String = format!("{RESULT_MARKER}{value}\n");
    let mut stdout = std::io::stdout();
    stdout
        .write_all(marked.as_bytes())
        .expect("write result helper output");
    stdout.flush().expect("flush result helper output");
}

/// What:
/// Runs the stay-alive slow helper when its marker variable is set.
/// Why:
/// It records its worker,
/// itself and its grandchild,
/// then waits until the job object ends it.
pub fn run_stay_alive_segment_if_asked() {
    // `env::var(SLOW_PIDS_VARIABLE)` tells whether this process is the configured stay-alive helper.
    let Ok(pids_path_text) = env::var(SLOW_PIDS_VARIABLE) else {
        return;
    };
    // `env::var(GRANDCHILD_VARIABLE)` tells whether this process was spawned as the grandchild.
    let grandchild_role: bool =
        env::var(GRANDCHILD_VARIABLE).is_ok_and(|value| return value == "1");
    if grandchild_role {
        // The grandchild waits until the worker's job object ends it.
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    }
    // The helper only starts its tree when its configuration switched it on.
    let switched_on: bool = env::var(SLOW_SWITCH_VARIABLE).is_ok_and(|value| return value == "1");
    if !switched_on {
        return;
    }
    // `current_exe` is this test binary, which the grandchild role runs again.
    let test_executable: PathBuf = env::current_exe().expect("find this test binary");
    // What:
    // `Command::new(&test_executable)` starts the grandchild test binary,
    // `.args(["--exact", GRANDCHILD_HELPER_TEST_NAME, "--nocapture"])` runs only that helper,
    // `.env(GRANDCHILD_VARIABLE, "1")` gives it the grandchild role,
    // and `.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())` keeps it off the console.
    // Why:
    // The grandchild proves the worker's job object ends a process below the slow segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const grandchild = spawn(testExecutable, ['--exact', GRANDCHILD_HELPER_TEST_NAME, '--nocapture'], {
    //   env: { ...process.env, [GRANDCHILD_VARIABLE]: '1' },
    //   stdio: 'ignore',
    // });
    // ```
    let grandchild: Child = Command::new(&test_executable)
        .args(["--exact", GRANDCHILD_HELPER_TEST_NAME, "--nocapture"])
        .env(GRANDCHILD_VARIABLE, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the stay-alive helper's grandchild");
    // `grandchild_id` and `own_id` name the two processes below the worker.
    let grandchild_id: u32 = grandchild.id();
    let own_id: u32 = std::process::id();
    // `worker_id` is this helper's parent, the `async-prompt` worker process.
    let worker_id: u32 = parent_process_id();
    // `pids_path` is the marker file where the test reads all three process numbers.
    let pids_path: PathBuf = PathBuf::from(pids_path_text);
    // `line` holds one complete worker-tree line for this prompt.
    let line: String = format!("{worker_id} {own_id} {grandchild_id}\n");
    // What:
    // `OpenOptions::new().create(true).append(true).open(&pids_path)` opens the marker to append one line.
    // Why:
    // Several prompts' helpers write into the same marker during one test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fd = openSync(pidsPath, 'a');
    // writeFileSync(fd, line);
    // ```
    let mut marker = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&pids_path)
        .expect("open slow process marker for appending");
    marker
        .write_all(line.as_bytes())
        .expect("append slow process marker line");
    marker.flush().expect("flush slow process marker line");
    // `_grandchild` keeps the child handle while this helper waits.
    let _grandchild: Child = grandchild;
    // `loop { thread::sleep(...) }` keeps the helper alive until the job object ends it.
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

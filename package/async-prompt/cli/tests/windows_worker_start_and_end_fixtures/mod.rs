#![allow(dead_code)]
//! What:
//! Shared fixtures for the Windows worker tests:
//! a disposable scratch folder with Windows configuration and temporary folders,
//! a throwaway Git repository,
//! a helper that holds the worker's standard-input pipe,
//! a slow segment helper and its grandchild,
//! and bounded process-liveness checks.
//! Why:
//! These tests must show the Windows worker's results on standard output,
//! `render` reading the stored result,
//! and every process of the worker ending after its standard input closes or its pipe holder is killed,
//! without touching a real home,
//! temporary folder or session bus.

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
/// `std::env` reads this test process's own path and the variables the helper roles read.
/// Why:
/// The helper roles learn which process to be and which marker files to write through variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env holds the role and marker paths.
/// ```
use std::env;

/// Import the owned environment text types.
/// What:
/// `OsString` owns text whose bytes the operating system allows;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// The fixture builds a complete environment map with Windows paths and passes it to child processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` creates the scratch folders and writes and reads fixture files and marker files.
/// Why:
/// Every test writes its configuration,
/// repository files and helper markers under its own scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createDirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the read and buffered-read traits.
/// What:
/// `BufRead` gives `read_line` and `lines` on a buffered reader,
/// and `Read` gives `read_to_string` on standard output pipes.
/// Why:
/// The fixture reads the results-folder line the worker prints and drains its later result lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::io::{
    BufRead,
    BufReader,
};

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers borrow fixture folders and return owned paths for files,
/// folders and process markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process and stream types.
/// What:
/// `Child` is a started process handle;
/// `Command` describes a program and its arguments;
/// `Output` holds a finished command's status and streams;
/// `Stdio` selects where a child's streams connect.
/// Why:
/// Tests start the real `async-prompt` binary,
/// throwaway plain `git` and helper processes as children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// Import the thread starter and sleep function.
/// What:
/// `thread::spawn` starts the pipe-holder's output-draining thread beside it,
/// and `thread::sleep` pauses helper loops and bounded polls.
/// Why:
/// The holder must drain the worker's output while keeping its input pipe open,
/// and every wait must return promptly without spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout and worker_threads serve these roles in TS.
/// ```
use std::thread;

/// Import the clock types.
/// What:
/// `Duration` is a span of time and `Instant` is a moment on the monotonic clock.
/// Why:
/// Every wait in these tests has a deadline so a fault fails instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() gives milliseconds in TS.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the Win32 handle closing call.
/// What:
/// `CloseHandle` releases the process handle opened for a liveness check.
/// Why:
/// Each liveness check must close the handle it opened so no kernel handle leaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native handle is closed after the check.
/// ```
use windows::Win32::Foundation::CloseHandle;

/// Import the Windows process liveness calls and access right.
/// What:
/// `OpenProcess` opens a handle to a process number,
/// `GetExitCodeProcess` reads whether that process still runs,
/// and `PROCESS_QUERY_LIMITED_INFORMATION` requests only the right to query it.
/// Why:
/// The tests check helper descendants are alive before the worker ends and gone after it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon would call OpenProcess and GetExitCodeProcess.
/// ```
use windows::Win32::System::Threading::{
    GetExitCodeProcess,
    OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

/// What:
/// The helper test name the parent spawns for the process that holds the worker's pipe.
/// Why:
/// The spawned binary runs only this helper test,
/// which dispatches on its role variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_HOLDER_HELPER_TEST_NAME = 'windows_worker_helper_pipe_holder';
/// ```
pub const PIPE_HOLDER_HELPER_TEST_NAME: &str = "windows_worker_helper_pipe_holder";

/// What:
/// The helper test name the parent configures as its slow segment.
/// Why:
/// The spawned binary runs only this helper test,
/// which dispatches on its slow-role variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_SEGMENT_HELPER_TEST_NAME = 'windows_worker_helper_slow_segment';
/// ```
pub const SLOW_SEGMENT_HELPER_TEST_NAME: &str = "windows_worker_helper_slow_segment";

/// What:
/// The variable that tells the spawned helper test to act as the pipe holder.
/// Why:
/// The helper test does nothing during an ordinary test run when this variable is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_HOLDER_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_PIPE_HOLDER';
/// ```
pub const PIPE_HOLDER_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_PIPE_HOLDER";

/// What:
/// The value that turns the pipe-holder role on.
/// Why:
/// The parent names the role by one fixed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_HOLDER_ON = '1';
/// ```
const PIPE_HOLDER_ON: &str = "1";

/// What:
/// The variable that tells the slow-segment helper whether it is the parent or the grandchild.
/// Why:
/// One helper test plays both processes of the slow segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_ROLE_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_SLOW_ROLE';
/// ```
pub const SLOW_ROLE_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_SLOW_ROLE";

/// What:
/// The slow role value for the segment process that starts its own child.
/// Why:
/// The parent worker starts this process through the configured slow segment command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_ROLE_PARENT = 'slow-parent';
/// ```
pub const SLOW_ROLE_PARENT: &str = "slow-parent";

/// What:
/// The slow role value for the grandchild that waits until the job ends it.
/// Why:
/// The test checks the worker's job object ends both the slow process and its child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_ROLE_CHILD = 'slow-child';
/// ```
const SLOW_ROLE_CHILD: &str = "slow-child";

/// What:
/// The variable that switches the configured slow segment on in the worker.
/// Why:
/// The configuration names it in `when-env` so the slow tool command starts only in these tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_SWITCH_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_SLOW';
/// ```
pub const SLOW_SWITCH_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_SLOW";

/// What:
/// The variable naming the file where the slow helper writes its own and its child's process numbers.
/// Why:
/// The test waits for that marker before ending the worker and checks both processes afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_MARKER_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_SLOW_MARKER';
/// ```
pub const SLOW_MARKER_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_SLOW_MARKER";

/// What:
/// The variable naming the file where the pipe holder writes the worker's process number and results folder.
/// Why:
/// The parent test learns what the holder started from that marker before killing the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLDER_READY_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_HOLDER_READY';
/// ```
pub const HOLDER_READY_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_HOLDER_READY";

/// What:
/// The variable naming the working folder the pipe holder starts the worker in.
/// Why:
/// The worker must show the throwaway repository the parent prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLDER_FOLDER_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_HOLDER_FOLDER';
/// ```
pub const HOLDER_FOLDER_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_HOLDER_FOLDER";

/// What:
/// The variable naming the `async-prompt` binary the pipe holder starts.
/// Why:
/// The holder runs the built test binary path the parent got from Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLDER_BINARY_VARIABLE = 'ASYNC_PROMPT_WINDOWS_WORKER_TEST_HOLDER_BINARY';
/// ```
pub const HOLDER_BINARY_VARIABLE: &str = "ASYNC_PROMPT_WINDOWS_WORKER_TEST_HOLDER_BINARY";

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
/// The longest a test waits for a marker,
/// exit or process ending.
/// Why:
/// A bug must fail within a bounded time rather than hang the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_DEADLINE_MS = 10_000;
/// ```
const WAIT_DEADLINE: Duration = A_HANG;

/// What:
/// The pause between two polls in a bounded wait.
/// Why:
/// The pause lets a fast process exit be noticed without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 10;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
/// The folder under the package's build output holding these tests' scratch folders.
/// Why:
/// Rule `ATH` forbids scratch under the system temporary folder,
/// so fixtures live under the package's target folder and are removed when they drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SCRATCH_FOLDER = 'windows-worker-start-and-end-test-scratch';
/// ```
const TEST_SCRATCH_FOLDER: &str = "windows-worker-start-and-end-test-scratch";

/// What:
/// The initial file name every fixture repository commits.
/// Why:
/// A commit gives the throwaway repository a branch and a clean baseline for `git status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_FILE_NAME = 'file.txt';
/// ```
const INITIAL_FILE_NAME: &str = "file.txt";

/// What:
/// The initial file text committed in every fixture repository.
/// Why:
/// One line gives the repository one tracked file before the test adds an untracked one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_FILE_CONTENT = 'initial\n';
/// ```
const INITIAL_FILE_CONTENT: &str = "initial\n";

/// What:
/// The author email every fixture repository uses.
/// Why:
/// A throwaway commit needs an identity;
/// this address is made up for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_AUTHOR_EMAIL = 'windows-worker-test@example.com';
/// ```
const TEST_AUTHOR_EMAIL: &str = "windows-worker-test@example.com";

/// What:
/// The author name every fixture repository uses.
/// Why:
/// A throwaway commit needs a name;
/// this one is made up for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_AUTHOR_NAME = 'Windows Worker Test';
/// ```
const TEST_AUTHOR_NAME: &str = "Windows Worker Test";

/// What:
/// One disposable fixture folder with its own home,
/// temporary,
/// configuration and state folders.
/// Why:
/// No test touches a real account's folders,
/// and every child gets one complete environment map with no session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WindowsWorkerScratch {
///   readonly path: string;
///   environment: Map<string, string>;
/// }
/// ```
pub struct WindowsWorkerScratch {
    /// What:
    /// The root folder of all this fixture's files.
    /// `PathBuf` owns the path;
    /// `&Path` could not be stored in the struct.
    /// Why:
    /// Every fixture folder and file is built under this root.
    path: PathBuf,
    /// What:
    /// The disposable `HOME` and `USERPROFILE` every child sees.
    /// Why:
    /// Git and the prompt directories need a home that is not the real one.
    home: PathBuf,
    /// What:
    /// The disposable per-user temporary folder every child sees as `TEMP` and `TMP`.
    /// Why:
    /// On Windows the worker makes its results folder under the per-user temporary folder.
    temp: PathBuf,
    /// What:
    /// The disposable `APPDATA` every child sees.
    /// Why:
    /// On Windows configuration lives under `APPDATA`.
    appdata: PathBuf,
    /// What:
    /// The disposable `LOCALAPPDATA` every child sees.
    /// Why:
    /// On Windows kept state lives under `LOCALAPPDATA`.
    local_appdata: PathBuf,
    /// What:
    /// The complete environment handed to the worker binary and fixture Git runs.
    /// Why:
    /// Every child gets its own home,
    /// temporary,
    /// configuration and state folders and no session bus.
    environment: std::collections::BTreeMap<OsString, OsString>,
}

impl WindowsWorkerScratch {
    /// What:
    /// Makes a fresh disposable fixture folder for one named test.
    /// `WindowsWorkerScratch` owns the folder and removes it when dropped.
    /// Why:
    /// Every test gets its own folder and leaves nothing under the build directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): WindowsWorkerScratch
    /// ```
    pub fn new(name: &str) -> WindowsWorkerScratch {
        // `env!("CARGO_MANIFEST_DIR")` is this package's folder known at compile time.
        let manifest_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        // What:
        // `manifest_folder.join("target").join(TEST_SCRATCH_FOLDER)` names the scratch root.
        // Why:
        // Rule `ATH` keeps scratch under the build directory, never the system temporary folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scratchRoot = join(packageFolder, 'target', 'windows-worker-start-and-end-test-scratch');
        // ```
        let scratch_root: PathBuf = manifest_folder.join("target").join(TEST_SCRATCH_FOLDER);
        // `fs::create_dir_all(&scratch_root)` makes the scratch root and any missing parents.
        fs::create_dir_all(&scratch_root).expect("make Windows worker test scratch root");
        // What:
        // `SystemTime::now` plus the process number makes a unique fixture folder name.
        // Why:
        // Two tests or two runs must never share marker files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unique = Date.now();
        // const folderName = `${name}-${process.pid}-${unique}`;
        // ```
        let unique: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        // `format!` joins the test name, process number and clock into one folder name.
        let folder_name: String = format!("{name}-{}-{unique}", std::process::id());
        // `scratch_root.join(&folder_name)` names this test's own folder.
        let path: PathBuf = scratch_root.join(folder_name);
        // What:
        // `path.join(...)` builds the home, temporary, configuration and state folders.
        // Why:
        // Each Windows variable points at one disposable folder inside this test's root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = join(path, 'home');
        // ```
        let home: PathBuf = path.join("home");
        let temp: PathBuf = path.join("temp");
        let appdata: PathBuf = path.join("appdata");
        let local_appdata: PathBuf = path.join("local-appdata");
        // `for folder in [&home, &temp, &appdata, &local_appdata]` creates each fixture folder.
        for folder in [&home, &temp, &appdata, &local_appdata] {
            // `fs::create_dir_all(folder)` makes the folder and any missing parents.
            fs::create_dir_all(folder).expect("make Windows worker fixture folder");
        }
        // What:
        // `env::vars_os().collect()` starts the child environment from this test process's variables.
        // Why:
        // The child still needs `PATH`, `SystemRoot` and locale while its home and Windows folders are replaced.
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
        // `for removed_variable in [...]` removes the XDG and session-bus variables so the fixture's Windows folders decide.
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
            environment.remove(&OsString::from(removed_variable));
        }
        // What:
        // `.insert(OsString::from(...), path.into_os_string())` stores each fixture folder variable.
        // Why:
        // Configuration, state, results and Git all use this test's disposable folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set('HOME', home);
        // ```
        environment.insert(OsString::from("HOME"), home.clone().into_os_string());
        environment.insert(OsString::from("USERPROFILE"), home.clone().into_os_string());
        environment.insert(OsString::from("TEMP"), temp.clone().into_os_string());
        environment.insert(OsString::from("TMP"), temp.clone().into_os_string());
        environment.insert(OsString::from("APPDATA"), appdata.clone().into_os_string());
        environment.insert(
            OsString::from("LOCALAPPDATA"),
            local_appdata.clone().into_os_string(),
        );
        // `GIT_CONFIG_NOSYSTEM=1` keeps the machine's system Git configuration out of fixture repositories.
        environment.insert(OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1"));
        // What:
        // `GIT_CEILING_DIRECTORIES` stops Git discovery at this fixture folder.
        // Why:
        // A plain folder under the fixture is then not seen as inside the package's own repository.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set('GIT_CEILING_DIRECTORIES', path);
        // ```
        environment.insert(
            OsString::from("GIT_CEILING_DIRECTORIES"),
            path.clone().into_os_string(),
        );
        // What:
        // The struct literal stores the paths and environment together.
        // Why:
        // Every helper reads the same disposable folders and environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path, home, temp, appdata, localAppdata: local_appdata, environment };
        // ```
        return WindowsWorkerScratch {
            path,
            home,
            temp,
            appdata,
            local_appdata,
            environment,
        };
    }

    /// What:
    /// Borrows the fixture root folder.
    /// Why:
    /// Tests join names onto it for repositories and marker files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.path; }
    /// ```
    pub fn path(&self) -> &Path {
        return &self.path;
    }

    /// What:
    /// Borrows the disposable temporary folder used as `TEMP` and `TMP`.
    /// Why:
    /// Tests check the worker's results folder is made directly inside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get temp(): string { return this.temp; }
    /// ```
    pub fn temp(&self) -> &Path {
        return &self.temp;
    }

    /// What:
    /// Gives the folder under `LOCALAPPDATA` where Windows keeps the worker's state files.
    /// `PathBuf` owns the joined path;
    /// its sibling `&Path` would borrow from this fixture.
    /// Why:
    /// Tests check the stored last value after the worker ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get stateDirectory(): string { return join(this.localAppdata, 'monochromatic-dev', 'async-prompt'); }
    /// ```
    pub fn state_directory(&self) -> PathBuf {
        return self
            .local_appdata
            .join("monochromatic-dev")
            .join("async-prompt");
    }

    /// What:
    /// Gives the environment map handed to every fixture child.
    /// Why:
    /// The worker and `render` run with exactly these variables,
    /// with fixture folders and no session bus.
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
    /// A test points a helper marker or role variable at its disposable path.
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
        // `.insert(OsString::from(name), OsString::from(value))` stores the copied name and value.
        self.environment
            .insert(OsString::from(name), OsString::from(value));
    }

    /// What:
    /// Writes a file below the fixture,
    /// making its parent folders first.
    /// Why:
    /// Tests place marker files,
    /// configuration files and repository files at known paths.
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
        // What:
        // `if let Some(parent) = path.parent()` borrows the parent folder when the path has one.
        // Why:
        // Writing a file needs its parent folder to exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(dirname(path), { recursive: true });
        // ```
        if let Some(parent) = path.parent() {
            // `fs::create_dir_all(parent)` makes the parent and any missing ancestors.
            fs::create_dir_all(parent).expect("make Windows worker fixture file parent");
        }
        // `fs::write(path, content)` writes the borrowed text as the whole file.
        fs::write(path, content).expect("write Windows worker fixture file");
    }

    /// What:
    /// Writes the fixture's `.jsonc` configuration under `%APPDATA%`.
    /// Why:
    /// On Windows the worker reads configuration from `%APPDATA%\monochromatic-dev\async-prompt`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeConfiguration(content: string): void
    /// ```
    pub fn write_configuration(
        &self,
        content: &str,
    ) {
        // `self.appdata.join("monochromatic-dev").join("async-prompt")` names the Windows configuration folder.
        let folder: PathBuf = self.appdata.join("monochromatic-dev").join("async-prompt");
        // `self.write_file(...)` makes the folder and writes `prompt.jsonc`.
        self.write_file(&folder.join("prompt.jsonc"), content);
    }

    /// What:
    /// Runs plain `git` in one folder with this fixture's environment and returns its output.
    /// Why:
    /// Throwaway repositories are made with plain `git` under the fixture's own home and runtime folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function gitRaw(folder: string, args: string[]): SpawnSyncReturns
    /// ```
    pub fn git_raw(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) -> Output {
        // What:
        // `Command::new("git")` names plain `git` on the inherited `PATH`.
        // Why:
        // The brief requires plain `git`, and the guest supplies Git for Windows on `PATH`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = spawnCommand('git');
        // ```
        let mut command: Command = Command::new("git");
        // What:
        // `.args(arguments).current_dir(working_folder)` gives Git its words and folder,
        // and `.stdin(Stdio::null()).env_clear().envs(&self.environment)` gives it only the fixture environment.
        // Why:
        // The repository commands run in the throwaway repository and never read the console.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.args(args); command.cwd(folder); command.stdioInput('ignore'); command.env = environment;
        // ```
        command
            .args(arguments)
            .current_dir(working_folder)
            .stdin(Stdio::null())
            .env_clear()
            .envs(&self.environment);
        // `.output()` waits for Git and collects its status and streams.
        return command.output().expect("run plain git on Windows");
    }

    /// What:
    /// Runs plain `git` and fails the test with Git's words when it exits nonzero.
    /// Why:
    /// Every fixture repository command must succeed before the test arranges its repository.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function git(folder: string, args: string[]): void
    /// ```
    pub fn git(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) {
        // `output` holds Git's finished status and streams.
        let output: Output = self.git_raw(working_folder, arguments);
        // `assert!` fails with Git's stderr when the command failed.
        assert!(
            output.status.success(),
            "git {arguments:?} failed in {}: {}",
            working_folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// What:
    /// Makes a throwaway repository with one commit and returns its path.
    /// Why:
    /// The `git-status` slow segment needs a real repository to run against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function repository(relative: string): string
    /// ```
    pub fn repository(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `self.path.join(relative)` names the repository folder inside the fixture.
        let repository: PathBuf = self.path.join(relative);
        // `fs::create_dir_all(&repository)` makes the repository folder.
        fs::create_dir_all(&repository).expect("make Windows fixture repository folder");
        // `git init --initial-branch=main .` makes the repository.
        self.git(&repository, &["init", "--initial-branch=main", "."]);
        // Identity settings are needed by the first fixture commit.
        self.git(&repository, &["config", "user.email", TEST_AUTHOR_EMAIL]);
        self.git(&repository, &["config", "user.name", TEST_AUTHOR_NAME]);
        // `self.write_file` writes the one committed file.
        self.write_file(&repository.join(INITIAL_FILE_NAME), INITIAL_FILE_CONTENT);
        // `git add` stages that file explicitly.
        self.git(&repository, &["add", INITIAL_FILE_NAME]);
        // `git commit --quiet --message initial -- <file>` writes one commit with an explicit path.
        self.git(
            &repository,
            &[
                "commit",
                "--quiet",
                "--message",
                "initial",
                "--",
                INITIAL_FILE_NAME,
            ],
        );
        return repository;
    }
}

impl Drop for WindowsWorkerScratch {
    /// What:
    /// Removes the fixture folder and everything inside it when the test ends.
    /// Why:
    /// A failed assertion still drops the fixture,
    /// leaving nothing under the build directory.
    fn drop(&mut self) {
        // `let _ = ...` discards a cleanup failure so it cannot hide the test's own failure.
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// What:
/// Escapes one path as a JSON string body for the configuration file.
/// `String` owns the escaped text;
/// its sibling `&str` could not hold the backslashes added by escaping.
/// Why:
/// Windows paths hold backslashes and possibly quotes,
/// and the configuration is JSONC text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonEscape(text: string): string {
///   return text.replaceAll('\\', '\\\\').replaceAll('"', '\\"');
/// }
/// ```
pub fn json_escape(text: &str) -> String {
    // `.replace('\\', "\\\\")` doubles every backslash.
    let doubled_backslashes: String = text.replace('\\', "\\\\");
    // `.replace('"', "\\\"")` escapes every quote and hands the result back.
    return doubled_backslashes.replace('"', "\\\"");
}

/// What:
/// Checks whether a Windows process number still names a running process.
/// `true` means the process has not ended;
/// a missing process answers `false`.
/// Why:
/// The tests check the worker and its slow descendants are alive before ending and gone afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIsAlive(processId: number): boolean {
///   try {
///     const handle = openProcess(QUERY_LIMITED_INFORMATION, processId);
///     const code = exitCodeOf(handle);
///     closeHandle(handle);
///     return code === STILL_ACTIVE;
///   } catch { return false; }
/// }
/// ```
pub fn process_is_alive(process_id: u32) -> bool {
    // What:
    // `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)` opens a query handle.
    // The `unsafe` is required because the Win32 call takes and returns raw handles.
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
/// Waits until a condition holds or fails the test after the deadline.
/// `condition` is a closure re-evaluated between short sleeps.
/// Why:
/// Every marker and process wait needs a deadline so a fault fails instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntil(description: string, condition: () => boolean): void
/// ```
pub fn wait_until(
    description: &str,
    mut condition: impl FnMut() -> bool,
) {
    // `Instant::now() + WAIT_DEADLINE` is the moment after which the wait fails.
    let deadline: Instant = Instant::now() + WAIT_DEADLINE;
    // `loop` checks the condition, then sleeps until the next poll or panics at the deadline.
    loop {
        // `condition()` runs the current check.
        if condition() {
            return;
        }
        // `if Instant::now() >= deadline` tests whether the wait has run out.
        if Instant::now() >= deadline {
            // `panic!` fails the test with what never happened.
            panic!("timed out waiting for {description}");
        }
        // `thread::sleep(POLL_INTERVAL)` pauses before the next check.
        thread::sleep(POLL_INTERVAL);
    }
}

/// What:
/// Reads a marker file's text,
/// waiting until it has the expected number of lines.
/// `usize` is the expected line count (siblings:
/// `u32`,
/// `usize` aliases);
/// `String` owns the returned text.
/// Why:
/// The helper processes write their process numbers after starting their children,
/// and the test must not read a half-written file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForMarkerLines(path: string, lineCount: number): string
/// ```
pub fn wait_for_marker_lines(
    path: &Path,
    line_count: usize,
) -> String {
    // `label` names the file in a timeout message.
    let label: String = format!("marker with {line_count} lines at {}", path.display());
    // `wait_until` waits until the file exists with exactly the expected non-empty lines.
    wait_until(&label, || {
        // `fs::read_to_string(path)` gives the current text or an error while absent.
        let Ok(text) = fs::read_to_string(path) else {
            return false;
        };
        // `text.lines().filter(...)` counts non-empty lines.
        return text
            .lines()
            .filter(|line| return !line.trim().is_empty())
            .count()
            >= line_count;
    });
    // `fs::read_to_string(path)` returns the finished marker text.
    return fs::read_to_string(path).expect("read Windows worker marker file");
}

/// What:
/// Runs the pipe-holder helper role when its variable asks for it.
/// Why:
/// The parent test spawns this same test binary as the process that holds the worker's standard-input pipe,
/// so killing that process closes the pipe the way a killed shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPipeHolderIfAsked(): void {
///   if (process.env[PIPE_HOLDER_VARIABLE] !== PIPE_HOLDER_ON) return;
///   // spawn worker with piped stdin/stdout, write ready marker, sleep
/// }
/// ```
pub fn run_pipe_holder_if_asked() {
    // What:
    // `env::var(PIPE_HOLDER_VARIABLE)` reads the role flag or a missing-variable error.
    // `let Ok(flag) = ... else { return; }` returns quietly during an ordinary test run.
    // Why:
    // This helper test is part of the ordinary suite too and must do nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[PIPE_HOLDER_VARIABLE] !== PIPE_HOLDER_ON) return;
    // ```
    let Ok(flag) = env::var(PIPE_HOLDER_VARIABLE) else {
        return;
    };
    // `if flag != PIPE_HOLDER_ON` ignores any value that does not turn the role on.
    if flag != PIPE_HOLDER_ON {
        return;
    }
    // `binary` is the `async-prompt` executable the parent test names.
    let binary: PathBuf = PathBuf::from(
        env::var(HOLDER_BINARY_VARIABLE).expect("pipe holder has the worker binary variable"),
    );
    // `folder` is the throwaway repository where the worker runs.
    let folder: PathBuf = PathBuf::from(
        env::var(HOLDER_FOLDER_VARIABLE).expect("pipe holder has the working folder variable"),
    );
    // `ready_file` is where the holder writes the worker's process number and results folder.
    let ready_file: PathBuf = PathBuf::from(
        env::var(HOLDER_READY_VARIABLE).expect("pipe holder has the ready marker variable"),
    );
    // `slow_marker_text` is the marker path the worker's slow helper writes its process numbers into.
    let slow_marker_text: String =
        env::var(SLOW_MARKER_VARIABLE).expect("pipe holder has the slow marker variable");
    // What:
    // `Command::new(&binary)` names the `async-prompt` program to start,
    // `.args([...])` gives `start` the PowerShell prompt arguments,
    // `.current_dir(&folder)` runs it in the throwaway repository,
    // `.stdin(Stdio::piped())` and `.stdout(Stdio::piped())` make the holder own both pipes,
    // and `.stderr(Stdio::null())` keeps errors off the screen.
    // Why:
    // The shell in the design is a parent process holding the worker's standard-input pipe,
    // and killing this holder must close that pipe and leave no worker process behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worker = spawn(binary, ['start', '--shell', 'powershell', ...], {
    //   cwd: folder,
    //   stdio: ['pipe', 'pipe', 'ignore'],
    // });
    // ```
    let mut worker: Child = Command::new(&binary)
        .args([
            "start",
            "--shell",
            "powershell",
            "--window-width",
            "80",
            "--reserved-rows",
            "2",
            "--exit-status",
            "0",
            "--background-jobs",
            "0",
        ])
        .current_dir(&folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env(SLOW_ROLE_VARIABLE, SLOW_ROLE_PARENT)
        .env(SLOW_MARKER_VARIABLE, slow_marker_text)
        .spawn()
        .expect("start worker from the pipe holder");
    // `worker_id` is the worker's Windows process number for the parent test to watch.
    let worker_id: u32 = worker.id();
    // What:
    // `stdout` takes the worker's standard-output pipe so the holder can read its first line.
    // Why:
    // The first line names the prompt's results folder, which the test checks is removed after the ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = worker.stdout;
    // ```
    let stdout = worker
        .stdout
        .take()
        .expect("pipe holder takes the worker's standard output");
    // `reader` buffers that pipe so `read_line` reads the path line.
    let mut reader: BufReader<std::process::ChildStdout> = BufReader::new(stdout);
    // `folder_line` stores the first line the worker prints.
    let mut folder_line: String = String::new();
    // `read_line(&mut folder_line)` waits for the results folder path line.
    reader
        .read_line(&mut folder_line)
        .expect("pipe holder reads the worker's results folder line");
    // `results_folder_text` holds that path without its line ending.
    let results_folder_text: String = folder_line.trim().to_string();
    // What:
    // `thread::spawn(move || { ... })` drains the remaining stdout lines in a thread.
    // Why:
    // A pipe nobody reads could fill and block the worker before the test ends it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drain = spawnThread(() => { for (const line of reader) {} });
    // ```
    thread::spawn(move || {
        // `for line in reader.lines()` reads until the worker closes its standard output.
        for line in reader.lines() {
            // A read error ends the drain quietly when the worker is gone.
            if line.is_err() {
                break;
            }
        }
    });
    // What:
    // `ready_text` holds the worker's process number and results folder on separate lines.
    // Why:
    // The parent test parses both to check the ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readyText = `${worker.id()}\n${resultsFolder}\n`;
    // ```
    let ready_text: String = format!("{worker_id}\n{results_folder_text}\n");
    // `write_file` writes the ready marker for the parent test.
    if let Some(parent) = ready_file.parent() {
        fs::create_dir_all(parent).expect("make pipe holder ready marker parent");
    }
    // `fs::write(&ready_file, ready_text)` publishes the worker number and folder.
    fs::write(&ready_file, ready_text).expect("write pipe holder ready marker");
    // `_worker` holds the worker handle and its standard-input pipe open for the holder's whole life.
    let _worker: Child = worker;
    // What:
    // `loop { thread::sleep(...); }` keeps this holder alive until the parent kills it.
    // Why:
    // Killing the holder closes the standard-input pipe and shows the worker ends after its pipe holder dies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) await sleep(60_000);
    // ```
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

/// What:
/// Runs the slow-segment helper role when its variable asks for it.
/// Why:
/// The worker starts this test binary as a configured slow segment;
/// the parent role starts a grandchild and both stay alive until the worker's job ends them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSlowSegmentIfAsked(): void {
///   const role = process.env[SLOW_ROLE_VARIABLE];
///   if (role === SLOW_ROLE_PARENT) { spawn child; write marker; sleep; }
///   else if (role === SLOW_ROLE_CHILD) { sleep; }
/// }
/// ```
pub fn run_slow_segment_if_asked() {
    // What:
    // `env::var(SLOW_ROLE_VARIABLE)` reads the slow role or a missing-variable error.
    // `let Ok(role) = ... else { return; }` returns quietly during an ordinary test run.
    // Why:
    // This helper test is part of the ordinary suite too and must do nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const role = process.env[SLOW_ROLE_VARIABLE];
    // if (role === undefined) return;
    // ```
    let Ok(role) = env::var(SLOW_ROLE_VARIABLE) else {
        return;
    };
    // What:
    // `match role.as_str()` dispatches the two slow helper roles.
    // Why:
    // The parent process records both process numbers and the grandchild only waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (role === 'slow-parent') { ... } else if (role === 'slow-child') { ... }
    // ```
    match role.as_str() {
        // `SLOW_ROLE_PARENT` starts the grandchild and writes both process numbers to the marker.
        SLOW_ROLE_PARENT => {
            // `test_executable` is this test binary's path for the grandchild process.
            let test_executable: PathBuf =
                env::current_exe().expect("find the slow helper's own test binary");
            // What:
            // `Command::new(&test_executable)` starts this same test binary as the grandchild,
            // `.args(["--exact", SLOW_SEGMENT_HELPER_TEST_NAME, "--nocapture"])` runs only that helper,
            // `.env(SLOW_ROLE_VARIABLE, SLOW_ROLE_CHILD)` gives it the child role,
            // and `.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())` keeps it off the console.
            // Why:
            // The grandchild proves the worker's job object ends a descendant two levels below the worker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const grandchild = spawn(testExecutable, ['--exact', helperName, '--nocapture'], {
            //   env: { ...process.env, [SLOW_ROLE_VARIABLE]: SLOW_ROLE_CHILD },
            //   stdio: 'ignore',
            // });
            // ```
            let grandchild: Child = Command::new(&test_executable)
                .args(["--exact", SLOW_SEGMENT_HELPER_TEST_NAME, "--nocapture"])
                .env(SLOW_ROLE_VARIABLE, SLOW_ROLE_CHILD)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("start the slow segment's grandchild");
            // `grandchild_id` is the grandchild's Windows process number.
            let grandchild_id: u32 = grandchild.id();
            // `own_id` is this slow parent's Windows process number.
            let own_id: u32 = std::process::id();
            // `marker_path` is the file where the test reads both process numbers.
            let marker_path: PathBuf = PathBuf::from(
                env::var(SLOW_MARKER_VARIABLE).expect("slow helper has the marker variable"),
            );
            // What:
            // `marker_text` holds the slow parent and grandchild process numbers on one line.
            // Why:
            // The test parses both to check they are alive before the ending and gone after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const markerText = `${ownId} ${grandchildId}\n`;
            // ```
            let marker_text: String = format!("{own_id} {grandchild_id}\n");
            // `write_file` makes the marker's parent folders first.
            if let Some(parent) = marker_path.parent() {
                fs::create_dir_all(parent).expect("make slow helper marker parent");
            }
            // `fs::write(&marker_path, marker_text)` publishes both process numbers.
            fs::write(&marker_path, marker_text).expect("write slow helper marker");
            // `_grandchild` holds the child handle open while this slow parent waits.
            let _grandchild: Child = grandchild;
            // `loop { thread::sleep(...); }` keeps the slow parent alive until the job ends it.
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        }
        // `SLOW_ROLE_CHILD` keeps the grandchild alive until the job ends it.
        SLOW_ROLE_CHILD => {
            // `loop { thread::sleep(...); }` waits without spinning.
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        }
        // Any other role value is not a slow helper role.
        _other => {}
    }
}

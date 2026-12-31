#![allow(dead_code)]
//! What:
//! Shared fixtures for the worker tests:
//! disposable homes,
//! runtime folders,
//! stand-in commands,
//! throwaway Git repositories and a real `bash --norc --noprofile` session that starts a worker.
//! Why:
//! No test may write under `/tmp` or touch a real home,
//! every Git command needs its own `HOME` and runtime folder with no session bus,
//! and the worker's ending must be checked through a real shell holding a liveness pipe.

/// Stop the service while the test repository still names it.
#[path = "../finish_fixture_commit/mod.rs"]
mod finish_fixture_commit;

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

/// Import the sorted environment map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` allows repeated keys.
/// Why:
/// Each fixture keeps the complete environment its child processes see in one map.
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
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` is the standard library part that makes folders,
/// writes files,
/// sets modes and removes folders.
/// Why:
/// Each fixture creates disposable folders and scripts and removes them when it drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, readdirSync, writeFileSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the read trait and its buffered reader.
/// What:
/// `BufRead` gives `read_line` and `BufReader` wraps a byte stream to buffer that reading.
/// Why:
/// The fixture reads the results folder path line that `async-prompt start` prints on standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::io::{
    BufRead,
    BufReader,
};

/// Import the Unix permission constructors.
/// What:
/// `PermissionsExt` adds numeric modes such as `0o700` and `0o755` to file and folder permissions.
/// Why:
/// The runtime folder stands in for `$XDG_RUNTIME_DIR`,
/// which only its owner may enter,
/// and a stand-in command must carry an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's chmodSync sets the same permission bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers take borrowed folders and return owned paths for fixture files and results folders.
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
/// `ChildStdin` is its standard input pipe;
/// `Command` describes a program;
/// `ExitStatus` is how it ended;
/// `Output` holds a finished command's status and streams;
/// `Stdio` selects where a child's streams connect.
/// Why:
/// Tests make repositories with plain `git` and drive real bash sessions that start the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdin,
    Command,
    ExitStatus,
    Output,
    Stdio,
};

/// Import the thread sleep function.
/// What:
/// `std::thread::sleep` pauses the calling thread for a span of time.
/// Why:
/// Poll loops pause between looks so the test spends no processor time spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise((resolve) => setTimeout(resolve, ms));
/// ```
use std::thread;

/// Import the clock types.
/// What:
/// `Duration` is a span of time and `Instant` is a moment on the monotonic clock.
/// Why:
/// Every wait in these tests has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() gives milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The shell script that starts a worker the way a hook does.
/// `include_str!` copies the script into the test binary while it is built,
/// so it is read from a file with its own extension rather than written inside a Rust string.
/// Why:
/// The liveness pipe and shell exit cases must run real `bash --norc --noprofile`,
/// and the script is the shell code a hook will run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startScript = readFileSync(new URL('./start_a_worker_like_a_hook.bash', import.meta.url), 'utf8');
/// ```
const START_A_WORKER_LIKE_A_HOOK: &str = include_str!("start_a_worker_like_a_hook.bash");

/// What:
/// The mode that makes the fixture runtime folder owner-only.
/// `u32` is the whole number type `Permissions::from_mode` takes;
/// its siblings `u64` and `i32` would need conversions first.
/// Why:
/// The runtime folder stands in for `$XDG_RUNTIME_DIR`,
/// which the design says only the owner may enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FOLDER_MODE = 0o700;
/// ```
const PRIVATE_FOLDER_MODE: u32 = 0o700;

/// What:
/// The mode that makes a stand-in command executable.
/// `u32` is used for the same reason as `PRIVATE_FOLDER_MODE`.
/// Why:
/// The program lookup requires an execute bit on each stand-in command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
pub const EXECUTABLE_MODE: u32 = 0o755;

/// What:
/// The sleep between two looks in a bounded wait.
/// Why:
/// The pause avoids spinning on the processor while still noticing a fast child quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 10;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
/// The initial file name every fixture repository commits.
/// Why:
/// A commit makes a repository with a branch and a clean working tree for `git status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_FILE_NAME = 'file.txt';
/// ```
const INITIAL_FILE_NAME: &str = "file.txt";

/// What:
/// The initial file text committed in every fixture repository.
/// Why:
/// One line ending with a line feed matches what the Git wrapper expects.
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
/// const TEST_AUTHOR_EMAIL = 'worker-test@example.com';
/// ```
const TEST_AUTHOR_EMAIL: &str = "worker-test@example.com";

/// What:
/// The author name every fixture repository uses.
/// Why:
/// A throwaway commit needs a name;
/// this one is made up for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_AUTHOR_NAME = 'Worker Test';
/// ```
const TEST_AUTHOR_NAME: &str = "Worker Test";

/// What:
/// The folder under the package's build directory that holds worker fixture folders.
/// Why:
/// Rule `ATH` forbids scratch under `/tmp`,
/// so every fixture lives under the package's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SCRATCH_FOLDER = 'worker-test-scratch';
/// ```
const TEST_SCRATCH_FOLDER: &str = "worker-test-scratch";

/// What:
/// One disposable fixture folder with its own home,
/// runtime,
/// configuration and state folders.
/// Why:
/// Tests share one helper so no fixture touches a real home,
/// real runtime folder or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkerScratch {
///   readonly path: string;
///   environment: Map<string, string>;
/// }
/// ```
pub struct WorkerScratch {
    /// What:
    /// The root folder of all this fixture's files.
    /// `PathBuf` owns the path;
    /// `&Path` could not be stored in the struct.
    /// Why:
    /// Every fixture folder and file is built under this root.
    path: PathBuf,
    /// What:
    /// The disposable `HOME` every child sees.
    /// Why:
    /// Git and configuration readers need a home that is not the real one.
    home: PathBuf,
    /// What:
    /// The disposable `XDG_RUNTIME_DIR` every child sees.
    /// Why:
    /// The worker makes its results folder under this private runtime folder.
    runtime: PathBuf,
    /// What:
    /// The disposable `XDG_CONFIG_HOME` every child sees.
    /// Why:
    /// The worker reads configuration only from this fixture's folder.
    config_home: PathBuf,
    /// What:
    /// The disposable `XDG_STATE_HOME` every child sees.
    /// Why:
    /// The worker writes the folder's last values into this fixture's state folder.
    state_home: PathBuf,
    /// What:
    /// The folder of stand-in commands prepended to `PATH`.
    /// Why:
    /// A configured tool-version entry finds its stand-in command here first.
    bin: PathBuf,
    /// What:
    /// The complete environment handed to the worker binary and fixture Git runs.
    /// Why:
    /// Every child gets its own home,
    /// runtime,
    /// config and state folders and no session bus.
    environment: BTreeMap<OsString, OsString>,
}

impl WorkerScratch {
    /// What:
    /// Makes a fresh disposable fixture folder for one named test.
    /// `WorkerScratch` owns the folder and removes it when dropped.
    /// Why:
    /// Every test gets its own folder and leaves nothing under the build directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): WorkerScratch
    /// ```
    pub fn new(name: &str) -> WorkerScratch {
        // What:
        // `env!("CARGO_MANIFEST_DIR")` is this package's folder known at compile time,
        // and `.join` adds one path piece at a time.
        // Why:
        // The fixture root lives under the package's build output, never under `/tmp`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(packageFolder, 'target', 'worker-test-scratch');
        // ```
        let scratch_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(TEST_SCRATCH_FOLDER);
        // `fs::create_dir_all` makes the scratch root and any missing parents.
        fs::create_dir_all(&scratch_root).expect("make worker test scratch root");
        // What:
        // `format!("{name}-{}-{nanos}", std::process::id())` adds the process number and clock to the test name.
        // `SystemTime::now()` reads the wall clock, and `.duration_since(UNIX_EPOCH)` gives the span since the epoch.
        // Why:
        // Two test processes and two runs never share one fixture folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderName = `${name}-${process.pid}-${Date.now()}`;
        // ```
        let unique: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let folder_name: String = format!("{name}-{}-{unique}", std::process::id());
        let path: PathBuf = scratch_root.join(folder_name);
        // What:
        // `PathBuf::join` builds each subfolder path from the fixture root.
        // Why:
        // Home, runtime, configuration and state folders all stay inside this disposable root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = join(path, 'home');
        // ```
        let home: PathBuf = path.join("home");
        let runtime: PathBuf = path.join("runtime");
        let config_home: PathBuf = path.join("config-home");
        let state_home: PathBuf = path.join("state-home");
        let bin: PathBuf = path.join("bin");
        // `fs::create_dir_all` makes each fixture folder and any missing parent.
        for folder in [&home, &runtime, &config_home, &state_home, &bin] {
            fs::create_dir_all(folder).expect("make worker fixture folder");
        }
        // What:
        // `fs::Permissions::from_mode(PRIVATE_FOLDER_MODE)` builds `0700` bits
        // and `fs::set_permissions` applies them to the runtime folder.
        // Why:
        // The fixture runtime folder is private like `$XDG_RUNTIME_DIR`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chmodSync(runtime, PRIVATE_FOLDER_MODE);
        // ```
        fs::set_permissions(&runtime, fs::Permissions::from_mode(PRIVATE_FOLDER_MODE))
            .expect("keep fixture runtime folder private");
        // What:
        // `std::env::vars_os().collect()` starts the child environment from this test process's variables.
        // Why:
        // The child still needs the system `PATH` and locale while its own home and runtime folders are replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = new Map(Object.entries(process.env));
        // ```
        let mut environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
        // What:
        // The list collects every Git variable's name before removing it,
        // because changing the map would invalidate a borrow of its keys.
        // Why:
        // A Git variable inherited from the test's checkout could redirect discovery into another repository.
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
        // `for key in git_names` owns each copied name and `.remove(&key)` drops that variable.
        for key in git_names {
            environment.remove(&key);
        }
        // `.remove` also drops the session bus variable so no fixture child reaches the session bus.
        environment.remove(&OsString::from("DBUS_SESSION_BUS_ADDRESS"));
        // What:
        // `.insert(OsString::from(...), value)` sets one fixture variable; `PathBuf::into_os_string()` moves the path into owned environment text.
        // Why:
        // Every child gets this fixture's disposable folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set('HOME', home);
        // ```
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
        // `GIT_CONFIG_NOSYSTEM=1` keeps the system Git configuration out of fixture repositories.
        environment.insert(OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1"));
        // `GIT_CEILING_DIRECTORIES` stops Git discovery at this fixture folder,
        // so a plain folder under it is not seen as inside the package's repository.
        environment.insert(
            OsString::from("GIT_CEILING_DIRECTORIES"),
            path.clone().into_os_string(),
        );
        // What:
        // `CARGO_TARGET_DIR` points at this fixture folder, which the Git wrapper exempts from its worktree guards,
        // so fixture commits run inside disposable repositories.
        // Why:
        // A throwaway repository under the package's target folder needs Git commands that write its files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set('CARGO_TARGET_DIR', path);
        // ```
        environment.insert(
            OsString::from("CARGO_TARGET_DIR"),
            path.clone().into_os_string(),
        );
        // What:
        // `environment.get(&OsString::from("PATH"))` borrows the inherited search path,
        // and `.cloned().unwrap_or_else(...)` owns it or falls back to the system folders.
        // Why:
        // Prepending the stand-ins folder lets fixture entries find their commands while system tools stay reachable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const oldPath = environment.get('PATH') ?? '/usr/bin:/bin';
        // ```
        let old_path: OsString = environment
            .get(&OsString::from("PATH"))
            .cloned()
            .unwrap_or_else(|| return OsString::from("/usr/bin:/bin"));
        // What: `with_only_the_fixtures_async_prompt(&bin, old_path.as_os_str(), &path)` builds the fixture `PATH` (each `&` borrows a path, `.as_os_str()` borrows the owned `PATH` as `OsStr`).
        // Why: the stand-ins folder comes first and the machine folders must hold no installed `async-prompt`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newPath = withOnlyTheFixturesAsyncPrompt(bin, oldPath, path);
        // environment.set('PATH', newPath);
        // ```
        let new_path: OsString =
            a_search_path_without_an_installed_async_prompt::with_only_the_fixtures_async_prompt(
                &bin,
                old_path.as_os_str(),
                &path,
            );
        environment.insert(OsString::from("PATH"), new_path);
        // What:
        // `fs::write` writes the hook script under this fixture root and `fs::set_permissions` gives it `0755`.
        // Why:
        // The real bash session runs this script from a file, and the test can check it with `bash -n`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(path, 'start...bash'), START_A_WORKER_LIKE_A_HOOK);
        // chmodSync(scriptPath, EXECUTABLE_MODE);
        // ```
        let script_path: PathBuf = path.join("start_a_worker_like_a_hook.bash");
        fs::write(&script_path, START_A_WORKER_LIKE_A_HOOK).expect("write bash start script");
        fs::set_permissions(&script_path, fs::Permissions::from_mode(EXECUTABLE_MODE))
            .expect("make bash start script executable");
        // What:
        // The struct literal puts the paths and environment together as this fixture's value.
        // Why:
        // Every helper reads the same disposable folders and environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path, home, runtime, configHome, stateHome, bin, environment };
        // ```
        return WorkerScratch {
            path,
            home,
            runtime,
            config_home,
            state_home,
            bin,
            environment,
        };
    }

    /// What:
    /// Borrows the fixture root folder.
    /// Why:
    /// Tests join names onto it for working folders,
    /// configuration files and markers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.path; }
    /// ```
    pub fn path(&self) -> &Path {
        return &self.path;
    }

    /// What:
    /// Borrows the disposable home folder.
    /// Why:
    /// The Google Cloud fixture writer places its files under this home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get home(): string { return this.home; }
    /// ```
    pub fn home(&self) -> &Path {
        return &self.home;
    }

    /// What:
    /// Borrows the fixture's private runtime folder.
    /// Why:
    /// Tests look in it for the prompt's results folder and check its removal.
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
    /// `PathBuf` owns the joined path;
    /// its sibling `&Path` would borrow from this fixture.
    /// Why:
    /// A natural-end test checks the last shown value stored there after the worker removed its results folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get stateDirectory(): string { return join(this.stateHome, 'monochromatic-dev', 'async-prompt'); }
    /// ```
    pub fn state_directory(&self) -> PathBuf {
        return self
            .state_home
            .join("monochromatic-dev")
            .join("async-prompt");
    }

    /// What:
    /// Gives the environment map handed to every fixture child.
    /// Why:
    /// The worker binary starts with exactly these variables,
    /// with its own home and no session bus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get environment(): Map<string, string> { return this.environment; }
    /// ```
    pub fn environment(&self) -> &BTreeMap<OsString, OsString> {
        return &self.environment;
    }

    /// What:
    /// Sets one variable in the fixture's environment map.
    /// Why:
    /// A test can tell a stand-in or Git hook which marker file to write without hard-coding the path in the script.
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
        // What:
        // `.insert(OsString::from(name), OsString::from(value))` stores the copied name and value.
        // Why:
        // The child environment needs owned values that outlive the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set(name, value);
        // ```
        self.environment
            .insert(OsString::from(name), OsString::from(value));
    }

    /// What:
    /// Makes a folder below the fixture root and returns its path.
    /// Why:
    /// Working folders,
    /// marker folders and repository roots are built inside the disposable fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dir(relative: string): string
    /// ```
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `join` adds the relative path pieces below the fixture root.
        let folder: PathBuf = self.path.join(relative);
        // `create_dir_all` makes every missing folder.
        fs::create_dir_all(&folder).expect("make worker fixture folder");
        return folder;
    }

    /// What:
    /// Writes a file below the fixture,
    /// making its parent folders first.
    /// Why:
    /// Tests place marker files,
    /// configuration files and hook scripts at known paths.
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
            fs::create_dir_all(parent).expect("make fixture file parent folder");
        }
        // What:
        // `fs::write(path, content)` writes the borrowed text as the file's whole bytes.
        // Why:
        // Each fixture file holds exactly the text the test states.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(path, content);
        // ```
        fs::write(path, content).expect("write worker fixture file");
    }

    /// What:
    /// Writes one executable stand-in command into the fixture's `bin` folder.
    /// What in detail:
    /// The file starts with `#!/bin/sh`,
    /// then the given body,
    /// and is given `0755`.
    /// Why:
    /// A configured tool-version entry finds and runs this stand-in command on the fixture's `PATH`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeStandIn(name: string, body: string): void {
    ///   writeFile(join(bin, name), `#!/bin/sh\n${body}\n`);
    ///   chmodSync(join(bin, name), EXECUTABLE_MODE);
    /// }
    /// ```
    pub fn write_stand_in(
        &self,
        name: &str,
        body: &str,
    ) {
        // `format!` builds the whole script text from the header and the body.
        let script: String = format!("#!/bin/sh\n{body}\n");
        // `self.bin.join(name)` puts the stand-in inside the folder first on `PATH`.
        let path: PathBuf = self.bin.join(name);
        // `fs::write` writes the script's text.
        fs::write(&path, script).expect("write stand-in command");
        // What:
        // `fs::set_permissions(&path, Permissions::from_mode(EXECUTABLE_MODE))` sets the execute bits.
        // Why:
        // The tool-version lookup skips a file with no execute bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chmodSync(path, EXECUTABLE_MODE);
        // ```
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
        // `join` builds the configuration folder under the fixture's `XDG_CONFIG_HOME`.
        let folder: PathBuf = self
            .config_home
            .join("monochromatic-dev")
            .join("async-prompt");
        // `write_file` makes the folder and writes the file.
        self.write_file(&folder.join("prompt.jsonc"), content);
    }

    /// What:
    /// Writes a Google Cloud configuration folder and points `CLOUDSDK_CONFIG` at it.
    /// Why:
    /// The `gcloud` slow segment reads `active_config` and a configuration file from this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeGcloudConfiguration(account: string, region: string): void
    /// ```
    pub fn write_gcloud_configuration(
        &mut self,
        account: &str,
        region: &str,
    ) -> PathBuf {
        // `self.path.join("gcloud-config")` names this fixture's own gcloud folder.
        let folder: PathBuf = self.path.join("gcloud-config");
        let configurations: PathBuf = folder.join("configurations");
        fs::create_dir_all(&configurations).expect("make gcloud fixture folder");
        // `write_file` writes the active configuration name `default`.
        self.write_file(&folder.join("active_config"), "default");
        // `format!` builds the properties text with `[core]` and `[compute]` sections.
        let properties: String =
            format!("[core]\naccount = {account}\n[compute]\nregion = {region}\n");
        self.write_file(&configurations.join("config_default"), &properties);
        // `.insert` points `CLOUDSDK_CONFIG` at the folder just written.
        self.environment.insert(
            OsString::from("CLOUDSDK_CONFIG"),
            folder.clone().into_os_string(),
        );
        return folder;
    }

    /// What:
    /// Runs plain `git` in one folder with this fixture's environment and returns its output.
    /// Why:
    /// Throwaway repositories are made with plain `git` under the fixture's own `HOME` and runtime folder.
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
        // Reuse this fixture's environment when asking a commit service to retire.
        return finish_fixture_commit::run(arguments, |words| {
            // `Command::new("git")` finds plain `git` first on the inherited `PATH`.
            let mut command: Command = Command::new("git");
            command
                .args(words)
                .current_dir(working_folder)
                .stdin(Stdio::null())
                .env_clear()
                .envs(&self.environment);
            // `.output()` waits for the command and collects its status and streams.
            return command.output().expect("run plain git");
        });
    }

    /// What:
    /// Runs plain `git` and fails the test with Git's words when it exits nonzero.
    /// Why:
    /// Every fixture repository command must succeed before the test arranges its repository.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function git(folder: string, args: string[]): SpawnSyncReturns
    /// ```
    pub fn git(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) -> Output {
        // `git_raw` runs the command with the fixture environment.
        let output: Output = self.git_raw(working_folder, arguments);
        // `assert!` ends the test with the words Git printed when the status is nonzero.
        assert!(
            output.status.success(),
            "git {arguments:?} failed in {}: {}",
            working_folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        return output;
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
        // `self.dir(relative)` makes the repository's working folder inside the fixture.
        let repository: PathBuf = self.dir(relative);
        // `git init --initial-branch=main .` makes the repository.
        self.git(&repository, &["init", "--initial-branch=main", "."]);
        // Identity settings are needed by the first fixture commit.
        self.git(&repository, &["config", "user.email", TEST_AUTHOR_EMAIL]);
        self.git(&repository, &["config", "user.name", TEST_AUTHOR_NAME]);
        // `write_file` writes the one committed file.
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

    /// What:
    /// Starts a real `bash --norc --noprofile` session that runs `async-prompt start` the way a hook would.
    /// `mode` is `hold`,
    /// `close` or `exit`;
    /// `wait_file` pauses the script until that marker file has text.
    /// Why:
    /// The worker's liveness pipe and group ending are tested through an actual shell holding the pipe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startInBash(folder: string, mode: string, waitFile?: string): BashWorker
    /// ```
    pub fn start_in_bash(
        &self,
        folder: &Path,
        mode: &str,
        wait_file: Option<&Path>,
    ) -> BashWorker {
        // `env!("CARGO_BIN_EXE_async-prompt")` is the path of the built binary Cargo made for these tests.
        let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
        // `self.path.join(...)` names the script file written in `new`.
        let script_path: PathBuf = self.path.join("start_a_worker_like_a_hook.bash");
        // `wait_file` becomes an empty argument when the test needs no marker.
        let wait_text: String = match wait_file {
            Some(path) => path.to_string_lossy().into_owned(),
            None => String::new(),
        };
        // `Command::new("bash")` starts the system bash directly with the fixture script.
        let mut command: Command = Command::new("bash");
        command
            .arg("--norc")
            .arg("--noprofile")
            .arg(&script_path)
            .arg(binary)
            .arg(folder)
            .arg(mode)
            .arg(&wait_text)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .env_clear()
            .envs(&self.environment);
        // `.spawn()` starts bash and returns its handle without waiting.
        let mut child: Child = command.spawn().expect("start bash worker fixture");
        // `.stdin.take().expect(...)` takes the pipe this test writes to so the script can wait for it.
        let stdin: ChildStdin = child.stdin.take().expect("take bash fixture stdin");
        // `.stdout.take().expect(...)` takes the pipe `async-prompt start` prints the results folder path into.
        let stdout = child.stdout.take().expect("take bash fixture stdout");
        // What:
        // `BufReader::new(stdout)` wraps the pipe so `read_line` reads the one path line.
        // Why:
        // The protocol from `start` to the hook is one line naming the results folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = createInterface({ input: stdout });
        // const line = await reader[Symbol.asyncIterator]().next();
        // ```
        let mut reader: BufReader<std::process::ChildStdout> = BufReader::new(stdout);
        let mut line: String = String::new();
        // `read_line(&mut line)` reads until the newline after the folder path.
        reader.read_line(&mut line).expect("read start output");
        // `assert!` fails when start printed no path line, naming what it got.
        assert!(
            !line.trim().is_empty(),
            "async-prompt start printed no results folder path"
        );
        // `PathBuf::from(line.trim())` owns the printed path without its line ending.
        let results_folder: PathBuf = PathBuf::from(line.trim());
        // What:
        // The struct literal stores the running bash, its stdin pipe, the printed folder and its not-yet-waited state.
        // Why:
        // The test can inspect the folder while bash holds the liveness pipe, then close the pipe or let bash exit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { child, stdin, resultsFolder, waited: false };
        // ```
        return BashWorker {
            child,
            stdin: Some(stdin),
            results_folder,
            waited: false,
        };
    }
}

impl Drop for WorkerScratch {
    /// What:
    /// Removes the fixture folder and everything inside it when the test ends.
    /// Why:
    /// A failed assertion still drops the fixture,
    /// so no test leaves folders under the build directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct TS equivalent; a finalizer removes the folder
    /// ```
    fn drop(&mut self) {
        // `let _ = ...` discards a cleanup failure so it cannot hide the test's own failure.
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// What:
/// One running `bash --norc --noprofile` session that started a worker.
/// Why:
/// Tests need the session's stdin pipe to control when the shell closes the liveness pipe or exits,
/// and the results folder path `start` printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BashWorker {
///   child: ChildProcess;
///   stdin?: Writable;
///   resultsFolder: string;
///   waited: boolean;
///   closeInput(): void;
///   shellIsRunning(): boolean;
///   wait(): ExitStatus;
/// }
/// ```
pub struct BashWorker {
    /// The running bash process that holds the liveness pipe.
    child: Child,
    /// The pipe the test closes to let the script move on after `hold` or `close`.
    stdin: Option<ChildStdin>,
    /// The results folder path `start` printed.
    results_folder: PathBuf,
    /// Whether the test already waited for the bash process,
    /// so drop does not wait again.
    waited: bool,
}

impl BashWorker {
    /// What:
    /// Borrows the results folder path printed by `start`.
    /// Why:
    /// Tests read results from this folder while the worker runs and check its removal after a natural end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get resultsFolder(): string { return this.resultsFolder; }
    /// ```
    pub fn results_folder(&self) -> &Path {
        return &self.results_folder;
    }

    /// What:
    /// Closes the test's end of the script's standard input pipe.
    /// Why:
    /// After the script's `cat` sees end of file,
    /// it closes the shell's liveness pipe in `hold` mode,
    /// or lets the shell exit in `close` mode.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closeInput(): void { this.stdin?.end(); this.stdin = undefined; }
    /// ```
    pub fn close_input(&mut self) {
        // `.take()` moves the pipe out and `drop` closes its writing end.
        let _closed: Option<ChildStdin> = self.stdin.take();
    }

    /// What:
    /// Says whether the bash process is still running.
    /// Why:
    /// The close test checks the worker's group is gone while the shell itself is still alive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shellIsRunning(): boolean { return this.child.exitCode === null; }
    /// ```
    pub fn shell_is_running(&mut self) -> bool {
        // What:
        // `self.child.try_wait()` checks for an exit without blocking and returns `Result<Option<ExitStatus>>`.
        // `match` returns true only for `Ok(None)`, meaning no exit yet.
        // Why:
        // The test must know the shell is still holding the pipe at the moment it checks the worker's group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.child.exitCode === null;
        // ```
        return match self.child.try_wait() {
            Ok(None) => true,
            _other => false,
        };
    }

    /// What:
    /// Waits for the bash session to exit and returns its status.
    /// Why:
    /// The shell-exit test must know the shell has ended before checking the worker's group is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(): ExitStatus { this.closeInput(); return this.child.wait(); }
    /// ```
    pub fn wait(&mut self) -> ExitStatus {
        // Closing the test's input pipe lets a waiting `cat` finish when the script is in `hold` or `close`.
        self.close_input();
        // `.wait()` waits for bash and reaps it; `.expect(...)` fails the test if it cannot be reaped.
        let status: ExitStatus = self.child.wait().expect("wait for bash worker fixture");
        // Mark the process waited so drop does not wait a second time.
        self.waited = true;
        return status;
    }
}

impl Drop for BashWorker {
    /// What:
    /// Ends and reaps the bash session if a test failed before it waited.
    /// Why:
    /// A failed assertion must not leave a shell and worker process running after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct TS equivalent; a finalizer kills and waits for the process
    /// ```
    fn drop(&mut self) {
        // A session already waited is done.
        if self.waited {
            return;
        }
        // Closing the test's input pipe lets an unforced script leave its wait.
        self.close_input();
        // What:
        // `self.child.kill()` sends SIGKILL to the bash process itself; its descriptors close with it.
        // `let _ = ...` ignores a kill failure because the process may already have exited.
        // Why:
        // The shell closes its liveness pipe on exit, which ends the worker group even when the test fails early.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.child.kill('SIGKILL'); } catch {}
        // ```
        let _killed: std::io::Result<()> = self.child.kill();
        // `.wait()` reaps the process and `let _ = ...` ignores a wait failure during cleanup.
        let _reaped = self.child.wait();
    }
}

/// What:
/// Waits until `condition` is true or the given limit passes,
/// failing the test on the deadline.
/// `Duration` is the span of time the wait may take;
/// its siblings `Instant` and `SystemTime` are moments rather than spans.
/// Why:
/// Every wait in these tests is bounded and says what it was waiting for when it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitFor(label: string, limitMs: number, condition: () => boolean): void
/// ```
pub fn wait_for(
    label: &str,
    limit: Duration,
    mut condition: impl FnMut() -> bool,
) {
    // `Instant::now() + limit` is the deadline after which the wait fails.
    let deadline: Instant = Instant::now() + limit;
    // What:
    // `loop { ... }` repeats until the condition holds or the deadline passes.
    // Why:
    // A child result arrives a short and variable time after its start, so the test polls with a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // `.is_empty`? No: the condition is the caller's closure; calling `condition()` runs one look.
        if condition() {
            return;
        }
        // What:
        // `if Instant::now() >= deadline` checks whether the bound passed; `panic!` ends the test with the label.
        // Why:
        // No wait may hang forever, and the failure names what never happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Date.now() >= deadline) throw new Error(`timed out waiting for ${label}`);
        // ```
        if Instant::now() >= deadline {
            panic!("timed out waiting for {label}");
        }
        // `thread::sleep(POLL_INTERVAL)` pauses this test thread between looks.
        thread::sleep(POLL_INTERVAL);
    }
}

/// What:
/// Lists the process numbers whose process group is `group`,
/// by reading `/proc`.
/// `i32` is the process number type Linux uses;
/// its siblings `u32` and `pid_t` aliases would need conversions.
/// Why:
/// Closing the liveness pipe must leave no process in the worker's group,
/// Git's own children included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesInGroup(group: number): number[]
/// ```
pub fn processes_in_group(group: i32) -> Vec<i32> {
    // What:
    // `Vec::new()` makes an empty growable list of process numbers.
    // Why:
    // Every process whose `/proc/<pid>/stat` reports this group is collected here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pids: number[] = [];
    // ```
    let mut pids: Vec<i32> = Vec::new();
    // What:
    // `fs::read_dir("/proc")` lists one entry per process; `let Ok(entries) = ... else { return pids; }` returns empty when reading fails.
    // Why:
    // The `/proc` stat files tell this process group membership without signalling anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries;
    // try { entries = readdirSync('/proc'); } catch { return pids; }
    // ```
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    // What:
    // `for entry_result in entries` visits each process entry result.
    // Why:
    // Non-numeric names such as `self` are skipped and numeric ones are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for entry_result in entries {
        let Ok(entry) = entry_result else {
            continue;
        };
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        // `name.parse::<i32>()` reads a process number; `let Ok(pid) = ... else { continue; }` skips a non-numeric name.
        let Ok(pid) = name.parse::<i32>() else {
            continue;
        };
        // What:
        // `fs::read_to_string(format!("/proc/{pid}/stat"))` reads the process's stat line;
        // `let Ok(stat) = ... else { continue; }` skips a process that exited between listing and reading.
        // Why:
        // The fifth field of the stat line is the process group number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let stat;
        // try { stat = readFileSync(`/proc/${pid}/stat`, 'utf8'); } catch { continue; }
        // ```
        let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };
        // What:
        // `stat.rfind(')')` finds the closing parenthesis of the process name; `let Some(close) = ... else { continue; }` skips a malformed line.
        // Why:
        // The process name can contain spaces and parentheses, so fields after it are counted from its last closing parenthesis.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const close = stat.lastIndexOf(')');
        // if (close < 0) continue;
        // ```
        let Some(close) = stat.rfind(')') else {
            continue;
        };
        // What:
        // `&stat[close + 1..]` borrows the text after the closing parenthesis,
        // `.split_whitespace()` yields its space-separated fields,
        // and `.nth(2)` takes the third one, which is `pgrp`.
        // Why:
        // The fields after the name are state, parent number and process group number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pgrp = Number(stat.slice(close + 1).trim().split(/\s+/)[2]);
        // ```
        let Some(pgrp_text) = stat[close + 1..].split_whitespace().nth(2) else {
            continue;
        };
        // `pgrp_text.parse::<i32>()` reads the group number; `let Ok(pgrp) = ... else { continue; }` skips a malformed field.
        let Ok(pgrp) = pgrp_text.parse::<i32>() else {
            continue;
        };
        // What:
        // `if pgrp == group` adds this process number when it belongs to the wanted group.
        // Why:
        // The caller checks whether any process of the worker's group remains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pgrp === group) pids.push(pid);
        // ```
        if pgrp == group {
            pids.push(pid);
        }
    }
    return pids;
}

/// What:
/// Reads one process's command name from `/proc/<pid>/comm`.
/// `Option<String>` is the trimmed name or `None` when the process has ended;
/// its sibling `String` alone could not tell an ended process from a missing name.
/// Why:
/// A failing Git status test waits until the worker group holds no process named `git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processName(pid: number): string | undefined
/// ```
pub fn process_name(pid: i32) -> Option<String> {
    // `.ok()` turns a read failure into `None`, and `?` returns it from this function.
    let text: String = fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    // `.trim().to_string()` copies the name without its line ending into an owned string.
    return Some(text.trim().to_string());
}

/// What:
/// Says whether any process in `group` has command name `name`.
/// Why:
/// The failing Git status test waits for the Git child to leave before checking that no git-status result exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupHasProcessNamed(group: number, name: string): boolean
/// ```
pub fn group_has_process_named(
    group: i32,
    name: &str,
) -> bool {
    // `processes_in_group(group)` lists the group's process numbers.
    let pids: Vec<i32> = processes_in_group(group);
    // What:
    // `.into_iter().any(...)` consumes the list and returns true at the first matching name.
    // The closure `|pid|` calls `process_name(pid)` and compares it with `name`.
    // Why:
    // One Git process still running means the status call has not finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pids.some((pid) => processName(pid) === name);
    // ```
    return pids.into_iter().any(|pid| {
        return process_name(pid).as_deref() == Some(name);
    });
}

/// What:
/// Reads a marker file's text into a string,
/// waiting until it exists and is non-empty.
/// Why:
/// Stand-in scripts and Git hooks write process numbers and their group into marker files before sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForMarker(path: string): string
/// ```
pub fn wait_for_marker(path: &Path) -> String {
    // `wait_for` waits until the marker has bytes, with a bounded deadline that names the path.
    let label: String = format!("marker {}", path.display());
    // `wait_for` takes a closure that checks the marker's size; `path.exists()` and `.metadata()` both return values.
    wait_for(&label, A_HANG, || {
        return path.exists()
            && path
                .metadata()
                .map(|meta| return meta.len() > 0)
                .unwrap_or(false);
    });
    // `fs::read_to_string(path)` reads the finished marker text; `.expect(...)` fails the test if it cannot.
    return fs::read_to_string(path).expect("read worker marker file");
}

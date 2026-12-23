#![allow(dead_code)]
//! What:
//! Shared fixtures for the Rust,
//! Python and Java tool-version tests:
//! disposable folders under the package's build folder,
//! stand-in programs written there,
//! environment snapshots,
//! and bounded waits.
//! Why:
//! No test may touch this machine's real toolchains,
//! its home folder or the system
//! temporary directory,
//! and no wait may run without a deadline.

/// Import the sorted map.
/// What:
/// `BTreeMap` owns its keys and keeps them in sorted order;
/// its sibling `HashMap` finds a key faster but forgets the order.
/// Why:
/// The machine view stores environment variables in one of these maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating-system text type.
/// What:
/// `OsString` owns text whose bytes may be any the operating system allows;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// The machine view keeps each variable as the operating system gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's process.env values are always JavaScript strings.
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` creates folders,
/// writes files,
/// reads files,
/// sets permissions and removes folders.
/// Why:
/// Each fixture folder and stand-in program is built and cleaned up through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission helpers.
/// What:
/// `PermissionsExt` adds `from_mode` and `mode` to file permissions on Unix.
/// Why:
/// A stand-in program must carry execute bits to be found on `PATH` and started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's chmodSync(path, 0o755) sets the same bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Helpers borrow fixture folders and return new paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the answer channel.
/// What:
/// `Receiver` waits for a value sent from another thread;
/// `channel` makes the sending and receiving ends.
/// Why:
/// A test that ends a child from another thread waits for the reader's answer with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Promise resolved from the other task is the closest equivalent.
/// ```
use std::sync::mpsc::{
    Receiver,
    channel,
};

/// Import the atomic folder counter.
/// What:
/// `AtomicU64` is a shared 64-bit counter safe to add to from any thread.
/// Why:
/// Two fixtures made at the same moment get different folder names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A module-level counter variable serves the same purpose on one thread.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the clock and duration.
/// What:
/// `Instant` measures elapsed time for a test's deadline;
/// `Duration` is a length of time.
/// Why:
/// Every wait in these tests is bounded by a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// const deadlineMs = 10_000;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root and environment snapshot the readers inspect.
/// Why:
/// Every reader takes a snapshot instead of reading this process's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The folder under the package's build directory that holds disposable folders.
const TEST_SCRATCH_FOLDER: &str = "test-scratch";

/// The permission bits of a stand-in program.
/// It is the usual `0755`:
/// readable and executable by the owner and others.
const EXECUTABLE_PERMISSIONS: u32 = 0o755;

/// The number two used to grow a unique folder name when a counter is needed.
const FIRST_FIXTURE_NUMBER: u64 = 0;

/// The sequence number shared by fixtures in this test process.
static NEXT_FIXTURE_NUMBER: AtomicU64 = AtomicU64::new(FIRST_FIXTURE_NUMBER);

/// What:
/// One disposable folder under the package's build directory,
/// removed when dropped.
/// `PathBuf` owns the folder's path;
/// its sibling `Path` only lends one.
/// Why:
/// Each test gets its own folder and leaves nothing behind after it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DisposableFolder {
///   path: string;
///   [Symbol.dispose]() { rmSync(path, { recursive: true, force: true }); }
/// }
/// ```
pub struct DisposableFolder {
    /// The absolute path of this fixture's folder.
    path: PathBuf,
    /// A disposable home folder for programs that read `HOME`.
    home: PathBuf,
    /// A disposable runtime folder for programs that read `XDG_RUNTIME_DIR`.
    xdg_runtime: PathBuf,
}

impl DisposableFolder {
    /// What:
    /// Creates a fresh disposable folder for one named test.
    /// Why:
    /// A rerun or two tests at once must not share one fixture folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const path = join(packageRoot, 'target', 'test-scratch', `${name}-${process.pid}-${counter++}`);
    /// mkdirSync(path, { recursive: true });
    /// ```
    pub fn new(name: &str) -> DisposableFolder {
        // What:
        // `env!("CARGO_MANIFEST_DIR")` is the package folder known at compile time.
        // Why:
        // The build's `target` folder is writable and is not the system temporary directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(packageRoot, 'target', 'test-scratch');
        // ```
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(TEST_SCRATCH_FOLDER);
        // What:
        // `fetch_add(1, Ordering::SeqCst)` returns the old count and adds one.
        // Why:
        // The number makes two fixtures of a repeated name apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = nextFixtureNumber++;
        // ```
        let number: u64 = NEXT_FIXTURE_NUMBER.fetch_add(1, Ordering::SeqCst);
        // What:
        // `format!` builds a folder name from the test's name, process number and counter.
        // Why:
        // Parallel test processes and repeated calls cannot collide.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderName = `${name}-${process.pid}-${number}`;
        // ```
        let folder_name: String = format!("{name}-{}-{number}", std::process::id());
        // `.join(folder_name)` adds that name under the scratch root.
        let path: PathBuf = root.join(folder_name);
        // What:
        // `fs::remove_dir_all` removes an old copy; `.ok()` ignores a missing one.
        // Why:
        // A previous crash may have left the same folder behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rmSync(path, { recursive: true, force: true });
        // ```
        fs::remove_dir_all(&path).ok();
        // The fixture's own home and runtime folders live inside it.
        let home: PathBuf = path.join("home");
        let xdg_runtime: PathBuf = path.join("xdg-runtime");
        // What:
        // `fs::create_dir_all` makes a folder and every missing parent.
        // Why:
        // The folders must exist before a fixture writes into them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(home, { recursive: true });
        // mkdirSync(xdgRuntime, { recursive: true });
        // ```
        fs::create_dir_all(&home).expect("make fixture home");
        fs::create_dir_all(&xdg_runtime).expect("make fixture runtime folder");
        // What:
        // `fs::write` puts an invalid `rust-toolchain` file at the fixture's root.
        // Why:
        // Starship's ancestor scan for a toolchain file stops at the first folder holding one,
        // so this keeps an unset scan inside the fixture instead of climbing into the real home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(path, 'rust-toolchain'), '../not-a-toolchain\n');
        // ```
        fs::write(path.join("rust-toolchain"), "../not-a-toolchain\n")
            .expect("write fixture toolchain scan boundary");
        // The struct literal owns the three folders and returns the fixture.
        return DisposableFolder {
            path,
            home,
            xdg_runtime,
        };
    }

    /// The root of this disposable folder.
    pub fn path(&self) -> &Path {
        return &self.path;
    }

    /// The disposable `HOME` folder.
    pub fn home(&self) -> &Path {
        return &self.home;
    }

    /// The disposable `XDG_RUNTIME_DIR` folder.
    pub fn xdg_runtime(&self) -> &Path {
        return &self.xdg_runtime;
    }

    /// What:
    /// Makes a folder below this fixture's root and answers its path.
    /// Why:
    /// A fixture needs folders for `bin`,
    /// `toolchains`,
    /// working folders and virtual environments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dir(relative: string): string {
    ///   const folder = join(this.path, relative);
    ///   mkdirSync(folder, { recursive: true });
    ///   return folder;
    /// }
    /// ```
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `join` adds the relative folder pieces below this fixture.
        let folder: PathBuf = self.path.join(relative);
        // `fs::create_dir_all` makes every missing folder.
        fs::create_dir_all(&folder).expect("make fixture folder");
        return folder;
    }

    /// What:
    /// Writes a file at a path relative to this fixture and makes its parents.
    /// Why:
    /// Tests write settings,
    /// toolchain files,
    /// manual pages and `pyvenv.cfg` with stated contents.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function write(relative: string, contents: string): string {
    ///   const file = join(this.path, relative);
    ///   mkdirSync(dirname(file), { recursive: true });
    ///   writeFileSync(file, contents);
    ///   return file;
    /// }
    /// ```
    pub fn write(
        &self,
        relative: &str,
        contents: &str,
    ) -> PathBuf {
        // The full path is this fixture joined with the relative name.
        let file_path: PathBuf = self.path.join(relative);
        // What:
        // `if let Some(parent) = file_path.parent()` borrows the holding folder when there is one.
        // Why:
        // The parent folders may not exist yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (dirname(file) !== '') mkdirSync(dirname(file), { recursive: true });
        // ```
        if let Some(parent_folder) = file_path.parent() {
            fs::create_dir_all(parent_folder).expect("make fixture file parent");
        }
        // What:
        // `fs::write` writes the borrowed text as the file's whole contents.
        // Why:
        // The fixture file holds exactly the stated text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(file, contents);
        // ```
        fs::write(&file_path, contents).expect("write fixture file");
        return file_path;
    }

    /// What:
    /// Writes an executable stand-in program at a path relative to this fixture.
    /// Why:
    /// The readers look for executable files on `PATH` and in explicit folders,
    /// and the stand-ins must carry a shell interpreter and execute bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeProgram(relative: string, body: string): string {
    ///   const file = this.write(relative, '#!/bin/sh\n' + body);
    ///   chmodSync(file, 0o755);
    ///   return file;
    /// }
    /// ```
    pub fn write_program(
        &self,
        relative: &str,
        body: &str,
    ) -> PathBuf {
        // What:
        // `format!("#!/bin/sh\n{body}")` prepends the interpreter line to the script body.
        // Why:
        // The kernel starts `/bin/sh` by absolute path, so the script needs no `PATH`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = '#!/bin/sh\n' + body;
        // ```
        let script_text: String = format!("#!/bin/sh\n{body}");
        // The fixture writes and returns the script path.
        let program_path: PathBuf = self.write(relative, &script_text);
        // `make_executable` adds the execute bits the lookup requires.
        make_executable(&program_path);
        return program_path;
    }

    /// What:
    /// Builds an environment snapshot whose `PATH` is one folder of this fixture.
    /// Why:
    /// A test's stand-in programs must be found through the snapshot,
    /// never through this machine's real `PATH`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function machine(bin: string, extra: [string, string][]): MachineThePromptRunsOn {
    ///   return machineIn(this.path, [['PATH', bin], ...extra]);
    /// }
    /// ```
    pub fn machine_with_path(
        &self,
        bin_folder: &Path,
        extra_variables: &[(&str, &str)],
    ) -> MachineThePromptRunsOn {
        // What:
        // `.to_str().expect(...)` borrows the fixture path as UTF-8 text for the variable map.
        // Why:
        // The machine snapshot stores variables as operating-system text,
        // and fixture paths made under the package folder are UTF-8.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathValue = binFolder;
        // ```
        let path_value: &str = bin_folder.to_str().expect("fixture path is UTF-8");
        // What:
        // `vec!` builds a growable list from the path pair and the extra pairs.
        // Why:
        // The machine builder takes one list of variables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const variables = [['PATH', pathValue], ...extraVariables];
        // ```
        let mut variables: Vec<(&str, &str)> = vec![("PATH", path_value)];
        variables.extend_from_slice(extra_variables);
        return machine_in(&self.path, &variables);
    }
}

impl Drop for DisposableFolder {
    /// Removes the fixture folder when the test ends,
    /// including on a failed assertion.
    fn drop(&mut self) {
        // What:
        // `fs::remove_dir_all` removes the tree; `.ok()` keeps a cleanup failure from panicking.
        // Why:
        // Cleanup must not panic while another failure is unwinding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rmSync(this.path, { recursive: true, force: true });
        // ```
        fs::remove_dir_all(&self.path).ok();
    }
}

/// Makes a named disposable folder under the package's build folder.
pub fn scratch(name: &str) -> DisposableFolder {
    return DisposableFolder::new(name);
}

/// What:
/// Makes an environment snapshot with a file-tree root and the given variables.
/// Why:
/// Every reader takes an owned snapshot so tests never change this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineIn(root: string, variables: [string, string][]): MachineThePromptRunsOn {
///   return { root, environment: new Map(variables) };
/// }
/// ```
pub fn machine_in(
    root: &Path,
    variables: &[(&str, &str)],
) -> MachineThePromptRunsOn {
    // What:
    // `BTreeMap::new()` makes an empty sorted map.
    // Why:
    // The struct literal below fills it from the test's pairs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map();
    // ```
    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::new();
    // What:
    // `for (name, value) in variables` walks the borrowed array of borrowed pairs.
    // Why:
    // Each pair becomes one variable in the snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of variables) environment.set(name, value);
    // ```
    for (name, value) in variables {
        // What:
        // `OsString::from(*name)` owns a copy of the borrowed variable name.
        // Why:
        // The map owns its keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set(name, value);
        // ```
        environment.insert(OsString::from(*name), OsString::from(*value));
    }
    // The struct literal returns the snapshot with the borrowed root copied into an owned path.
    return MachineThePromptRunsOn {
        root: root.to_path_buf(),
        environment,
    };
}

/// What:
/// Marks an existing file executable with the usual `0755` bits.
/// Why:
/// The readers check for at least one execute bit before starting a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeExecutable(path: string): void {
///   chmodSync(path, 0o755);
/// }
/// ```
pub fn make_executable(path: &Path) {
    // What:
    // `fs::Permissions::from_mode(EXECUTABLE_PERMISSIONS)` builds the permission value.
    // Why:
    // `fs::set_permissions` applies it to the stand-in program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o755);
    // ```
    fs::set_permissions(path, fs::Permissions::from_mode(EXECUTABLE_PERMISSIONS))
        .expect("make stand-in executable");
}

/// What:
/// Writes a file at an absolute path,
/// making its parent folders first.
/// Why:
/// Fixtures write files below folders they made separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFile(path: string, contents: string): void {
///   mkdirSync(dirname(path), { recursive: true });
///   writeFileSync(path, contents);
/// }
/// ```
pub fn write_file(
    path: &Path,
    contents: &str,
) {
    // `if let Some(parent)` borrows the parent folder when there is one.
    if let Some(parent_folder) = path.parent() {
        // `create_dir_all` makes the folder and its missing parents.
        fs::create_dir_all(parent_folder).expect("make file parent");
    }
    // `fs::write` writes the whole content.
    fs::write(path, contents).expect("write fixture file");
}

/// What:
/// Writes an executable stand-in program at an absolute path.
/// Why:
/// A stand-in for `$JAVA_HOME/bin/java` or a toolchain compiler lives outside a relative fixture helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProgram(path: string, body: string): void {
///   writeFile(path, '#!/bin/sh\n' + body);
///   chmodSync(path, 0o755);
/// }
/// ```
pub fn write_program(
    path: &Path,
    body: &str,
) {
    // `format!` adds the interpreter line to the body.
    let script_text: String = format!("#!/bin/sh\n{body}");
    // `write_file` writes the script text.
    write_file(path, &script_text);
    // `make_executable` adds execute bits.
    make_executable(path);
}

/// What:
/// Quotes one text as a single shell word.
/// Why:
/// Stand-in scripts embed fixture paths,
/// and a path may hold characters a shell would split or expand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child_process with an argument array needs no quoting.
/// ```
pub fn shell_quote(text: &str) -> String {
    // What:
    // `.replace('\'', "'\\''")` closes the quote, writes an escaped quote and reopens it.
    // Why:
    // A single-quoted shell word is literal except for the single quote itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const escaped = text.replaceAll("'", "'\\''");
    // return `'${escaped}'`;
    // ```
    let escaped: String = text.replace('\'', "'\\''");
    return format!("'{escaped}'");
}

/// What:
/// Waits for a file to appear,
/// polling with small pauses until a deadline.
/// Why:
/// A test that ends a slow child must know the child has started and written early output;
/// the condition is the file and the wait is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForFile(path: string, deadlineMs: number): boolean {
///   const end = Date.now() + deadlineMs;
///   while (Date.now() < end) {
///     if (existsSync(path)) return true;
///     sleepSync(5);
///   }
///   return existsSync(path);
/// }
/// ```
pub fn wait_for_file(
    path: &Path,
    deadline: Duration,
) -> bool {
    // What:
    // `Instant::now()` records the wait's start, and `deadline` is how long it may last.
    // Why:
    // The loop stops at the deadline instead of waiting forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedAt: number = Date.now();
    // ```
    let started_at: Instant = Instant::now();
    // What:
    // `loop` repeats until the file exists or the deadline passes.
    // Why:
    // A file appears through another process's write, so its arrival is observed by polling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        if path.is_file() {
            return true;
        }
        if started_at.elapsed() >= deadline {
            return path.is_file();
        }
        // What:
        // `thread::sleep` pauses this test thread for a short fixed step between looks.
        // Why:
        // Polling without any pause would spin the processor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sleepSync(5);
        // ```
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
/// Waits for a value sent from another thread,
/// failing the test at the deadline.
/// Why:
/// A failing reader must not hang the test;
/// the deadline turns a hang into a test failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awaitAnswer<T>(promise: Promise<T>, deadlineMs: number): Promise<T> { ... }
/// ```
pub fn wait_for_answer<Answer>(
    receiver: &Receiver<Answer>,
    deadline: Duration,
) -> Answer {
    // What:
    // `receiver.recv_timeout(deadline)` waits for one sent value or returns a timeout error.
    // `match` extracts the value and panics with a message on timeout or disconnect.
    // Why:
    // The test fails at the deadline with what it waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await Promise.race([promise, timeout(deadlineMs)]);
    // ```
    return match receiver.recv_timeout(deadline) {
        Ok(answer) => answer,
        Err(error) => panic!("no answer from the reader within the deadline: {error}"),
    };
}

/// What:
/// Reads a text file for a test's expected value.
/// Why:
/// Some tests check a stand-in's log of the environment a child ran with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFile(path: string): string { return readFileSync(path, 'utf8'); }
/// ```
pub fn read_file(path: &Path) -> String {
    // What:
    // `fs::read_to_string` reads UTF-8 text; `.expect(...)` fails the test on a read error.
    // Why:
    // The test compares the captured text with the expected text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readFileSync(path, 'utf8');
    // ```
    return fs::read_to_string(path).expect("read fixture file");
}

/// A small helper that keeps `channel` imported for tests that send answers.
pub fn answer_channel<Answer>() -> (std::sync::mpsc::Sender<Answer>, Receiver<Answer>) {
    return channel();
}

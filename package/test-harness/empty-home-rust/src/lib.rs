//! What:
//!  Gives a Rust test process an empty home,
//!  its own XDG folders and its own temporary folder before its tests start,
//!  and removes them when the process ends.
//! Why:
//!  A forgetful test must not write into the home of the person running it,
//!  and a test that needs something real names it
//!  (`doc/decision/every-test-gets-an-empty-home-by-default.md`).
//!  A test binary takes it in with `use monochromatic_empty_home as _;`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import 'monochromatic-empty-home'; // the one line a test file adds
//! ```

/// Import the live environment every test process and its children read.
/// What:
///  `std::env` reads and writes environment variables and finds the real home and temporary folder.
///  Its siblings are `std::process::Command::env` (one started program's environment) and
///  `std::process::Command::env_clear` (an empty environment for one child).
/// Why:
///  The crate gives this whole process a fresh environment before main,
///  and reads the inherited values it must keep or replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env holds the environment.
/// ```
use std::env;

/// Import the file system calls that create and remove the fresh folders.
/// What:
///  `std::fs` creates the folders,
///  sets their private mode and removes the whole fresh tree at exit.
///  Its siblings are `std::path` (names a path without touching disk),
///  and `std::io` (errors and streams,
///  which these calls answer).
/// Why:
///  The fresh home and its folders are real directories a test writes into,
///  and the process removes that tree when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the error kind checked when a fresh folder name already exists.
/// What:
///  `ErrorKind::AlreadyExists` is the operating system's answer for a folder name another kill left behind.
///  Its siblings are the other `ErrorKind` values,
/// such as `NotFound` and `PermissionDenied`.
/// Why:
///  A killed test process leaves its folder,
///  so a later process with the same number must try another name instead of refusing to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.code === 'EEXIST'
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///  `Path` borrows a file-system path and `PathBuf` owns one.
///  Their siblings are `&str` (plain text without path operations) and `OsString` (owned text that need not be UTF-8).
/// Why:
///  Every fresh folder is handed around as an owned `PathBuf`,
///  while functions that only read one take a borrowed `Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string; // borrowed
/// // type PathBuf = string; // owned
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the once-only cell that keeps the fresh folder for the exit hook.
/// What:
///  `OnceLock` stores one value before main and lets the exit hook read it later.
///  Its siblings are `Mutex` (locks between threads) and `LazyLock` (runs an initialiser once on first read).
/// Why:
///  The constructor runs before main on one thread and stores the folder,
///  then the exit callback reads the same folder after main returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // let freshRoot: string | undefined;
/// ```
use std::sync::OnceLock;

/// Import the time span between removal retries.
/// What:
///  `Duration` is a span of time with its unit in the type.
///  Its sibling is a bare number,
/// whose unit the reader has to remember.
/// Why:
///  The exit hook waits a short span between tries when a late writer still fills the fresh folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const retryDelayMs = 100;
/// ```
use std::time::Duration;

/// Import the Unix permission bits used to make each fresh folder private.
/// What:
///  `PermissionsExt` adds `from_mode(0o700)` to `std::fs::Permissions` on Unix,
///  which `std::fs::Permissions::readonly` alone cannot give on its own.
///  Its sibling is the cross-platform `set_readonly`,
/// which cannot express an owner-only mode.
/// Why:
///  Programs that keep sockets in `XDG_RUNTIME_DIR` expect a folder only its account can reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.chmodSync(path, 0o700);
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
///  The name of the variable that marks an already isolated process and holds its real home.
///  Its sibling would be two variables,
///  a flag and a path;
///  one variable keeps the child's environment smaller and the two facts cannot drift apart.
/// Why:
///  A child a test starts inherits this variable,
///  so it makes no second home and `real_home_path` still names the real home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUARD_VARIABLE = 'MONOCHROMATIC_REAL_HOME';
/// ```
const GUARD_VARIABLE: &str = "MONOCHROMATIC_REAL_HOME";

/// What:
///  The longest Unix socket path in bytes,
///  measured from the `sun_path` field of a Unix socket address (108 bytes including its terminating zero).
///  Its sibling is the 128-byte BSD limit,
///  which Linux does not use.
/// Why:
///  A test may bind a socket inside `XDG_RUNTIME_DIR`,
///  so the fresh runtime folder must leave room for the socket's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_PATH_LIMIT = 107;
/// ```
const SOCKET_PATH_LIMIT: usize = 107;

/// What:
///  How many bytes a socket file name inside the runtime folder may take.
///  Its sibling is a long name bound,
///  which would send every fresh folder to the system temporary folder.
/// Why:
///  The fresh runtime folder leaves room for a socket name as long as `socket` under `SOCKET_PATH_LIMIT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_NAME_ROOM = 6;
/// ```
const SOCKET_NAME_ROOM: usize = 6;

/// What:
///  Each variable that leads to the session of the person,
///  and the variable that keeps its real value for this process and its children.
///  Their sibling is one record of both,
///  which would need a separator no path can hold.
/// Why:
///  A test that asks the service manager of the session gets both back with `reach_the_real_session`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SESSION_VARIABLES = [['XDG_RUNTIME_DIR', 'MONOCHROMATIC_REAL_RUNTIME_DIR'], ['DBUS_SESSION_BUS_ADDRESS', 'MONOCHROMATIC_REAL_SESSION_BUS']];
/// ```
const SESSION_VARIABLES: [(&str, &str); 2] = [
    ("XDG_RUNTIME_DIR", "MONOCHROMATIC_REAL_RUNTIME_DIR"),
    ("DBUS_SESSION_BUS_ADDRESS", "MONOCHROMATIC_REAL_SESSION_BUS"),
];

/// What:
///  The digits of the short base used for the fresh root's name:
///  digits,
///  lowercase letters and uppercase letters.
///  Its sibling is the decimal base,
///  whose seven digits take more socket-path bytes.
/// Why:
///  A process number in this base takes at most four characters,
///  keeping the fresh path short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_NAME_DIGITS = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ';
/// ```
const SHORT_NAME_DIGITS: &[u8; 62] =
    b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// What:
///  The name of the fresh runtime folder inside the fresh root.
///  Its siblings are the longer `run` and `runtime`,
///  which cost socket-path bytes.
/// Why:
///  One letter leaves the most room for the socket path under the 107-byte limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNTIME_FOLDER_NAME = 'r';
/// ```
const RUNTIME_FOLDER_NAME: &str = "r";

/// What:
///  How many folder-name attempts are made when a killed process left one with this process number.
///  Its sibling is one attempt,
///  which would refuse to start after a kill and number reuse.
/// Why:
///  A fresh folder name must not collide with a folder a killed process left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOT_NAME_ATTEMPTS = 10;
/// ```
const ROOT_NAME_ATTEMPTS: u32 = 10;

/// What:
///  How many times the exit hook tries to remove a fresh folder a late writer still fills.
///  Its sibling is one try,
///  which can leave the folder behind when a child writes at the same moment.
/// Why:
///  A test may start a child that writes its last file as the test process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMOVAL_RETRIES = 10;
/// ```
const REMOVAL_RETRIES: usize = 10;

/// What:
///  How long the exit hook waits between removal tries.
/// Why:
///  A short wait gives a late writer time to stop writing before the next try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMOVAL_RETRY_DELAY_MS = 100;
/// ```
const REMOVAL_RETRY_DELAY: Duration = Duration::from_millis(100);

/// What:
///  The private mode of the fresh root and each of its folders:
///  only the test account may enter them.
///  Its siblings are `0o750` (the group may enter) and `0o755` (everyone may enter).
/// Why:
///  A runtime folder holding sockets and a home holding private state must not be readable by other accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FOLDER_MODE = 0o700;
/// ```
const PRIVATE_FOLDER_MODE: u32 = 0o700;

/// What:
///  The fresh folder names created inside the fresh root.
///  The siblings are one folder for every variable,
///  which would make `HOME` and `USERPROFILE` differ,
///  and putting the folders outside the root,
///  which would not share one cleanup.
/// Why:
///  Each folder named by an environment variable exists empty under the one root the exit hook removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FRESH_FOLDER_NAMES = ['home', 'cache', 'config', 'data', RUNTIME_FOLDER_NAME, 'state', 'tmp'];
/// ```
const FRESH_FOLDER_NAMES: [&str; 7] = [
    "home",
    "cache",
    "config",
    "data",
    RUNTIME_FOLDER_NAME,
    "state",
    "tmp",
];

/// What:
///  Each environment variable the fresh process gets,
///  paired with the folder under the fresh root it names.
///  Its sibling is a list of only the variable names,
///  whose folder each caller would have to remember.
/// Why:
///  One table drives both the folder creation check and the environment assignment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FRESH_VARIABLES = [['HOME', 'home'], ['TMPDIR', 'tmp'], ...];
/// ```
const FRESH_VARIABLES: [(&str, &str); 10] = [
    ("HOME", "home"),
    ("USERPROFILE", "home"),
    ("XDG_CACHE_HOME", "cache"),
    ("XDG_CONFIG_HOME", "config"),
    ("XDG_DATA_HOME", "data"),
    ("XDG_RUNTIME_DIR", RUNTIME_FOLDER_NAME),
    ("XDG_STATE_HOME", "state"),
    ("TMPDIR", "tmp"),
    ("TMP", "tmp"),
    ("TEMP", "tmp"),
];

/// What:
///  The tool folders Cargo and rustup keep under the real home,
///  each paired with its variable name.
///  Its siblings are `CARGO_HOME` / `RUSTUP_HOME` left empty,
///  which would hide the real toolchain.
/// Why:
///  A test that starts Cargo or rustup still needs its real registry and toolchain folders,
///  even when those variables were unset before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_TOOL_VARIABLES = [['CARGO_HOME', '.cargo'], ['RUSTUP_HOME', '.rustup']];
/// ```
const REAL_TOOL_VARIABLES: [(&str, &str); 2] =
    [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")];

/// What:
///  On Windows,
///  the variables that name the account's program folders,
///  each paired with the folder under the fresh root it gets.
///  Their siblings are the XDG variables of `FRESH_VARIABLES`,
///  which Windows programs do not read.
/// Why:
///  A program under test keeps its settings and caches there on Windows,
///  so without these two it would still write into the real account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_VARIABLES = [['APPDATA', 'config'], ['LOCALAPPDATA', 'cache']];
/// ```
#[cfg(windows)]
const WINDOWS_VARIABLES: [(&str, &str); 2] = [("APPDATA", "config"), ("LOCALAPPDATA", "cache")];

/// What:
///  On Windows,
///  the folder inside the fresh home that Windows makes for every account.
///  Its sibling is a home with nothing in it,
///  which no Windows account has.
/// Why:
///  Windows answers where the documents of an account are only when that folder exists,
///  and PowerShell keeps its profile there.
///  In a home without it the question fails with "cannot find the file specified" (GitHub run 52987241503).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_DOCUMENTS_FOLDER = 'Documents';
/// ```
#[cfg(windows)]
const WINDOWS_DOCUMENTS_FOLDER: &str = "Documents";

/// What:
///  `GIT_PROGRAM_NAME` is the program name a test starts for a bare `git`.
///  Its sibling is the absolute path of an installed Git,
///  which would skip any wrapper on `PATH`.
/// Why:
///  The search path is walked by this name alone,
///  and a program called `git` in a folder of `PATH` is what a test finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_PROGRAM_NAME = 'git';
/// ```
const GIT_PROGRAM_NAME: &str = "git";

/// What:
///  `GIT_WRAPPER_NAME_PREFIX` is the start of the file name every installed copy and launcher of this repository's Git wrapper has.
///  Its sibling is the whole installed name,
///  which a version suffix or another launcher would not match.
/// Why:
///  A `git` whose links end at a file with this name is the wrapper and not the real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_WRAPPER_NAME_PREFIX = 'monochromatic-git-policy-cli';
/// ```
const GIT_WRAPPER_NAME_PREFIX: &str = "monochromatic-git-policy-cli";

/// What:
///  `REAL_GIT_FOLDER_NAME` is the folder under the fresh root that PATH finds first when the wrapper stood first on the old PATH.
///  Its sibling is a folder named after the Git program,
///  which would put `git` in a folder of its own name rather than in a bin folder.
/// Why:
///  The folder holds one link named `git` and disappears with the fresh root when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_GIT_FOLDER_NAME = 'bin';
/// ```
const REAL_GIT_FOLDER_NAME: &str = "bin";

/// What:
///  The exit status of a test process that could get no empty home.
///  Its siblings are 101 (a failed Rust test) and 1 (any failure),
///  which would not tell this end from those.
/// Why:
///  The process ends before its tests,
///  and whoever reads the status can tell that no test ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_EMPTY_HOME_STATUS = 97;
/// ```
pub const NO_EMPTY_HOME_STATUS: i32 = 97;

/// What:
///  The one fresh root this process created and the number of the process that made it,
///  kept for the exit hook.
/// Why:
///  The exit callback has no arguments and reads the path here to remove the tree.
///  A forked child inherits the callback,
///  and the number tells it that the tree is not its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let freshRoot: { owner: number; path: string } | undefined;
/// ```
static FRESH_ROOT: OnceLock<(u32, PathBuf)> = OnceLock::new();

/// What:
///  The `PATH` this process was started with,
///  kept for `real_search_path`.
///  Its sibling is a `PathBuf`,
///  which holds one folder instead of a list separated by colons.
/// Why:
///  The empty home puts the real Git first on `PATH`,
///  and a test about the wrapper asks for the value from before that change.
///  A `OnceLock` holds it because the constructor runs before `main` and reads it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const originalSearchPath: { value: string } = { value: '' };
/// ```
static ORIGINAL_SEARCH_PATH: OnceLock<std::ffi::OsString> = OnceLock::new();

// What:
//  `atexit` registers a function the C runtime calls when the process ends normally.
//  Its sibling is a Rust `Drop` value,
//  which does not run before main or after main returns.
// Why:
//  No Rust destructor owns the fresh folder,
//  so the C runtime's exit hook is what removes it after a passing or failing test.
//
// In TS you'd write (pseudocode):
// ```ts
// // process.once('exit', removeFreshFolder);
// ```
unsafe extern "C" {
    /// What:
    ///  Registers `callback` to run when the process ends through the C runtime.
    /// Why:
    ///  The fresh folder must go when main returns,
    ///  whether the tests passed or failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // process.once('exit', callback);
    /// ```
    fn atexit(callback: extern "C" fn()) -> i32;
}

/// What:
///  The Linux loader calls this function before `main`,
///  from the section where the loader keeps constructors.
///  Its sibling on macOS is `__DATA,__mod_init_func` and on Windows `.CRT$XCU`.
/// Why:
///  The fresh environment must exist before the first test or static initialiser reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an import side effect that runs before the test file's body
/// ```
#[cfg(target_os = "linux")]
#[used]
#[unsafe(link_section = ".init_array")]
static INITIALIZE_ENVIRONMENT: extern "C" fn() = isolate_environment;

/// What:
///  The macOS loader calls this function before `main`,
///  from the section where it keeps module initialisers.
/// Why:
///  macOS needs its own constructor section name for the same before-main start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the same import side effect on macOS
/// ```
#[cfg(target_os = "macos")]
#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static INITIALIZE_ENVIRONMENT: extern "C" fn() = isolate_environment;

/// What:
///  The Windows C runtime calls this function before `main`,
///  from the table where it keeps initialisers for this module.
/// Why:
///  Windows needs its own constructor section name for the same before-main start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the same import side effect on Windows
/// ```
#[cfg(target_os = "windows")]
#[used]
#[unsafe(link_section = ".CRT$XCU")]
static INITIALIZE_ENVIRONMENT: extern "C" fn() = isolate_environment;

/// What:
///  `fn is_zero_byte(byte: &u8) -> bool` tells whether one byte of the command line is the separator.
/// Why:
///  The Linux command line separates its arguments with zero bytes,
///  and `Bytes::split` takes this test as a named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZeroByte(byte: number): boolean { return byte === 0; }
/// ```
fn is_zero_byte(byte: &u8) -> bool {
    // What: `*byte == 0` compares the byte with the argument separator.
    // Why:  the split walks each argument between two zero bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return byte === 0;
    // ```
    return *byte == 0;
}

/// What:
///  `fn is_empty_os_string(value: std::ffi::OsString) -> bool` tells whether a variable's value is empty.
/// Why:
///  Cargo and rustup treat an unset or empty tool variable the same way,
///  and `Option::is_none_or` takes this test as a named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isEmptyOsString(value: string): boolean { return value === ''; }
/// ```
fn is_empty_os_string(value: std::ffi::OsString) -> bool {
    // What: `value.is_empty()` answers whether the text holds no bytes.
    // Why:  an empty variable name no real folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === '';
    // ```
    return value.is_empty();
}

/// What:
///  `fn is_non_empty_os_string(value: &std::ffi::OsString) -> bool` tells whether a value names something.
/// Why:
///  `real_home_path` drops an empty recorded real home,
///  and `Option::filter` takes this test as a named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNonEmptyOsString(value: string): boolean { return value !== ''; }
/// ```
fn is_non_empty_os_string(value: &std::ffi::OsString) -> bool {
    // What: `value.is_empty()` answers whether the text holds no bytes.
    // Why:  an empty recorded real home cannot name a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value !== '';
    // ```
    return !value.is_empty();
}

/// What:
///  `fn is_list_run() -> bool` tells whether the test binary was started to list its tests.
/// Why:
///  cargo-nextest asks every test binary for its list with `--list`,
///  and that question must make no fresh folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isListRun(): boolean { return process.argv.includes('--list'); }
/// ```
fn is_list_run() -> bool {
    // What:
    //  On Linux,
    //  read the process's own command line from `/proc`.
    //  Its sibling is `std::env::args_os`,
    //  whose own `.init_array` entry may not have run yet.
    // Why:
    //  The loader calls this crate's constructor before other constructors,
    //  so the Linux path reads the kernel's copy of the arguments directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const bytes = fs.readFileSync('/proc/self/cmdline');
    // ```
    #[cfg(target_os = "linux")]
    {
        // What: `/proc/self/cmdline` holds the arguments separated by zero bytes.
        // Why:  reading it needs no state Rust's runtime initialises in `main`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = fs.readFileSync('/proc/self/cmdline');
        // ```
        let Ok(bytes) = fs::read("/proc/self/cmdline") else {
            // What: `return false` answers that no `--list` argument was seen when the command line is unreadable.
            // Why:  making a fresh folder is the safer default for a test run whose arguments cannot be read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        };
        // What: `bytes.split(...)` walks each zero-terminated argument in the command line.
        // Why:  one of those arguments is the `--list` nextest asks with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const argument of bytes.toString().split('\0')) { ... }
        // ```
        for argument in bytes.split(is_zero_byte) {
            // What: `argument == b"--list"` compares the argument's bytes with the list switch.
            // Why:  a list question returns before the crate makes a folder or changes the environment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (argument === '--list') return true;
            // ```
            if argument == b"--list" {
                return true;
            }
        }
        // What: `return false` answers that the process was not started with `--list`.
        // Why:  the caller then gives this test process its fresh environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What:
    //  On other systems,
    //  read the arguments through the standard library.
    // Why:
    //  macOS and Windows provide the process arguments without the Linux `/proc` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // for (const argument of process.argv) { if (argument === '--list') return true; }
    // ```
    #[cfg(not(target_os = "linux"))]
    {
        // What: `std::env::args_os()` is the process's arguments, each one operating-system text.
        // Why:  the non-Linux standard libraries read them directly from the system.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const argument of process.argv) { ... }
        // ```
        for argument in env::args_os() {
            // What: `std::ffi::OsStr::new` borrows the literal `--list` as operating-system text.
            // Why:  comparing it with each argument needs the same text type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (argument === '--list') return true;
            // ```
            if argument == std::ffi::OsStr::new("--list") {
                return true;
            }
        }
        // What: `return false` answers that the process was not started with `--list`.
        // Why:  the caller then gives this test process its fresh environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
}

/// What:
///  `fn real_temporary_directory() -> PathBuf` answers the real temporary folder of this process.
/// Why:
///  It is the fresh folder's parent when Cargo's own test temporary folder is unknown at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realTemporaryDirectory(): string { return os.tmpdir(); }
/// ```
#[expect(
    clippy::disallowed_methods,
    reason = "this crate gives a test process the real temporary folder when Cargo's test temporary folder is unknown; no other folder answers for it"
)]
fn real_temporary_directory() -> PathBuf {
    // What: `env::temp_dir()` answers the operating system's temporary folder from the current environment.
    // Why:  this call runs before the environment's TMPDIR is replaced with the fresh folder's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return os.tmpdir();
    // ```
    return env::temp_dir();
}

/// What:
///  `fn runtime_folder_fits(root: &Path) -> bool` tells whether the runtime folder under `root` leaves room for a socket.
/// Why:
///  A socket bound inside `XDG_RUNTIME_DIR` must stay under the 107 bytes a Unix socket address holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeFolderFits(root: string): boolean {
///   return Buffer.byteLength(join(root, RUNTIME_FOLDER_NAME)) + 1 + SOCKET_NAME_ROOM <= SOCKET_PATH_LIMIT;
/// }
/// ```
fn runtime_folder_fits(root: &Path) -> bool {
    // What: `root.join(RUNTIME_FOLDER_NAME)` is the runtime folder this candidate root would give the process.
    // Why:  its byte length decides whether a socket path under it still fits the socket address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = join(root, RUNTIME_FOLDER_NAME);
    // ```
    let runtime_folder: PathBuf = root.join(RUNTIME_FOLDER_NAME);
    // What: `runtime_folder.as_os_str().len()` counts the bytes of the path's operating-system text.
    // Why:  the socket address limit counts bytes, not characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = Buffer.byteLength(runtime);
    // ```
    let runtime_length: usize = runtime_folder.as_os_str().len();
    // What: `runtime_length + 1 + SOCKET_NAME_ROOM <= SOCKET_PATH_LIMIT` leaves a slash and room for a socket name.
    // Why:  a socket named under this runtime folder then stays inside the 107-byte address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runtime_length + 1 + SOCKET_NAME_ROOM <= SOCKET_PATH_LIMIT;
    // ```
    return runtime_length + 1 + SOCKET_NAME_ROOM <= SOCKET_PATH_LIMIT;
}

/// What:
///  `fn fresh_parent(root_name: &str) -> PathBuf` picks where the fresh root is made.
/// Why:
///  It lies under Cargo's test temporary folder when that is known and still short enough for a socket,
///  and otherwise under the real temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshParent(rootName: string): string {
///   const fallback = realTemporaryDirectory();
///   const cargoTmp = process.env.CARGO_TARGET_TMPDIR;
///   if (cargoTmp && runtimeFolderFits(join(cargoTmp, rootName))) return cargoTmp;
///   return fallback;
/// }
/// ```
fn fresh_parent(root_name: &str) -> PathBuf {
    // What: `real_temporary_directory()` is the real temporary folder read before the environment is changed.
    // Why:  it is the fallback parent when Cargo's temporary folder is unknown or too long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = realTemporaryDirectory();
    // ```
    let fallback: PathBuf = real_temporary_directory();
    // What: `env::var_os("CARGO_TARGET_TMPDIR")` reads Cargo's or nextest's runtime test temporary folder.
    // Why:  when it is set, it names the folder Cargo puts tests' temporary files in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargoTmp = process.env.CARGO_TARGET_TMPDIR;
    // ```
    let cargo_temporary: Option<std::ffi::OsString> = env::var_os("CARGO_TARGET_TMPDIR");
    if let Some(value) = cargo_temporary {
        // What: `value.is_empty()` is true when the variable is set to an empty value.
        // Why:  an empty value names no folder and is treated as unknown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value === '') return fallback;
        // ```
        if !value.is_empty() {
            // What: `PathBuf::from(value)` owns the candidate parent path.
            // Why:  the candidate is checked as a path before it is handed back.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cargoParent = value;
            // ```
            let cargo_parent: PathBuf = PathBuf::from(value);
            // What: `cargo_parent.join(root_name)` is the fresh root that parent would hold.
            // Why:  the runtime folder under that root must leave socket-path room.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const candidateRoot = join(cargoParent, rootName);
            // ```
            let candidate_root: PathBuf = cargo_parent.join(root_name);
            if runtime_folder_fits(candidate_root.as_path()) {
                return cargo_parent;
            }
        }
    }
    // What: `return fallback` uses the real temporary folder when no Cargo path fits.
    // Why:  the fresh folder still lies in a real temporary folder with a short path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fallback;
    // ```
    return fallback;
}

/// What:
///  `fn make_private(path: &Path)` gives one fresh folder mode 0700 on Unix.
/// Why:
///  A fresh home,
///  runtime folder and temporary folder are for this account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivate(path: string): void { fs.chmodSync(path, 0o700); }
/// ```
#[cfg(unix)]
fn make_private(path: &Path) {
    // What: `PermissionsExt::from_mode(PRIVATE_FOLDER_MODE)` builds the owner-only permission bits.
    // Why:  `set_permissions` writes those bits on the fresh folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = 0o700;
    // ```
    let permissions: fs::Permissions = fs::Permissions::from_mode(PRIVATE_FOLDER_MODE);
    // What: `fs::set_permissions(path, permissions)` applies the owner-only mode to the folder.
    // Why:  the folder is private from the moment it exists,
    //  and a failure to set a mode on our own new folder is reported nowhere because the mode follows from the process's umask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(path, permissions);
    // ```
    let _set: std::io::Result<()> = fs::set_permissions(path, permissions);
}

/// What:
///  `fn make_private(_path: &Path)` does nothing on systems without Unix permission bits.
/// Why:
///  Windows and other non-Unix systems compile the same fresh-folder path,
///  and their temporary folders are private through the account's own profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivate(_path: string): void {}
/// ```
#[cfg(not(unix))]
fn make_private(_path: &Path) {}

/// What:
///  `fn make_fresh_root(parent: &Path, root_name: &str) -> Option<PathBuf>` creates the one fresh root folder.
/// Why:
///  The process needs one new folder that no earlier run or killed process left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFreshRoot(parent: string, rootName: string): string | undefined {
///   mkdirSync(parent, { recursive: true });
///   for (let attempt = 0; attempt < ROOT_NAME_ATTEMPTS; attempt++) {
///     const name = attempt === 0 ? rootName : `${rootName}-${attempt}`;
///     try { mkdirSync(join(parent, name)); return join(parent, name); } catch (e) { if (e.code !== 'EEXIST') return undefined; }
///   }
///   return undefined;
/// }
/// ```
fn make_fresh_root(
    parent: &Path,
    root_name: &str,
) -> Option<PathBuf> {
    // What: `fs::create_dir_all(parent)` makes the chosen parent and any missing folder above it.
    // Why:  Cargo's temporary folder may not exist yet when the test binary starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(parent, { recursive: true });
    // ```
    if fs::create_dir_all(parent).is_err() {
        // What: `return None` answers that the parent could not be made.
        // Why:  the caller then leaves the environment unchanged rather than naming a missing home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: `0..ROOT_NAME_ATTEMPTS` tries a short list of names for this process's fresh root.
    // Why:  a killed process with the same number may have left the first name behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let attempt = 0; attempt < ROOT_NAME_ATTEMPTS; attempt++) { ... }
    // ```
    for attempt in 0..ROOT_NAME_ATTEMPTS {
        // What: the first attempt uses `root_name`, later ones add a dash and the attempt number.
        // Why:  the first name is the shortest, and a later one avoids a name a kill left behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = attempt === 0 ? rootName : `${rootName}-${attempt}`;
        // ```
        let name: String = if attempt == 0 {
            String::from(root_name)
        } else {
            format!("{root_name}-{attempt}")
        };
        // What: `parent.join(&name)` is the candidate fresh root path.
        // Why:  the candidate is what the process's fresh home sits under.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(parent, name);
        // ```
        let root: PathBuf = parent.join(&name);
        // What: `fs::create_dir(root.as_path())` creates exactly one new folder and fails if it exists.
        // Why:  an existing folder might belong to a live or killed process and must not be reused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { fs.mkdirSync(root); return root; } catch (error) { ... }
        // ```
        match fs::create_dir(root.as_path()) {
            Ok(()) => {
                // What: `make_private(root.as_path())` marks the new root owner-only.
                // Why:  the fresh home and runtime folder must be private from the start.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // fs.chmodSync(root, 0o700);
                // ```
                make_private(root.as_path());
                // What: `return Some(root)` hands the new owned folder path to the caller.
                // Why:  the caller fills it with its folders and names it in the environment.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return root;
                // ```
                return Some(root);
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                // What: `continue` tries the next name when a killed process left this folder.
                // Why:  another attempt may still create a fresh folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                continue;
            }
            Err(_error) => {
                // What: `return None` answers that this name could not be created for another reason.
                // Why:  the caller leaves the environment unchanged instead of claiming a folder it lacks.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
        }
    }
    // What: `return None` answers that every attempted name exists already.
    // Why:  the caller leaves the environment unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  `fn make_fresh_folders(root: &Path) -> bool` creates the empty folders the environment variables name.
/// Why:
///  Each fresh variable must name an existing empty folder before the first test reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFreshFolders(root: string): boolean {
///   for (const name of FRESH_FOLDER_NAMES) {
///     const folder = join(root, name);
///     if (!mkdirSync(folder)) return false;
///     chmodSync(folder, 0o700);
///   }
///   return true;
/// }
/// ```
fn make_fresh_folders(root: &Path) -> bool {
    // What: `FRESH_FOLDER_NAMES` loops over each folder the fresh environment names.
    // Why:  every variable must point at one folder that already exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folderName of FRESH_FOLDER_NAMES) { ... }
    // ```
    for folder_name in FRESH_FOLDER_NAMES {
        // What: `root.join(folder_name)` is the folder inside the fresh root.
        // Why:  the folder sits under the one root the exit hook removes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = join(root, folderName);
        // ```
        let folder: PathBuf = root.join(folder_name);
        // What: `fs::create_dir(folder.as_path())` makes the empty folder.
        // Why:  a missing folder breaks a program that expects an existing home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!mkdirSync(folder)) return false;
        // ```
        if fs::create_dir(folder.as_path()).is_err() {
            return false;
        }
        // What: `make_private(folder.as_path())` marks this folder owner-only.
        // Why:  the fresh environment stays private to this account.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chmodSync(folder, 0o700);
        // ```
        make_private(folder.as_path());
    }
    // What: `root.join("home").join(WINDOWS_DOCUMENTS_FOLDER)` is the documents folder of the fresh home.
    // Why:  every Windows account has it, and Windows names it only when it exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mkdirSync(join(root, 'home', WINDOWS_DOCUMENTS_FOLDER))) return false;
    // ```
    #[cfg(windows)]
    if fs::create_dir(root.join("home").join(WINDOWS_DOCUMENTS_FOLDER)).is_err() {
        return false;
    }
    // What: `return true` answers that every folder exists and, but for that one, is empty.
    // Why:  the caller can now point the environment variables at them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///  `extern "C" fn remove_fresh_folder()` removes the fresh root when the process ends.
/// Why:
///  The folder must go after a passing or failing test,
///  and the C runtime's exit callback is the path that runs then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeFreshFolder(): void { ... }
/// ```
extern "C" fn remove_fresh_folder() {
    // What: `FRESH_ROOT.get()` reads the root this process made, or nothing when it made none.
    // Why:  `--list` and child processes make no root, and have nothing to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = freshRoot; if (!root) return;
    // ```
    let Some((owner, root)) = FRESH_ROOT.get() else {
        return;
    };
    // What: `std::process::id()` differs from the recorded owner in a child made by `fork`.
    // Why:  such a child runs this callback when it exits, while its parent still uses the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.pid !== owner) return;
    // ```
    if std::process::id() != *owner {
        return;
    }
    // What: `0..REMOVAL_RETRIES` retries a removal a late writer still races.
    // Why:  a child may write its last file as this process ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let attempt = 0; attempt < REMOVAL_RETRIES; attempt++) { ... }
    // ```
    for _attempt in 0..REMOVAL_RETRIES {
        // What: `fs::remove_dir_all(root.as_path())` removes the fresh root and everything under it.
        // Why:  the whole fresh tree is disposable when the process ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { fs.rmSync(root, { recursive: true, force: true }); return; } catch { ... }
        // ```
        match fs::remove_dir_all(root.as_path()) {
            Ok(()) => return,
            Err(error) if error.kind() == ErrorKind::NotFound => return,
            Err(_error) => {
                // What: `std::thread::sleep(REMOVAL_RETRY_DELAY)` waits a short span before another try.
                // Why:  a late writer may stop during that span.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // retry after a short delay
                // ```
                std::thread::sleep(REMOVAL_RETRY_DELAY);
            }
        }
    }
}

/// What:
///  `fn short_process_name(process_id: u32) -> String` writes a process number in the short base.
/// Why:
///  The fresh root's name must stay short enough for a socket path under `XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortProcessName(processId: number): string {
///   let value = processId; let text = '';
///   do { text = SHORT_NAME_DIGITS[value % SHORT_NAME_DIGITS.length] + text; value = Math.floor(value / SHORT_NAME_DIGITS.length); } while (value > 0);
///   return text;
/// }
/// ```
fn short_process_name(process_id: u32) -> String {
    // What: `SHORT_NAME_DIGITS.len()` is the base of the short name.
    // Why:  the base matches the digits table without writing a second number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const radix = SHORT_NAME_DIGITS.length;
    // ```
    let radix: u32 = u32::try_from(SHORT_NAME_DIGITS.len()).expect("the digits table fits a base");
    // What: `value` is the part of the process number not written yet.
    // Why:  each loop divides it by the base after taking one digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = processId;
    // ```
    let mut value: u32 = process_id;
    // What: `text` holds the digits written so far.
    // Why:  the function answers the name as one string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    // What: `loop` writes one digit per turn until the value is zero.
    // Why:  even process number zero has one digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // do { ... } while (value > 0);
    // ```
    loop {
        // What: `(value % radix) as usize` is the index of the next digit in the table.
        // Why:  the remainder chooses the digit for this place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digit = value % radix;
        // ```
        let digit: usize = usize::try_from(value % radix).expect("a remainder below the base fits");
        // What: `text.insert(0, ...)` puts the new digit before the digits already written.
        // Why:  the most significant digit comes first in the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text = SHORT_NAME_DIGITS[digit] + text;
        // ```
        let character: char = SHORT_NAME_DIGITS[digit] as char;
        text.insert(0, character);
        // What: `value /= radix` removes the digit just written.
        // Why:  the loop ends when no digit remains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value = Math.floor(value / radix);
        // ```
        value /= radix;
        if value == 0 {
            break;
        }
    }
    // What: `return text` answers the short name.
    // Why:  the caller joins it under the chosen parent as the fresh root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// What:
///  `fn real_git_behind_the_wrapper(search_path: &OsStr) -> Option<PathBuf>` looks along `search_path`
///  and answers the first `git` that is not this repository's Git wrapper,
///  but only when a wrapper stood before it.
///  Its sibling is the first `git` on `PATH` whatever its name,
///  which is the wrapper when the wrapper stands first.
/// Why:
///  The wrapper starts a commit service for the repository it is asked about,
///  and from an empty home that service outlives the test and installs every tool of the repository again (issue 7386).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realGitBehindTheWrapper(searchPath: string): string | undefined {
///   let sawWrapper = false;
///   for (const folder of searchPath.split(':')) {
///     const candidate = join(folder, 'git');
///     if (!existsSync(candidate)) continue;
///     if (basename(realpathSync(candidate)).startsWith('monochromatic-git-policy-cli')) { sawWrapper = true; continue; }
///     return sawWrapper ? candidate : undefined;
///   }
///   return undefined;
/// }
/// ```
#[cfg(unix)]
fn real_git_behind_the_wrapper(search_path: &std::ffi::OsStr) -> Option<PathBuf> {
    // What: `saw_wrapper` remembers whether a wrapper stood before the first other Git.
    // Why:  without a wrapper first there is nothing to repair and no folder is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sawWrapper = false;
    // ```
    let mut saw_wrapper: bool = false;
    // What: `env::split_paths(search_path)` walks each folder of the search path in its order.
    // Why:  the first `git` that is not the wrapper is the one PATH should find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of searchPath.split(':')) { ... }
    // ```
    for folder in env::split_paths(search_path) {
        // What: an empty folder names no place to look and is skipped.
        // Why:  an empty entry on PATH means the current folder and is not a program folder of the person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (folder === '') continue;
        // ```
        if folder.as_os_str().is_empty() {
            continue;
        }
        // What: `folder.join(GIT_PROGRAM_NAME)` is the `git` this folder would run.
        // Why:  the program PATH finds for a bare `git` sits in one of these folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(folder, 'git');
        // ```
        let candidate: PathBuf = folder.join(GIT_PROGRAM_NAME);
        // What: `candidate.exists()` is true when a file or a link to one stands at this path.
        // Why:  a folder without `git` is skipped and a dangling link names no program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!existsSync(candidate)) continue;
        // ```
        if !candidate.exists() {
            continue;
        }
        // What: `fs::canonicalize(candidate.as_path())` resolves every link and answers the real file's path.
        // Why:  the last name of that path is what says whether PATH finds the wrapper or the real Git.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = realpathSync(candidate);
        // ```
        let Ok(end) = fs::canonicalize(candidate.as_path()) else {
            // What: `return if saw_wrapper { Some(candidate) } else { None };` answers the candidate whose file cannot be resolved.
            // Why:  a `git` whose links cannot be read is taken as the first other Git, and PATH stays unchanged before a wrapper.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sawWrapper ? candidate : undefined;
            // ```
            return if saw_wrapper { Some(candidate) } else { None };
        };
        // What: `end.file_name().is_some_and(...)` answers whether the resolved file's name starts with the wrapper's name.
        // Why:  a link named `git` into a file called `monochromatic-git-policy-cli` is the wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isWrapper = basename(end).startsWith('monochromatic-git-policy-cli');
        // ```
        let is_wrapper: bool = end
            .file_name()
            .is_some_and(|name| return name.to_string_lossy().starts_with(GIT_WRAPPER_NAME_PREFIX));
        if is_wrapper {
            // What: `saw_wrapper = true` remembers that PATH finds the wrapper before this Git.
            // Why:  the first real Git behind a wrapper is the one that goes into the fresh folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sawWrapper = true;
            // ```
            saw_wrapper = true;
            continue;
        }
        // What: `return if saw_wrapper { Some(candidate) } else { None };` answers this Git when a wrapper stood before it.
        // Why:  when this Git already stands first on PATH, PATH stays exactly as it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sawWrapper ? candidate : undefined;
        // ```
        return if saw_wrapper { Some(candidate) } else { None };
    }
    // What: `return None` answers that no Git stands behind the wrapper on PATH.
    // Why:  PATH then stays as it is and commands still find the wrapper they found before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  On Windows `fn real_git_behind_the_wrapper(search_path: &OsStr) -> Option<PathBuf>` answers nothing.
///  Its sibling on Unix walks PATH and resolves links.
/// Why:
///  This repository installs its Git wrapper on Linux alone (`chromapm.plan.jsonc` names it with `"os": ["linux"]`),
///  so no `git.exe` on a Windows PATH is ours and PATH stays as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realGitBehindTheWrapper(searchPath: string): string | undefined { return undefined; }
/// ```
#[cfg(not(unix))]
fn real_git_behind_the_wrapper(_search_path: &std::ffi::OsStr) -> Option<PathBuf> {
    return None;
}

/// What:
///  `fn search_path_with_the_real_git(root: &Path, search_path: &OsStr) -> Option<OsString>`
///  makes a `bin` folder under `root` with a link named `git` to the real Git behind the wrapper,
///  and answers `search_path` with that folder in front.
///  Its sibling is `real_git_behind_the_wrapper`,
///  which only names the real Git and makes no folder.
/// Why:
///  A test started with the old PATH then finds the real Git first and never starts the wrapper's commit service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPathWithTheRealGit(root: string, searchPath: string): string | undefined {
///   const realGit = realGitBehindTheWrapper(searchPath);
///   if (realGit === undefined) return undefined;
///   const bin = join(root, 'bin');
///   mkdirSync(bin, { mode: 0o700 });
///   symlinkSync(realGit, join(bin, 'git'));
///   return `${bin}:${searchPath}`;
/// }
/// ```
#[cfg(unix)]
fn search_path_with_the_real_git(
    root: &Path,
    search_path: &std::ffi::OsStr,
) -> Option<std::ffi::OsString> {
    // What: `real_git_behind_the_wrapper(search_path)` names the first real Git behind the wrapper.
    // Why:  no folder is made when PATH finds no wrapper or no other Git behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realGit = realGitBehindTheWrapper(searchPath);
    // ```
    let Some(real_git) = real_git_behind_the_wrapper(search_path) else {
        return None;
    };
    // What: `root.join(REAL_GIT_FOLDER_NAME)` is the folder that will stand first on PATH.
    // Why:  it lies under the fresh root and is removed with it when the process ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(root, 'bin');
    // ```
    let bin: PathBuf = root.join(REAL_GIT_FOLDER_NAME);
    // What: `fs::create_dir(bin.as_path())` makes the one new folder that PATH will find first.
    // Why:  it holds only the one link named `git`, so no other program shadows PATH's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mkdirSync(bin)) return undefined;
    // ```
    if fs::create_dir(bin.as_path()).is_err() {
        return None;
    }
    // What: `make_private(bin.as_path())` marks the folder owner-only.
    // Why:  every fresh folder belongs to this test account alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(bin, 0o700);
    // ```
    make_private(bin.as_path());
    // What: `std::os::unix::fs::symlink(real_git.as_path(), bin.join(GIT_PROGRAM_NAME))` links `bin/git` to the real Git.
    // Why:  a bare `git` on the new PATH runs the real Git and not the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!symlinkSync(realGit, join(bin, 'git'))) return undefined;
    // ```
    if std::os::unix::fs::symlink(real_git.as_path(), bin.join(GIT_PROGRAM_NAME)).is_err() {
        return None;
    }
    // What: `bin.into_os_string()` gives the folder's text as the first value of the new PATH.
    // Why:  the new PATH is the folder followed by the search path from before the isolation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let withRealGit = bin;
    // ```
    let mut with_real_git: std::ffi::OsString = bin.into_os_string();
    // What: `.push(":")` adds the separator between two folders of PATH.
    // Why:  the fresh bin folder comes before every folder of the old PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withRealGit += ':';
    // ```
    with_real_git.push(":");
    // What: `.push(search_path)` appends the old search path unchanged.
    // Why:  every folder a test's programs need stays on PATH in its old order after the fresh bin folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withRealGit += searchPath;
    // ```
    with_real_git.push(search_path);
    // What: `return Some(with_real_git)` hands the new PATH to the constructor that sets it.
    // Why:  the process can then set PATH to it in its one pre-main turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withRealGit;
    // ```
    return Some(with_real_git);
}

/// What:
///  On Windows `fn search_path_with_the_real_git(root: &Path, search_path: &OsStr) -> Option<OsString>` answers nothing.
///  Its sibling on Unix makes the `bin` folder and its link.
/// Why:
///  No Windows `git.exe` is this repository's wrapper,
///  and a symbolic link there needs a privilege the test account does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPathWithTheRealGit(root: string, searchPath: string): string | undefined { return undefined; }
/// ```
#[cfg(not(unix))]
fn search_path_with_the_real_git(
    _root: &Path,
    _search_path: &std::ffi::OsStr,
) -> Option<std::ffi::OsString> {
    return None;
}

/// What:
///  `fn refuse_to_run_in_the_real_home(missing)` says what is missing and ends the process before its tests.
///  Its sibling is a plain `return`,
///  after which the tests would run with the real home.
/// Why:
///  A test that writes into the real home is what this crate exists to prevent,
///  so a process without an empty home runs no test at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseToRunInTheRealHome(missing: string): never { console.error(...); process.exit(97); }
/// ```
fn refuse_to_run_in_the_real_home(missing: &str) -> ! {
    eprintln!(
        "monochromatic-empty-home: {missing}, so this process ends before its tests instead of running them in the real home"
    );
    std::process::exit(NO_EMPTY_HOME_STATUS);
}

/// What:
///  `fn isolate_environment()` gives this process its fresh home,
///  XDG folders,
///  temporary folder and tool folders.
/// Why:
///  The constructor runs it before `main`,
///  so the first test sees the fresh environment without doing anything for it.
///  It is sound to run before `main` on one thread:
///  the loader starts constructors on the one thread that calls `main`,
///  and everything used here (the C library's environment calls,
///  the file system,
///  `OnceLock`,
///  `id`,
///  `format!` and the allocator) needs no state that `main` initialises.
///  Environment mutation is unsafe in edition 2024 because another thread could read the same variable at once;
///  no other thread exists yet,
///  and child processes return at the guard before mutating anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isolateEnvironment(): void { ... }
/// ```
extern "C" fn isolate_environment() {
    // What: `env::var_os(GUARD_VARIABLE)` is present when a parent test process already isolated this child.
    // Why:  a child, including this same test binary started again, inherits its test's home and makes none of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.MONOCHROMATIC_REAL_HOME !== undefined) return;
    // ```
    if env::var_os(GUARD_VARIABLE).is_some() {
        return;
    }
    // What: `is_list_run()` tells whether nextest is asking this binary for its test list.
    // Why:  the list question makes no folder and changes no environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isListRun()) return;
    // ```
    if is_list_run() {
        return;
    }
    // What: `env::home_dir()` answers the real home this process inherited before any isolation.
    // Why:  `CARGO_HOME` and `RUSTUP_HOME`, and `real_home_path`, need the real home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realHome = os.homedir();
    // ```
    let Some(real_home) = env::home_dir() else {
        refuse_to_run_in_the_real_home("this account has no home folder");
    };
    // What: `std::process::id()` is this process's number, unique among live processes.
    // Why:  the fresh root's short name keeps two processes' fresh folders apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processId = process.pid;
    // ```
    let process_id: u32 = std::process::id();
    // What: `short_process_name(process_id)` builds the short fresh root name.
    // Why:  the name leaves socket-path room under the runtime folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootName = shortProcessName(processId);
    // ```
    let root_name: String = short_process_name(process_id);
    // What: `fresh_parent(root_name.as_str())` picks Cargo's temporary folder or the real temporary folder.
    // Why:  the fresh root lies where tests' temporary files belong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = freshParent(rootName);
    // ```
    let parent: PathBuf = fresh_parent(root_name.as_str());
    // What: `make_fresh_root(parent, root_name)` creates the unique fresh root folder.
    // Why:  the environment variables need one folder that exists before the tests start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = makeFreshRoot(parent, rootName);
    // ```
    let Some(root) = make_fresh_root(parent.as_path(), root_name.as_str()) else {
        let missing: String = format!("no fresh folder could be made in {}", parent.display());
        refuse_to_run_in_the_real_home(missing.as_str());
    };
    if !make_fresh_folders(root.as_path()) {
        // What: `fs::remove_dir_all(root.as_path())` cleans up a root whose folders could not all be made.
        // Why:  no test should see a half-made fresh environment left behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.rmSync(root, { recursive: true, force: true }); throw new Error(...);
        // ```
        let _cleaned: std::io::Result<()> = fs::remove_dir_all(root.as_path());
        let missing: String = format!("the folders in {} could not all be made", root.display());
        refuse_to_run_in_the_real_home(missing.as_str());
    }
    if FRESH_ROOT.set((process_id, root.clone())).is_err() {
        // What: `fs::remove_dir_all(root.as_path())` cleans up when another constructor already recorded a root.
        // Why:  only one fresh root belongs to this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.rmSync(root, { recursive: true, force: true }); return;
        // ```
        let _cleaned: std::io::Result<()> = fs::remove_dir_all(root.as_path());
        return;
    }
    // What: `env::var_os("PATH")` reads the search path this process was started with.
    // Why:  the PATH that already finds the real Git first stays unchanged, and `real_search_path` gives this value back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPathAtStart = process.env.PATH ?? '';
    // ```
    let search_path_at_start: std::ffi::OsString = env::var_os("PATH").unwrap_or_default();
    // What: `search_path_with_the_real_git(root.as_path(), search_path_at_start.as_os_str())` builds the PATH with the real Git first when the wrapper stood first.
    // Why:  a bare `git` in a test then finds the real Git and never the wrapper whose commit service would outlive the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPathWithRealGit = searchPathWithTheRealGit(root, searchPathAtStart);
    // ```
    let search_path_with_real_git: Option<std::ffi::OsString> =
        search_path_with_the_real_git(root.as_path(), search_path_at_start.as_os_str());
    // What: `ORIGINAL_SEARCH_PATH.set(search_path_at_start)` records the old PATH once for `real_search_path`.
    // Why:  a test about the wrapper asks for the PATH of its start, which the fresh bin folder changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // originalSearchPath.value = searchPathAtStart;
    // ```
    let _recorded: Result<(), std::ffi::OsString> = ORIGINAL_SEARCH_PATH.set(search_path_at_start);
    // SAFETY: the loader calls this constructor on the process's one thread before main.
    // Another thread cannot read or write the environment concurrently, and `atexit` only records the callback.
    // The callback's root is already in `FRESH_ROOT` and nothing below panics.
    unsafe {
        // What: `atexit(remove_fresh_folder)` registers the exit hook that removes the fresh root.
        // Why:  the folder goes when the process ends, also after a failed test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.once('exit', removeFreshFolder);
        // ```
        let _registered: i32 = atexit(remove_fresh_folder);
        // What: `env::set_var(GUARD_VARIABLE, real_home)` marks children already isolated and keeps the real home path.
        // Why:  a child test binary inherits this and makes no second home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.env.MONOCHROMATIC_REAL_HOME = realHome;
        // ```
        env::set_var(GUARD_VARIABLE, real_home.as_os_str());
        // What: `SESSION_VARIABLES` loops over each session variable and the variable that keeps its real value.
        // Why:  the next steps take both away, and `reach_the_real_session` gives them back to a test that asks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, record] of SESSION_VARIABLES) if (process.env[name] !== undefined) process.env[record] = process.env[name];
        // ```
        for (variable, record) in SESSION_VARIABLES {
            if let Some(value) = env::var_os(variable) {
                env::set_var(record, value);
            }
        }
        // What: `FRESH_VARIABLES` loops over each fresh variable and its folder under the root.
        // Why:  HOME, USERPROFILE, each XDG folder and each temporary folder must name an empty folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, folder] of FRESH_VARIABLES) process.env[name] = join(root, folder);
        // ```
        for (variable, folder_name) in FRESH_VARIABLES {
            // What: `root.join(folder_name)` is the existing empty folder for this variable.
            // Why:  the variable must name a folder inside the fresh root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.env[variable] = join(root, folderName);
            // ```
            let folder: PathBuf = root.join(folder_name);
            env::set_var(variable, folder);
        }
        // What: `WINDOWS_VARIABLES` loops over the two program folders of a Windows account.
        // Why:  Windows programs keep their files there and read no XDG variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, folder] of WINDOWS_VARIABLES) process.env[name] = join(root, folder);
        // ```
        #[cfg(windows)]
        for (variable, folder_name) in WINDOWS_VARIABLES {
            env::set_var(variable, root.join(folder_name));
        }
        // What: `env::remove_var("DBUS_SESSION_BUS_ADDRESS")` removes the inherited session bus address.
        // Why:  a test must not reach the account's session bus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // delete process.env.DBUS_SESSION_BUS_ADDRESS;
        // ```
        env::remove_var("DBUS_SESSION_BUS_ADDRESS");
        // What: `REAL_TOOL_VARIABLES` loops over Cargo's and rustup's home variables.
        // Why:  a test that starts Cargo or rustup keeps the real tool folders, also when they were unset before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, folder] of REAL_TOOL_VARIABLES) {
        //   if (!process.env[name]) process.env[name] = join(realHome, folder);
        // }
        // ```
        for (variable, folder_name) in REAL_TOOL_VARIABLES {
            // What: `env::var_os(variable)` reads the variable's current value before deciding whether to fill it.
            // Why:  a value the environment already set, including one the user chose, stays unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const current = process.env[variable];
            // ```
            let current: Option<std::ffi::OsString> = env::var_os(variable);
            // What: `current.is_none_or(|value| value.is_empty())` is true when the variable is unset or empty.
            // Why:  Cargo and rustup read the real folder in either case.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (current === undefined || current === '') { ... }
            // ```
            if current.is_none_or(is_empty_os_string) {
                // What: `real_home.join(folder_name)` is `.cargo` or `.rustup` under the real home.
                // Why:  filling an unset tool variable keeps the real registry and toolchain reachable.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.env[variable] = join(realHome, folderName);
                // ```
                let real_folder: PathBuf = real_home.join(folder_name);
                env::set_var(variable, real_folder);
            }
        }
        // What: `search_path_with_real_git` is the old PATH with the fresh `bin` folder, holding the real Git, in front.
        // Why:  a test started with the wrapper first on PATH then runs the real Git instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (searchPathWithRealGit !== undefined) process.env.PATH = searchPathWithRealGit;
        // ```
        if let Some(search_path) = search_path_with_real_git {
            env::set_var("PATH", search_path);
        }
    }
}

/// What:
///  `pub fn reach_the_real_session()` gives this process the `XDG_RUNTIME_DIR` and the session bus it was started with.
///  Its sibling is a function that only names the folder,
///  which would not help a test whose own code reads the variables.
/// Why:
///  A test that asks the service manager of the session finds none in the empty runtime folder,
///  and a test that says so and is left out makes a run green that checked less.
///  Call it first in such a test,
///  before the test starts a thread.
///  A child process started after it inherits the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function reachTheRealSession(): void { for (const [name, record] of SESSION_VARIABLES) process.env[name] = process.env[record]; }
/// ```
pub fn reach_the_real_session() {
    // What: an absent guard variable says that nothing was isolated, as in a `--list` run.
    // Why:  the variables then still hold the real values, and no record of them exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.MONOCHROMATIC_REAL_HOME === undefined) return;
    // ```
    if env::var_os(GUARD_VARIABLE).is_none() {
        return;
    }
    for (variable, record) in SESSION_VARIABLES {
        // What: `env::var_os(record)` is the value from before the isolation, or nothing when there was none.
        // Why:  a session without a bus address must stay without one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recorded = process.env[record];
        // ```
        let recorded: Option<std::ffi::OsString> = env::var_os(record);
        // SAFETY: the caller is a test that has started no thread yet, and nextest runs each test in a process of its own.
        unsafe {
            match recorded {
                Some(value) => env::set_var(variable, value),
                None => env::remove_var(variable),
            }
        }
    }
}

/// What:
///  `pub fn real_search_path() -> OsString` answers the `PATH` this process was started with.
///  Its sibling is the current `PATH`,
///  which has the fresh `bin` folder with the real Git in front when the wrapper stood first.
/// Why:
///  A test about this repository's Git wrapper finds the wrapper only on the PATH of its start;
///  this gives that value back so the test can hand it to the programs it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function realSearchPath(): string { return originalSearchPath.value || (process.env.PATH ?? ''); }
/// ```
pub fn real_search_path() -> std::ffi::OsString {
    // What: `ORIGINAL_SEARCH_PATH.get()` answers the PATH recorded when this process was isolated.
    // Why:  a process that isolated no home, as in a `--list` run, keeps the PATH it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = originalSearchPath.value;
    // ```
    if let Some(recorded) = ORIGINAL_SEARCH_PATH.get() {
        // What: `recorded.clone()` copies the recorded value into the owned text this function returns.
        // Why:  the static keeps its copy and the caller may change or drop the value it gets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return recorded;
        // ```
        return recorded.clone();
    }
    // What: `env::var_os("PATH").unwrap_or_default()` answers the current PATH or empty text when there is none.
    // Why:  a process that was not isolated has no recorded value and answers what it holds now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env.PATH ?? '';
    // ```
    return env::var_os("PATH").unwrap_or_default();
}

/// What:
///  `pub fn real_home_path(relative: impl AsRef<Path>) -> PathBuf` names one path in the real home.
/// Why:
///  A test that needs something real in the account home names it with this one call
///  instead of reading the isolated `HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function realHomePath(relative: string): string { return join(realHome, relative); }
/// ```
pub fn real_home_path(relative: impl AsRef<Path>) -> PathBuf {
    // What: `env::var_os(GUARD_VARIABLE)` reads the real home this isolated process recorded before main.
    // Why:  the current `HOME` names the fresh folder, while the guard variable still names the real home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = process.env.MONOCHROMATIC_REAL_HOME;
    // ```
    let recorded: Option<std::ffi::OsString> = env::var_os(GUARD_VARIABLE);
    // What: `recorded.filter(|value| !value.is_empty())` keeps a real path and drops an empty value.
    // Why:  an empty guard value names no home and falls back to the standard lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonEmpty = recorded && recorded !== '' ? recorded : undefined;
    // ```
    let non_empty: Option<std::ffi::OsString> = recorded.filter(is_non_empty_os_string);
    // What: `non_empty.map(PathBuf::from)` turns the recorded path into an owned path.
    // Why:  the path is joined with the relative path the caller named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = nonEmpty ? nonEmpty : undefined;
    // ```
    let recorded_home: Option<PathBuf> = non_empty.map(PathBuf::from);
    // What: `recorded_home.or_else(env::home_dir)` picks the recorded real home or, outside isolation, the current one.
    // Why:  the function also works in a process that did not isolate itself, such as a `--list` run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = recordedHome ?? os.homedir();
    // ```
    let home: Option<PathBuf> = recorded_home.or_else(env::home_dir);
    // What: `.expect("real_home_path needs a home directory")` unwraps the home or panics with its reason.
    // Why:  a relative path in the real home cannot be named when no home exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!home) throw new Error('real_home_path needs a home directory');
    // ```
    let real_home: PathBuf = home.expect("real_home_path needs a home directory");
    // What: `real_home.join(relative)` puts the caller's relative path under the real home.
    // Why:  the caller gets the path it asked to name without the folder being copied or changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(realHome, relative);
    // ```
    return real_home.join(relative);
}

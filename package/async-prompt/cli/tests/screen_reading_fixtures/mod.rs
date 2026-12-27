#![allow(dead_code)]
//! What:
//! Shared fixtures for the screen-reading tests:
//! a disposable home,
//! folders and stand-in command,
//! throwaway Git repositories,
//! and a real shell in a pseudo-terminal whose bytes feed an `alacritty_terminal` terminal.
//! Why:
//! No test writes under `/tmp` or touches a real home,
//! every Git command runs with its own `HOME` and runtime folder,
//! and only reading an emulated screen shows what a person sees.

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

/// Stop the service while the test repository still names it.
/// A commit through the repository's Git policy wrapper starts a service that outlives the test,
/// and a service still running keeps a worktree from being removed.
#[path = "../finish_fixture_commit/mod.rs"]
mod finish_fixture_commit;

/// Import and re-export the shared screen session and snapshot.
/// What:
/// `ScreenSession` is one shell on a pseudo-terminal,
/// `ScreenSnapshot` one screen's rows and cursor,
/// `ShellToStart` the values needed to start it,
/// and `start_shell` the function that starts it.
/// Why:
/// Both screen test suites use the one package for starting a shell and reading its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShellToStart, startShell } from '@monochromatic-dev/reading-a-shells-screen';
/// export { ScreenSession, ScreenSnapshot } from '@monochromatic-dev/reading-a-shells-screen';
/// ```
pub use monochromatic_reading_a_shells_screen::{
    ScreenSession,
    ScreenSnapshot,
};
use monochromatic_reading_a_shells_screen::{
    ShellToStart,
    start_shell,
};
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
/// `fs` reads and writes fixture files,
/// sets modes and removes disposable folders.
/// Why:
/// Every fixture creates real configuration,
/// hook,
/// stand-in and marker files for the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the write trait.
/// What:
/// `Write` gives `write_all` on the held branch file's answer pipe.
/// Why:
/// The held reader's answer is written back to the worker when the test lets it go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a stream carries write().
/// ```
use std::io::Write;

/// Import the owned descriptor type.
/// What:
/// `OwnedFd` owns one operating system descriptor (sibling:
/// `BorrowedFd`,
/// which lends one without closing it).
/// Why:
/// Opening the branch file's named pipe for writing gives an owned descriptor while a reader waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: descriptors are plain numbers in Node.
/// ```
use std::os::fd::OwnedFd;

/// Import the Unix file permission and link functions.
/// What:
/// `PermissionsExt` adds numeric modes and `symlink` links one file to another.
/// Why:
/// The runtime folder is owner-only and the shell finds the built program in its own `bin` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers take borrowed folders and return owned paths for fixture files and hook files.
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
/// `Output` holds a finished command's streams and `Stdio` picks the child's streams.
/// Why:
/// Tests run plain `git` and start the built program to write a hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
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

/// Import the thread sleep function.
/// What:
/// `std::thread::sleep` pauses the calling thread for a span of time.
/// Why:
/// The wait for a reader of the branch file pauses between looks instead of spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise((resolve) => setTimeout(resolve, ms));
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
    SystemTime,
    UNIX_EPOCH,
};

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
/// The fixture's stand-in command must carry an execute bit so the worker can run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
const EXECUTABLE_MODE: u32 = 0o755;

/// What:
/// The number of screen rows every test terminal has.
/// `usize` is the row-count type the terminal constructor takes (siblings:
/// `u16`,
/// `u32`).
/// Why:
/// A tall screen keeps several prompts and command outputs visible at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCREEN_ROWS = 24;
/// ```
const SCREEN_ROWS: usize = 24;

/// What:
/// The folder under the package's build folder that holds disposable test folders.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// Scratch lives under the build folder,
/// never under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SCRATCH_FOLDER = 'screen-reading-test-scratch';
/// ```
const TEST_SCRATCH_FOLDER: &str = "screen-reading-test-scratch";

/// What:
/// The name of the working folder the fixture shell starts in.
/// `&str` is borrowed fixed text.
/// Why:
/// The prompt's folder segment shows this name,
/// so tests wait for it as the first hook prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORK_FOLDER_NAME = 'screen-work-folder';
/// ```
pub const WORK_FOLDER_NAME: &str = "screen-work-folder";

/// What:
/// The plain prompt bash shows before the fixture sources the hook.
/// `&str` is borrowed fixed text.
/// Why:
/// Tests wait for it before typing the source command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_PROMPT = 'BASE> ';
/// ```
pub const INITIAL_PROMPT: &str = "BASE> ";

/// What:
/// The visible text of the plain prompt with the trailing space trimmed.
/// `&str` is borrowed fixed text.
/// Why:
/// The terminal's row text drops trailing blank cells,
/// so tests wait for this part of the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_PROMPT_MARKER = 'BASE>';
/// ```
pub const INITIAL_PROMPT_MARKER: &str = "BASE>";

/// What:
/// The continuation prompt bash shows for an unfinished command.
/// `&str` is borrowed fixed text.
/// Why:
/// The hook appends its worker-ending step to this value and tests keep it known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTINUATION_PROMPT = 'CONT> ';
/// ```
pub const CONTINUATION_PROMPT: &str = "CONT> ";

/// What:
/// The program name of the stand-in command slow segments run.
/// `&str` is borrowed fixed text.
/// Why:
/// Tests name the same executable the fixture writes into its `bin` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_SEGMENT_PROGRAM = 'slow-segment-command';
/// ```
pub const SLOW_SEGMENT_PROGRAM: &str = "slow-segment-command";

/// What:
/// The stand-in command script copied into each fixture's `bin` folder.
/// `include_str!` copies the file into the test binary while it is built,
/// so the shell code lives in a `.sh` file an editor and `sh -n` can read.
/// Why:
/// Slow segment results must wait for the test's trigger and then print a chosen value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_SEGMENT_COMMAND = readFileSync(new URL('./slow_segment_command.sh', import.meta.url), 'utf8');
/// ```
const SLOW_SEGMENT_COMMAND: &str = include_str!("slow_segment_command.sh");

/// What:
/// The program name of the stand-in shell command that waits for a release file.
/// `&str` is borrowed fixed text.
/// Why:
/// The command-start screen test types this short command name at the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITING_COMMAND_PROGRAM = 'command-that-waits';
/// ```
pub const WAITING_COMMAND_PROGRAM: &str = "command-that-waits";

/// What:
/// The stand-in command script that writes a started marker and waits for release.
/// `include_str!` copies the file into the test binary while it is built.
/// Why:
/// The test needs a running command with no output,
/// kept in a `.sh` file an editor can check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITING_COMMAND = readFileSync(new URL('./command_that_waits_for_release.sh', import.meta.url), 'utf8');
/// ```
const WAITING_COMMAND: &str = include_str!("command_that_waits_for_release.sh");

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
/// `ShellOnScreen` names the shell the screen tests run:
/// bash,
/// zsh,
/// fish or PowerShell.
/// `enum` is a closed set of values (siblings:
/// a string name,
/// which accepts any word,
/// or a trait object,
/// which accepts any shell implementation).
/// Why:
/// The harness takes the shell as one input so later runs add shells without a second harness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShellOnScreen = 'bash' | 'zsh' | 'fish' | 'pwsh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShellOnScreen {
    /// The bash shell.
    Bash,
    /// The zsh shell.
    Zsh,
    /// The fish shell.
    Fish,
    /// PowerShell on Linux.
    Pwsh,
}

impl ShellOnScreen {
    /// What:
    /// Gives the shell's name as `async-prompt init` spells it.
    /// `&'static str` is borrowed text in the program's data (sibling:
    /// `String`,
    /// owned).
    /// Why:
    /// The fixture asks the built program for this shell's hook under the same name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(self: ShellOnScreen): string { return self; }
    /// ```
    pub fn name(self) -> &'static str {
        // `match` maps the enum variant to its fixed command-line word.
        return match self {
            ShellOnScreen::Bash => "bash",
            ShellOnScreen::Zsh => "zsh",
            ShellOnScreen::Fish => "fish",
            ShellOnScreen::Pwsh => "pwsh",
        };
    }

    /// What:
    /// Gives the file extension for the generated hook file.
    /// `&'static str` is borrowed fixed text (sibling:
    /// `String`,
    /// owned).
    /// Why:
    /// PowerShell dot-sources only a `.ps1` file,
    /// while a `.pwsh` file is handed to the OS file association instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hookFileExtension(self: ShellOnScreen): string { return self === 'bash' ? 'bash' : 'ps1'; }
    /// ```
    fn hook_file_extension(self) -> &'static str {
        // `match` picks the file extension each shell's dot-source accepts.
        return match self {
            ShellOnScreen::Bash => "bash",
            ShellOnScreen::Zsh => "zsh",
            ShellOnScreen::Fish => "fish",
            ShellOnScreen::Pwsh => "ps1",
        };
    }

    /// What:
    /// Gives the program to start for this shell.
    /// `PathBuf` owns the program path (sibling:
    /// `&Path`,
    /// borrowed) because PowerShell's path may come from the checkout's toolchain folder instead of `PATH`.
    /// Why:
    /// Each shell has a different executable,
    /// and the fixture must find `pwsh` where the repository's toolchain installs it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function program(self: ShellOnScreen): string { return self === 'bash' ? 'bash' : findPwsh(); }
    /// ```
    fn program(self) -> PathBuf {
        // `match` picks the program for each shell variant.
        return match self {
            ShellOnScreen::Bash => PathBuf::from("bash"),
            ShellOnScreen::Zsh => PathBuf::from("zsh"),
            ShellOnScreen::Fish => PathBuf::from("fish"),
            ShellOnScreen::Pwsh => find_pwsh(),
        };
    }

    /// What:
    /// Gives the arguments that start the shell interactive.
    /// `&'static [&'static str]` is a borrowed fixed list of borrowed fixed text
    /// (siblings:
    /// `Vec<&str>`,
    /// owned and growable;
    /// `[&str; N]`,
    /// fixed length).
    /// Why:
    /// Bash must skip user startup files while PowerShell loads the fixture profile that sources the generated hook.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function arguments(self: ShellOnScreen): string[] { return self === 'bash' ? ['--norc', '--noprofile', '-i'] : ['-NoLogo']; }
    /// ```
    fn arguments(self) -> &'static [&'static str] {
        // `match` picks the startup arguments for each shell variant.
        return match self {
            ShellOnScreen::Bash => &["--norc", "--noprofile", "-i"],
            // `-d` skips global start files and `-i` starts an interactive zsh.
            ShellOnScreen::Zsh => &["-d", "-i"],
            ShellOnScreen::Fish => &["--interactive"],
            ShellOnScreen::Pwsh => &["-NoLogo"],
        };
    }

    /// What:
    /// Builds the command line that loads the generated hook file into this shell.
    /// `hook_file` is borrowed;
    /// `String` is the owned command line the test types.
    /// Why:
    /// A shell started without the hook's profile still needs its own source syntax.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sourceHookCommand(self: ShellOnScreen, hookFile: string): string { return `. '${hookFile}'`; }
    /// ```
    pub fn source_hook_command(
        self,
        hook_file: &Path,
    ) -> String {
        // `match` picks the source syntax for each shell variant.
        return match self {
            // Bash sources a file with `.` and receives the quoted path as one word.
            ShellOnScreen::Bash => format!(". {}", quote_path(hook_file)),
            // Zsh sources a file with `.` and receives the quoted path as one word too.
            ShellOnScreen::Zsh => format!(". {}", quote_path(hook_file)),
            // Fish sources a file with `source` and receives the quoted path as one word.
            ShellOnScreen::Fish => format!("source {}", quote_path(hook_file)),
            // PowerShell sources a file with `.` and doubles any single quote in the path.
            ShellOnScreen::Pwsh => format!(". {}", quote_pwsh_path(hook_file)),
        };
    }
}

/// What:
/// Wraps one path in single quotes for a shell command line.
/// `Path` is borrowed;
/// `String` is the owned quoted text (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// The hook path must reach bash as one argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotePath(path: string): string { return `'${path}'`; }
/// ```
pub fn quote_path(path: &Path) -> String {
    // `format!` puts single quotes around the borrowed path's displayed text.
    return format!("'{}'", path.display());
}

/// What:
/// Finds an installed `before-enter` program for a test that loads its zsh hook beside ours.
/// `Option<PathBuf>` is the program path or nothing when it is not installed.
/// Why:
/// The question screen test runs the real `before-enter` hook and its hold question beside ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeEnterBinary(): string | undefined {
///   for (const dir of process.env.PATH!.split(':')) {
///     if (existsSync(join(dir, 'before-enter'))) return join(dir, 'before-enter');
///   }
///   return undefined;
/// }
/// ```
pub fn before_enter_binary() -> Option<PathBuf> {
    // `std::env::var_os("PATH")` reads the search path, or `None` when unset.
    let path_value: OsString = std::env::var_os("PATH")?;
    // `std::env::split_paths` visits each folder in the search path.
    for directory in std::env::split_paths(&path_value) {
        // `directory.join("before-enter")` is the candidate in that folder.
        let candidate: PathBuf = directory.join("before-enter");
        // `fs::metadata(&candidate)` asks whether a file exists there.
        if let Ok(metadata) = fs::metadata(&candidate) {
            // A regular file with an execute bit is the program we need.
            if metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0 {
                return Some(candidate);
            }
        }
    }
    // The sibling package's release binary is tried when PATH has none.
    let sibling: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("before-enter")
        .join("cli")
        .join("target")
        .join("release")
        .join("before-enter");
    // `sibling.exists()` reports whether that built binary is present.
    if sibling.exists() {
        return Some(sibling);
    }
    return None;
}

/// What:
/// Wraps one path in single quotes for a PowerShell command line.
/// `Path` is borrowed;
/// `String` is the owned quoted text.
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
/// Finds an installed `pwsh` program:
/// on `PATH` first,
/// then in this checkout's `.cache/chromapm-bin` folder,
/// or fails with the install step.
/// `PathBuf` owns the program path (sibling:
/// `&Path`,
/// borrowed).
/// Why:
/// PowerShell screen tests run a real PowerShell and must fail rather than pass when none is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findPwsh(): string {
///   for (const folder of [...pathFolders, checkoutFolder]) {
///     if (isExecutable(join(folder, 'pwsh'))) return join(folder, 'pwsh');
///   }
///   throw new Error('pwsh is not installed');
/// }
/// ```
fn find_pwsh() -> PathBuf {
    // `folders` lists where to look: every `PATH` folder, then the checkout's toolchain folder.
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(path_value) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&path_value));
    }
    // `CARGO_MANIFEST_DIR` is `package/async-prompt/cli`; three folders up is the checkout root.
    if let Some(checkout_root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3) {
        folders.push(checkout_root.join(".cache").join("chromapm-bin"));
    }
    for directory in folders {
        // `candidate` is this folder's `pwsh` path.
        let candidate: PathBuf = directory.join("pwsh");
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_file()
            && (metadata.permissions().mode() & 0o111) != 0
        {
            return candidate;
        }
    }
    panic!(
        "pwsh is not installed: it is on neither PATH nor this checkout's .cache/chromapm-bin; install it with `pants --no-pantsd run //:chromapm.install` in the repository root"
    );
}

/// What:
/// Turns one text into a JSON string literal for a test configuration.
/// `&str` is borrowed text;
/// `String` is the owned quoted JSON text.
/// Why:
/// A slow segment's value can hold quotes,
/// newlines or escapes that raw JSON text would break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonString = (text: string): string => JSON.stringify(text);
/// ```
pub fn json_string(text: &str) -> String {
    // `serde_json::to_string` writes a valid quoted JSON string; `expect` takes it out or fails the test.
    return serde_json::to_string(text).expect("serialize test JSON string");
}

/// What:
/// Builds the JSON `run` array for one slow segment command call.
/// `started` and `trigger` are borrowed marker paths;
/// `value` is borrowed result text;
/// `String` is the owned JSON array text.
/// Why:
/// Tests build a configuration line by inserting this array,
/// so paths and hostile values stay valid JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slowSegmentRunJson(started: string, trigger: string, value: string): string {
///   return JSON.stringify(['slow-segment-command', started, trigger, value]);
/// }
/// ```
pub fn slow_segment_run_json(
    started: &Path,
    trigger: &Path,
    value: &str,
) -> String {
    // `Vec<String>` is a growable owned list of command words.
    let words: Vec<String> = vec![
        // `String::from` copies the stand-in program name into an owned command word.
        String::from(SLOW_SEGMENT_PROGRAM),
        // `.display().to_string()` copies the borrowed path text into an owned word.
        started.display().to_string(),
        // `.display().to_string()` copies the borrowed trigger path into an owned word.
        trigger.display().to_string(),
        // `.to_string()` copies the borrowed value into an owned word.
        value.to_string(),
    ];
    // `serde_json::to_string` writes the words as a JSON array; `expect` takes it out or fails the test.
    return serde_json::to_string(&words).expect("serialize slow segment run array");
}

/// What:
/// One fresh scratch folder with its own home,
/// runtime,
/// configuration,
/// state,
/// stand-in `bin` and working folder.
/// Why:
/// Tests share one helper so no fixture touches a real home or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScreenReadingScratch {
///   root: string;
///   environment: Map<string, string>;
///   work(): string;
///   hookFile(shell: ShellOnScreen): string;
///   startShell(shell: ShellOnScreen, columns: number): ScreenSession;
/// }
/// ```
pub struct ScreenReadingScratch {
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
    /// The folder of stand-in programs placed first on `PATH`.
    bin: PathBuf,
    /// The working folder the shell starts in.
    work: PathBuf,
    /// The complete environment each shell and fixture Git command receives.
    environment: BTreeMap<OsString, OsString>,
    /// The built `async-prompt` program's path.
    real_binary: PathBuf,
    /// PowerShell profile text that runs before the hook is sourced.
    pwsh_profile_prefix: String,
    /// Extra PowerShell profile text placed after the generated hook is sourced,
    /// empty unless a test plants a wrapper around the shell's own functions.
    pwsh_profile_suffix: String,
}

impl ScreenReadingScratch {
    /// What:
    /// Makes a fresh disposable fixture folder for one named test.
    /// `name` is borrowed;
    /// the returned value owns every folder it made.
    /// Why:
    /// Every test gets its own folders and removes them when dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function createScratch(name: string): ScreenReadingScratch
    /// ```
    pub fn new(name: &str) -> ScreenReadingScratch {
        // `env!("CARGO_MANIFEST_DIR")` is this package's folder known at compile time.
        let scratch_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(TEST_SCRATCH_FOLDER);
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
        let bin: PathBuf = root.join("bin");
        let work: PathBuf = root.join(WORK_FOLDER_NAME);
        // `for folder in [...]` creates each fixture folder and its parents.
        for folder in [&home, &runtime, &config_home, &state_home, &bin, &work] {
            fs::create_dir_all(folder).expect("make screen reading fixture folder");
        }
        // The runtime folder is private like `$XDG_RUNTIME_DIR`.
        fs::set_permissions(&runtime, fs::Permissions::from_mode(PRIVATE_FOLDER_MODE))
            .expect("keep fixture runtime folder private");
        // The fixture zsh start file gives zsh the plain prompt and no history before the hook is sourced.
        fs::write(
            home.join(".zshrc"),
            format!("PROMPT='{INITIAL_PROMPT}'\nunsetopt PROMPT_SUBST BANG_HIST\nHISTSIZE=0\nSAVEHIST=0\n"),
        )
        .expect("write fixture zshrc");
        // The fixture fish config gives fish the plain initial prompt and no greeting or autosuggestions.
        let fish_config_folder: PathBuf = config_home.join("fish");
        fs::create_dir_all(&fish_config_folder).expect("make screen reading fish config folder");
        fs::write(
            fish_config_folder.join("config.fish"),
            format!(
                "set -g fish_greeting ''\nset -g fish_autosuggestion_enabled 0\nset -g fish_history ''\nfunction fish_prompt\n    printf '{INITIAL_PROMPT}'\nend\n"
            ),
        )
        .expect("write screen reading fish config");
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
        // The session bus variable is removed so no fixture child reaches the session bus.
        environment.remove(&OsString::from("DBUS_SESSION_BUS_ADDRESS"));
        environment.remove(&OsString::from("PS0"));
        environment.remove(&OsString::from("PROMPT_COMMAND"));
        // Inherited zsh startup and prompt variables must not change zsh's first prompt.
        for zsh_variable in ["ZDOTDIR", "PROMPT", "PROMPT2", "RPROMPT"] {
            environment.remove(&OsString::from(zsh_variable));
        }
        // Inherited fish variables must not change fish's greeting, prompt or history.
        for fish_variable in [
            "fish_greeting",
            "fish_history",
            "fish_prompt_pwd_dir_length",
        ] {
            environment.remove(&OsString::from(fish_variable));
        }
        // Inherited Google Cloud variables must not change the account screen tests read.
        for cloud_variable in [
            "CLOUDSDK_CONFIG",
            "CLOUDSDK_ACTIVE_CONFIG_NAME",
            "CLOUDSDK_CORE_ACCOUNT",
            "CLOUDSDK_COMPUTE_REGION",
        ] {
            environment.remove(&OsString::from(cloud_variable));
        }
        environment.insert(OsString::from("HOME"), home.clone().into_os_string());
        // Zsh reads its start file from this folder, so it finds the fixture `.zshrc`.
        environment.insert(OsString::from("ZDOTDIR"), home.clone().into_os_string());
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
        environment.insert(OsString::from("PS1"), OsString::from(INITIAL_PROMPT));
        environment.insert(OsString::from("PS2"), OsString::from(CONTINUATION_PROMPT));
        // The stand-ins folder goes first on `PATH` so fixture entries find their commands.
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
        // The built program is linked into `bin` so the hook finds it on `PATH`.
        let real_binary: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_async-prompt"));
        symlink(&real_binary, bin.join("async-prompt")).expect("link async-prompt binary");
        // The stand-in command is written once into the fixture's `bin` folder.
        let slow_command: PathBuf = bin.join(SLOW_SEGMENT_PROGRAM);
        fs::write(&slow_command, SLOW_SEGMENT_COMMAND).expect("write slow segment stand-in");
        fs::set_permissions(&slow_command, fs::Permissions::from_mode(EXECUTABLE_MODE))
            .expect("make slow segment stand-in executable");
        // The waiting command is written beside the slow stand-in for the command-start test.
        let waiting_command: PathBuf = bin.join(WAITING_COMMAND_PROGRAM);
        fs::write(&waiting_command, WAITING_COMMAND).expect("write waiting command stand-in");
        fs::set_permissions(
            &waiting_command,
            fs::Permissions::from_mode(EXECUTABLE_MODE),
        )
        .expect("make waiting command stand-in executable");
        return ScreenReadingScratch {
            root,
            home,
            runtime,
            config_home,
            state_home,
            bin,
            work,
            environment,
            real_binary,
            // `String::new()` starts the optional PowerShell profile suffix as an empty owned text.
            pwsh_profile_prefix: String::new(),
            pwsh_profile_suffix: String::new(),
        };
    }

    /// What:
    /// Makes this fixture's shells use another build of the program.
    /// `program` is the borrowed path of its executable file.
    /// Why:
    /// The speed test compares the build under test with the last release.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function useProgram(self: ScreenReadingScratch, program: string): void
    /// ```
    pub fn use_program(
        &mut self,
        program: &Path,
    ) {
        let link: PathBuf = self.bin.join("async-prompt");
        fs::remove_file(&link).expect("remove the link to the built program");
        symlink(program, &link).expect("link the given program");
        // `.to_path_buf()` copies the borrowed path; `hook_file` prints the hook with this program.
        self.real_binary = program.to_path_buf();
    }

    /// What:
    /// Sets PowerShell profile text that runs before the generated hook is sourced.
    /// `prefix` is borrowed;
    /// the field owns a copy.
    /// Why:
    /// A test defines a function a person's own profile would hold,
    /// which the hook finds when it loads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function setPwshProfilePrefix(self: ScreenReadingScratch, prefix: string): void {
    ///   self.pwshProfilePrefix = prefix;
    /// }
    /// ```
    pub fn set_pwsh_profile_prefix(
        &mut self,
        prefix: &str,
    ) {
        // `.to_string()` copies the borrowed prefix into the owned field.
        self.pwsh_profile_prefix = prefix.to_string();
    }

    /// What:
    /// Makes the working folder's branch file one whose reading waits,
    /// by putting a link to a named pipe in place of `.git/HEAD`.
    /// The returned `BranchFileThatWaits` lets the test wait for the reader and answer it.
    /// Why:
    /// Drawing a prompt reads that file,
    /// so a test can hold a worker in the middle of drawing without slowing the machine.
    /// The program takes a link for a branch file but not a bare named pipe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function makeTheBranchFileWait(self: ScreenReadingScratch): BranchFileThatWaits
    /// ```
    pub fn make_the_branch_file_wait(&self) -> BranchFileThatWaits {
        // `git_folder` holds the branch file of the repository made in the working folder.
        let git_folder: PathBuf = self.work.join(".git");
        let branch_file: PathBuf = git_folder.join("HEAD");
        let kept_branch_file: PathBuf = self.root.join("kept-branch-file");
        let pipe: PathBuf = self.root.join("branch-file-pipe");
        // `Command::new("mkfifo")` makes the named pipe; `.status()` waits for it to finish.
        let made: std::process::ExitStatus = Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("run mkfifo for the branch file");
        assert!(made.success(), "mkfifo made the branch file's pipe: {made}");
        // `fs::copy` keeps the real file's text for the moment the wait is over.
        fs::copy(&branch_file, &kept_branch_file).expect("keep the real branch file");
        // The link is made beside the file and renamed over it, so no reader finds the file missing.
        let link: PathBuf = git_folder.join("HEAD-that-waits");
        symlink(&pipe, &link).expect("link to the branch file's pipe");
        fs::rename(&link, &branch_file).expect("put the waiting branch file in place");
        return BranchFileThatWaits {
            branch_file,
            kept_branch_file,
            pipe,
        };
    }

    /// What:
    /// Sets extra PowerShell profile text that runs after the generated hook is sourced.
    /// `suffix` is borrowed;
    /// the field owns a copy.
    /// Why:
    /// A test plants a delay around PSConsoleHostReadLine after the hook wraps it,
    /// so typed input reaches the shell before PSReadLine starts reading.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function setPwshProfileSuffix(self: ScreenReadingScratch, suffix: string): void {
    ///   self.pwshProfileSuffix = suffix;
    /// }
    /// ```
    pub fn set_pwsh_profile_suffix(
        &mut self,
        suffix: &str,
    ) {
        // `.to_string()` copies the borrowed suffix into the owned field.
        self.pwsh_profile_suffix = suffix.to_string();
    }

    /// What:
    /// Borrows the fixture's root folder.
    /// `&Path` is borrowed (sibling:
    /// `PathBuf`,
    /// owned).
    /// Why:
    /// Tests place marker files and write configuration beside the fixture's own folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get root(): string { return this.rootPath; }
    /// ```
    pub fn root(&self) -> &Path {
        return &self.root;
    }

    /// What:
    /// Borrows the fixture's working folder.
    /// Why:
    /// The shell starts here and marker files switch slow segments on inside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get work(): string { return this.workFolder; }
    /// ```
    pub fn work(&self) -> &Path {
        return &self.work;
    }

    /// What:
    /// Borrows the fixture's private runtime folder.
    /// Why:
    /// Tests can inspect or clean the folder the worker's liveness pipe lives in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get runtime(): string { return this.runtimeFolder; }
    /// ```
    pub fn runtime(&self) -> &Path {
        return &self.runtime;
    }

    /// What:
    /// Sets one variable in the fixture's environment map.
    /// `name` and `value` are borrowed;
    /// the map owns copies.
    /// Why:
    /// Tests point a stand-in at marker files or pass paths without hard-coding them in scripts.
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
        // `.insert(OsString::from(...), ...)` stores owned copies of the name and value.
        self.environment
            .insert(OsString::from(name), OsString::from(value));
    }

    /// What:
    /// Writes one file below the fixture,
    /// making its parent folders first.
    /// `path` and `content` are borrowed.
    /// Why:
    /// Tests place configuration,
    /// marker and hook files at known paths.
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
    /// Writes the fixture's `.jsonc` configuration file.
    /// Why:
    /// The program reads configuration from `${XDG_CONFIG_HOME}/monochromatic-dev/async-prompt/`.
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
    /// Installs `before-enter`,
    /// its rules and its generated zsh hook into this fixture.
    /// `before_binary` and `rules` are borrowed;
    /// the returned value owns the hook file path.
    /// Why:
    /// The question screen test loads both hooks so a held line shows `before-enter`'s question.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function enableBeforeEnter(beforeBinary: string, rules: string): string
    /// ```
    pub fn enable_before_enter(
        &self,
        before_binary: &Path,
        rules: &str,
    ) -> PathBuf {
        // A link in the fixture `bin` folder lets the hook find `before-enter` on `PATH`.
        let link: PathBuf = self.bin.join("before-enter");
        symlink(before_binary, &link).expect("link before-enter binary");
        // The rule file goes where before-enter reads its configuration.
        let rule_folder: PathBuf = self
            .config_home
            .join("monochromatic-dev")
            .join("before-enter");
        self.write_file(&rule_folder.join("rules.jsonc"), rules);
        // The hook text comes from the installed program itself.
        let output: Output = Command::new(before_binary)
            .args(["init", "zsh"])
            .output()
            .expect("run before-enter init zsh");
        assert!(
            output.status.success(),
            "before-enter init zsh failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        // The generated hook is written into the fixture for zsh to source.
        let hook_path: PathBuf = self.root.join("before-enter-hook.zsh");
        fs::write(&hook_path, &output.stdout).expect("write before-enter hook");
        return hook_path;
    }

    /// What:
    /// Writes a Google Cloud configuration folder and points `CLOUDSDK_CONFIG` at it.
    /// `account` and `region` are borrowed;
    /// the returned value owns the folder path.
    /// Why:
    /// The `gcloud` segment reads `active_config` and a configuration file from this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeGcloudConfiguration(account: string, region: string): string
    /// ```
    pub fn write_gcloud_configuration(
        &mut self,
        account: &str,
        region: &str,
    ) -> PathBuf {
        let folder: PathBuf = self.root.join("gcloud-config");
        let configurations: PathBuf = folder.join("configurations");
        fs::create_dir_all(&configurations).expect("make gcloud fixture folder");
        self.write_file(&folder.join("active_config"), "default");
        // `format!` builds the properties text with `[core]` and `[compute]` sections.
        let properties: String =
            format!("[core]\naccount = {account}\n[compute]\nregion = {region}\n");
        self.write_file(&configurations.join("config_default"), &properties);
        self.environment.insert(
            OsString::from("CLOUDSDK_CONFIG"),
            folder.clone().into_os_string(),
        );
        return folder;
    }

    /// What:
    /// Writes the shell's generated hook file for one shell and returns its path.
    /// `shell` is copied;
    /// the returned value owns the hook path.
    /// Why:
    /// The hook text must be what the built program prints for that shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hookFile(shell: ShellOnScreen): string
    /// ```
    pub fn hook_file(
        &self,
        shell: ShellOnScreen,
    ) -> PathBuf {
        // `format!` names one hook file per shell inside this fixture.
        let hook_path: PathBuf = self
            .root
            .join(format!("async-prompt-hook.{}", shell.hook_file_extension()));
        // Starting the built program directly gets the hook text without a shell in between.
        let output: Output = Command::new(&self.real_binary)
            .args(["init", shell.name()])
            .output()
            .expect("run async-prompt init");
        assert!(
            output.status.success(),
            "async-prompt init {} failed: {}",
            shell.name(),
            String::from_utf8_lossy(&output.stderr)
        );
        fs::write(&hook_path, &output.stdout).expect("write async-prompt hook");
        return hook_path;
    }

    /// What:
    /// Runs plain `git` in one folder with this fixture's own `HOME`,
    /// runtime folder and no session bus.
    /// `working_folder` is borrowed;
    /// `arguments` is borrowed;
    /// the returned `Output` owns the streams.
    /// Why:
    /// Throwaway repositories need Git commands that write their files without touching a real home.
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
            // `Command::new("git")` finds plain `git` on `PATH`.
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
        assert!(
            output.status.success(),
            "git {arguments:?} failed in {}: {}",
            working_folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        return output;
    }

    /// What:
    /// Makes a throwaway repository with one commit in an existing folder.
    /// `folder` is borrowed;
    /// the returned value owns the folder path.
    /// Why:
    /// A prompt test that shows a Git branch needs a real repository.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function repositoryIn(folder: string): string
    /// ```
    pub fn repository_in(
        &self,
        folder: &Path,
    ) -> PathBuf {
        fs::create_dir_all(folder).expect("make repository folder");
        self.git(folder, &["init", "--initial-branch=main", "."]);
        self.git(folder, &["config", "user.email", "test@example.com"]);
        self.git(folder, &["config", "user.name", "Test"]);
        fs::write(folder.join("file.txt"), "initial\n").expect("write repository file");
        self.git(folder, &["add", "file.txt"]);
        self.git(
            folder,
            &["commit", "--message", "initial", "--", "file.txt"],
        );
        return folder.to_path_buf();
    }

    /// What:
    /// Makes a throwaway repository with one commit at a named folder below the fixture root.
    /// Why:
    /// Tests may keep the working folder and the repository folder separate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function repository(relative: string): string
    /// ```
    pub fn repository(
        &self,
        relative: &str,
    ) -> PathBuf {
        let folder: PathBuf = self.root.join(relative);
        return self.repository_in(&folder);
    }

    /// What:
    /// Starts a real shell on a fresh pseudo-terminal in the working folder
    /// and feeds every output byte to an `alacritty_terminal` terminal.
    /// `shell` is copied;
    /// `columns` is the terminal width;
    /// the returned `ScreenSession` owns the session.
    /// Why:
    /// Only a real interactive shell with a controlling terminal runs the prompt hook as a person's does,
    /// and the emulated terminal turns its bytes into the screen rows a person sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startShell(shell: ShellOnScreen, columns: number): ScreenSession
    /// ```
    pub fn start_shell(
        &self,
        shell: ShellOnScreen,
        columns: u16,
    ) -> ScreenSession {
        // `Command::new(&program)` describes starting the chosen shell.
        let program: PathBuf = shell.program();
        // The environment starts as the fixture built it; shell-specific values are added below.
        let mut environment: BTreeMap<OsString, OsString> = self.environment.clone();
        // Fish keeps its data under a disposable folder inside the fixture home.
        if shell == ShellOnScreen::Fish {
            let fish_data_home: PathBuf = self.home.join("data");
            // What:
            // `create_dir_all` makes the folder and every missing folder above it.
            // Why:
            // Fish 3 that starts in a home without this folder writes completions from every manual page,
            // with a python3 program of its own in the background.
            // On GitHub's runner that took a processor for some 13 seconds for each shell,
            // while other shells' prompts were being timed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdirSync(join(fishDataHome, 'fish', 'generated_completions'), { recursive: true });
            // ```
            fs::create_dir_all(fish_data_home.join("fish").join("generated_completions"))
                .expect("make the folder that keeps fish from writing completions");
            environment.insert(
                OsString::from("XDG_DATA_HOME"),
                fish_data_home.into_os_string(),
            );
        }
        if shell == ShellOnScreen::Pwsh {
            // PowerShell loads this profile before its first prompt, so the hook starts there.
            let hook_file: PathBuf = self.hook_file(shell);
            let profile_folder: PathBuf = self.config_home.join("powershell");
            fs::create_dir_all(&profile_folder).expect("make PowerShell profile folder");
            let profile_file: PathBuf = profile_folder.join("Microsoft.PowerShell_profile.ps1");
            fs::write(
                &profile_file,
                format!(
                    "{}\n. {}\n{}",
                    self.pwsh_profile_prefix,
                    quote_pwsh_path(&hook_file),
                    self.pwsh_profile_suffix
                ),
            )
            .expect("write PowerShell profile sourcing the hook");
            environment.insert(OsString::from("TERM"), OsString::from("xterm-256color"));
        }
        // The shared package opens the pseudo-terminal, starts the shell and feeds its screen.
        return start_shell(ShellToStart {
            program,
            arguments: shell
                .arguments()
                .iter()
                .map(|argument| return String::from(*argument))
                .collect(),
            environment,
            working_folder: self.work.clone(),
            columns,
            rows: SCREEN_ROWS as u16,
        });
    }
}

impl Drop for ScreenReadingScratch {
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
/// A repository's branch file whose reading waits until the test answers,
/// made by `ScreenReadingScratch::make_the_branch_file_wait`.
/// Why:
/// The test must know that a worker is in the middle of drawing before it presses Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchFileThatWaits = { branchFile: string; keptBranchFile: string; pipe: string };
/// ```
pub struct BranchFileThatWaits {
    /// The repository's `.git/HEAD`.
    branch_file: PathBuf,
    /// The copy of the real branch file.
    kept_branch_file: PathBuf,
    /// The named pipe the branch file links to.
    pipe: PathBuf,
}

/// What:
/// A reader the test holds in the middle of reading the branch file.
/// Why:
/// Answering it later than its start is what a slow machine does by chance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldReader = { answer: File; text: string };
/// ```
pub struct HeldReader {
    /// The writing end of the pipe the reader waits on.
    answer: std::fs::File,
    /// The real branch file's text.
    text: String,
}

/// What:
/// The wait for a reader of the branch file.
/// Why:
/// It takes the value,
/// because the real file is back in place afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForAReader(self: BranchFileThatWaits, limitMs: number): HeldReader
/// ```
impl BranchFileThatWaits {
    /// What:
    /// Waits until a process reads the branch file,
    /// then puts the real file back for every later reader.
    /// `self` is taken whole (sibling:
    /// `&self`,
    /// which would leave it usable);
    /// `limit` bounds the wait.
    /// Why:
    /// The next prompt's own drawing reads the same file and must not wait too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForAReader(limitMs: number): HeldReader
    /// ```
    pub fn wait_for_a_reader(
        self,
        limit: Duration,
    ) -> HeldReader {
        let deadline: Instant = Instant::now() + limit;
        loop {
            // What:
            // `rustix::fs::open(..., NONBLOCK, ...)` opens the pipe for writing without waiting:
            // it fails while nothing reads the pipe and gives an owned descriptor once something does.
            // Why:
            // That moment is the proof that the worker is held in the middle of drawing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { answer = openSync(pipe, constants.O_WRONLY | constants.O_NONBLOCK); } catch { /* no reader yet */ }
            // ```
            let opened: Result<OwnedFd, rustix::io::Errno> = rustix::fs::open(
                &self.pipe,
                rustix::fs::OFlags::WRONLY
                    | rustix::fs::OFlags::NONBLOCK
                    | rustix::fs::OFlags::CLOEXEC,
                rustix::fs::Mode::empty(),
            );
            if let Ok(answer) = opened {
                let text: String =
                    fs::read_to_string(&self.kept_branch_file).expect("read the kept branch file");
                // `fs::rename` puts the real file back in one step; the held reader keeps its open pipe.
                fs::rename(&self.kept_branch_file, &self.branch_file)
                    .expect("put the real branch file back");
                return HeldReader {
                    answer: std::fs::File::from(answer),
                    text,
                };
            }
            assert!(Instant::now() < deadline, "no process read the branch file");
            thread::sleep(Duration::from_millis(5));
        }
    }
}

/// What:
/// The answer to a held reader.
/// Why:
/// The test chooses the moment the worker goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function letItGoOn(self: HeldReader): void
/// ```
impl HeldReader {
    /// What:
    /// Writes the branch file's text to the held reader and closes the pipe,
    /// so its reading ends.
    /// Why:
    /// The worker goes on drawing exactly where it stood.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// letItGoOn(): void { this.answer.write(this.text); this.answer.close(); }
    /// ```
    pub fn let_it_go_on(mut self) {
        // The pipe closes when `self` is dropped at the end of this function.
        self.answer
            .write_all(self.text.as_bytes())
            .expect("answer the held reader");
    }
}

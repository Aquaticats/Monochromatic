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

/// Import the Unix file permission and link functions.
/// What:
/// `PermissionsExt` adds numeric modes and `symlink` makes a file that points to another one.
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

/// Import the clock and its epoch.
/// What:
/// `SystemTime` is the time of day and `UNIX_EPOCH` the moment `SystemTime` counts from.
/// Why:
/// A scratch folder name adds the current time so parallel tests do not collide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() uses milliseconds.
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import and re-export the shared screen session and snapshot.
/// What:
/// `ScreenSession` is one shell on a pseudo-terminal,
/// `ScreenSnapshot` one screen's rows and cursor,
/// `ShellToStart` the values needed to start it,
/// and `start_shell` the function that starts it.
/// Why:
/// The screen tests use the one package for starting a shell and reading its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShellToStart, startShell } from '@monochromatic-dev/reading-a-shells-screen';
/// export { ScreenSession, type ScreenSnapshot } from '@monochromatic-dev/reading-a-shells-screen';
/// ```
pub use monochromatic_reading_a_shells_screen::ScreenSession;
pub type ScreenSnapshot = monochromatic_reading_a_shells_screen::ScreenSnapshot;
use monochromatic_reading_a_shells_screen::{
    ShellToStart,
    start_shell,
};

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
        // The environment starts as the fixture built it, with the prompt text added.
        let mut environment: BTreeMap<OsString, OsString> = self.environment.clone();
        environment.insert(OsString::from("SCREEN_TEST_PROMPT"), OsString::from(prompt));
        // The shared package opens the pseudo-terminal, starts pwsh and feeds its screen.
        return start_shell(ShellToStart {
            program,
            arguments: vec![
                String::from("-NoLogo"),
                String::from("-NoProfile"),
                String::from("-NoExit"),
                String::from("-Command"),
                startup,
            ],
            environment,
            working_folder: self.home.clone(),
            columns,
            rows,
        });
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

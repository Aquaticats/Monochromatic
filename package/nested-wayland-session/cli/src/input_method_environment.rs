//! Finding fcitx and its launcher,
//!  writing the private profile,
//!  and making the private HOME and XDG directories a session owns.
//!
//! Every path here is read from the installed desktop entries and input method files,
//!  never from the owner's home:
//!  a session without the option starts none of this,
//!  and a session with it must not touch `~/.config/fcitx5` or the owner's session bus.

/// Owned paths for the private HOME and XDG directories.
use std::path::{
    Path,
    PathBuf,
};

/// Collision-free directory names when tests run several sessions.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// The `--input-method` choice whose profile and programs are resolved.
use crate::input_method_choice::{
    InputMethodChoice,
    InputMethodLaunch,
    InputMethodProfile,
    input_method_name,
};

/// Desktop entry for fcitx's newest Wayland launcher.
const LAUNCHER_DESKTOP: &str = "/usr/share/applications/fcitx5-wayland-launcher.desktop";
/// Desktop entry for the recommended plain Fcitx 5 start.
const FCITX5_DESKTOP: &str = "/usr/share/applications/org.fcitx.Fcitx5.desktop";
/// Pinyin input method description installed by `fcitx5-chinese-addons`.
const PINYIN_INPUT_METHOD: &str = "/usr/share/fcitx5/inputmethod/pinyin.conf";
/// Shuangpin input method description installed by `fcitx5-chinese-addons`.
const SHUANGPIN_INPUT_METHOD: &str = "/usr/share/fcitx5/inputmethod/shuangpin.conf";
/// The pinyin addon both Chinese input methods need.
const PINYIN_ADDON: &str = "/usr/share/fcitx5/addon/pinyin.conf";
/// Mode for the private runtime directory.
const PRIVATE_RUNTIME_MODE: u32 = 0o700;

/// Sequence number for private input-method directories.
static INPUT_METHOD_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// The programs a chosen launch mode runs.
///
/// What:
///      `pub struct InputMethodPrograms { pub fcitx: String, pub launcher: Option<Vec<String>> }`.
///  `fcitx` is the executable from `org.fcitx.Fcitx5.desktop`;
///  `launcher` is the full argv from `fcitx5-wayland-launcher.desktop` when the launcher mode
///  was chosen.
/// Why:
///       Both processes come from the installed desktop entries,
///  so the session runs what the desktop would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodPrograms = { fcitx: string; launcher?: string[] };
/// ```
#[derive(Debug, Clone)]
pub struct InputMethodPrograms {
    /// Path of the `fcitx5` executable.
    pub fcitx: String,
    /// Full command line of the launcher when that mode was chosen.
    pub launcher: Option<Vec<String>>,
}

/// The private HOME and XDG directories of one input method session.
///
/// What:
///      `pub struct InputMethodEnvironment { ... }`.
///  Owns the directory it created and the five paths it gives fcitx.
/// Why:
///       Fcitx reads and writes its profile and user data under HOME and XDG;
///  giving it disposable directories keeps the owner's `~/.config/fcitx5` untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodEnvironment = { root: string; home: string; config: string; data: string; cache: string; runtime: string };
/// ```
#[derive(Debug)]
pub struct InputMethodEnvironment {
    /// The directory that holds all five paths and is removed on drop.
    pub root: PathBuf,
    /// `HOME` for fcitx and its launcher.
    pub home: PathBuf,
    /// `XDG_CONFIG_HOME`,
    /// holding `fcitx5/profile`.
    pub config: PathBuf,
    /// `XDG_DATA_HOME` for fcitx's own data.
    pub data: PathBuf,
    /// `XDG_CACHE_HOME` for fcitx's caches.
    pub cache: PathBuf,
    /// `XDG_RUNTIME_DIR` for fcitx's runtime files.
    pub runtime: PathBuf,
}

/// Resolve the programs for a choice and name a missing part in one sentence.
///
/// What:
///      `pub fn find_programs(choice: InputMethodChoice) -> Result<InputMethodPrograms, String>`.
///  Reads the installed desktop entry for the chosen launch method,
///  and checks the Chinese input method files when a profile was asked for.
/// Why:
///       A missing fcitx or missing Pinyin must fail before any bus,
///      display or child starts,
///  with a sentence saying what is not installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findPrograms(choice: InputMethodChoice): InputMethodPrograms {
///   const desktop = choice.launch === "launcher" ? LAUNCHER_DESKTOP : FCITX5_DESKTOP;
///   if (!existsSync(desktop)) throw new Error(`${choice.launch} is not installed: ${desktop} is missing`);
///   const argv = execLine(desktop);
///   if (choice.profile !== "none") {
///     const method = choice.profile === "pinyin" ? PINYIN_INPUT_METHOD : SHUANGPIN_INPUT_METHOD;
///     if (!existsSync(method) || !existsSync(PINYIN_ADDON)) throw new Error(`${choice.profile} is not installed: ${method} is missing`);
///   }
///   return choice.launch === "launcher" ? { fcitx: execLine(FCITX5_DESKTOP)[0], launcher: argv } : { fcitx: argv[0] };
/// }
/// ```
pub fn find_programs(choice: InputMethodChoice) -> Result<InputMethodPrograms, String> {
    if let Some(name) = input_method_name(choice.profile) {
        let method_file = match choice.profile {
            InputMethodProfile::Pinyin => PINYIN_INPUT_METHOD,
            InputMethodProfile::Shuangpin => SHUANGPIN_INPUT_METHOD,
            InputMethodProfile::None => PINYIN_INPUT_METHOD,
        };
        if !Path::new(method_file).is_file() || !Path::new(PINYIN_ADDON).is_file() {
            return Err(format!(
                "fcitx with {name} is not installed: {method_file} or {PINYIN_ADDON} is missing"
            ));
        }
    }
    let fcitx_desktop = Path::new(FCITX5_DESKTOP);
    let fcitx_exec = match read_desktop_exec(fcitx_desktop) {
        Ok(argv) => argv,
        Err(message) => {
            return Err(format!(
                "fcitx is not installed: {message} ({})",
                fcitx_desktop.display()
            ));
        }
    };
    let Some(fcitx_program) = fcitx_exec.first().cloned() else {
        return Err(format!(
            "fcitx is not installed: {FCITX5_DESKTOP} has an empty Exec= line"
        ));
    };
    match choice.launch {
        InputMethodLaunch::Fcitx5 => {
            return Ok(InputMethodPrograms {
                fcitx: fcitx_program,
                launcher: None,
            });
        }
        InputMethodLaunch::Launcher => {
            let desktop = Path::new(LAUNCHER_DESKTOP);
            let launcher_argv = match read_desktop_exec(desktop) {
                Ok(argv) => argv,
                Err(message) => {
                    return Err(format!(
                        "fcitx's Wayland launcher is not installed: {message} ({})",
                        desktop.display()
                    ));
                }
            };
            if launcher_argv.is_empty() {
                return Err(format!(
                    "fcitx's Wayland launcher is not installed: {LAUNCHER_DESKTOP} has an empty Exec= line"
                ));
            }
            return Ok(InputMethodPrograms {
                fcitx: fcitx_program,
                launcher: Some(launcher_argv),
            });
        }
    }
}

/// Read the `Exec=` line of a desktop entry as an argv list.
///
/// What:
///      `fn read_desktop_exec(path: &Path) -> Result<Vec<String>, String>`.
///  Reads the file as UTF-8,
///  finds the first `Exec=` line,
///  and splits it on whitespace,
///  honouring double quotes and backslash escapes.
/// Why:
///       KWin runs the `Exec=` line of the desktop entry;
///  this reads the same installed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDesktopExec(path: string): string[] { ... }
/// ```
fn read_desktop_exec(path: &Path) -> Result<Vec<String>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(format!("cannot read it: {error}")),
    };
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("Exec=") else {
            continue;
        };
        let trimmed = rest.trim();
        if trimmed.is_empty() {
            continue;
        }
        return Ok(split_desktop_argv(trimmed));
    }
    return Err("it has no Exec= line".to_string());
}

/// Split a desktop entry command line into arguments.
///
/// What:
///      `fn split_desktop_argv(text: &str) -> Vec<String>`.
///  Double quotes group a word and a backslash escapes the next character;
///  other whitespace separates arguments.
/// Why:
///       Desktop entries quote paths and arguments this way,
///  and fcitx's launcher entry is read rather than copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitDesktopArgv(text: string): string[] { ... }
/// ```
fn split_desktop_argv(text: &str) -> Vec<String> {
    let mut arguments: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut escaped = false;
    let mut started = false;
    for character in text.chars() {
        if escaped {
            current.push(character);
            escaped = false;
            started = true;
            continue;
        }
        if character == '\\' {
            escaped = true;
            started = true;
            continue;
        }
        if character == '"' {
            quoted = !quoted;
            started = true;
            continue;
        }
        if character.is_whitespace() && !quoted {
            if started {
                arguments.push(std::mem::take(&mut current));
                started = false;
            }
            continue;
        }
        current.push(character);
        started = true;
    }
    if started {
        arguments.push(current);
    }
    return arguments;
}

/// Create the private HOME and XDG directory tree under `runtime_directory`.
///
/// What:
///      `pub fn create_environment(runtime_directory: &Path, choice: InputMethodChoice) -> Result<InputMethodEnvironment, String>`.
///  Makes a unique directory,
///  its five subdirectories with mode 0700,
///  and writes `config/fcitx5/profile` when a Chinese input method was asked for.
/// Why:
///       Fcitx must read the Pinyin or Shuangpin profile and write its own state
///  without touching the owner's configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createEnvironment(runtimeDir: string, choice: InputMethodChoice): InputMethodEnvironment { ... }
/// ```
pub fn create_environment(
    runtime_directory: &Path,
    choice: InputMethodChoice,
) -> Result<InputMethodEnvironment, String> {
    let sequence = INPUT_METHOD_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    // What: A short folder name keeps fcitx's own runtime files inside the Unix socket path limit.
    // Why: The runtime directory may itself sit under a longer path in a test.
    let root = runtime_directory.join(format!("i-{}-{sequence}", std::process::id()));
    let home = root.join("home");
    let config = root.join("config");
    let data = root.join("data");
    let cache = root.join("cache");
    let runtime = root.join("runtime");
    for directory in [&root, &home, &config, &data, &cache, &runtime] {
        if let Err(error) = std::fs::create_dir_all(directory) {
            return Err(format!(
                "creating private input method directory {} failed: {error}",
                directory.display()
            ));
        }
        let _ = std::fs::set_permissions(
            directory,
            <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(
                PRIVATE_RUNTIME_MODE,
            ),
        );
    }
    let environment = InputMethodEnvironment {
        root,
        home,
        config,
        data,
        cache,
        runtime,
    };
    if let Err(message) = write_global_config(&environment) {
        let _ = std::fs::remove_dir_all(&environment.root);
        return Err(message);
    }
    if let Err(message) = write_profile(&environment, choice.profile) {
        let _ = std::fs::remove_dir_all(&environment.root);
        return Err(message);
    }
    return Ok(environment);
}

/// Write the private fcitx global settings that make the input method active on focus.
///
/// What:
///      `fn write_global_config(environment: &InputMethodEnvironment) -> Result<(), String>`.
///  Writes `config/fcitx5/config` with `[Behavior] ActiveByDefault=True` and no
///  input-method information popups.
/// Why:
///       A fresh fcitx starts inactive and forwards every key to the program until the
///  user presses the trigger key;
///      tests type directly,
///      so the session's private profile
///  makes the chosen input method active at focus.
///  The information popup would add a second surface beside the candidate window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeGlobalConfig(env) { mkdirSync(env.config + '/fcitx5'); writeFileSync(env.config + '/fcitx5/config', '[Behavior]\nActiveByDefault=True\n...'); }
/// ```
fn write_global_config(environment: &InputMethodEnvironment) -> Result<(), String> {
    let directory = environment.config.join("fcitx5");
    if let Err(error) = std::fs::create_dir_all(&directory) {
        return Err(format!(
            "creating fcitx config directory {} failed: {error}",
            directory.display()
        ));
    }
    let config = "[Behavior]\n\
                  ActiveByDefault=True\n\
                  ShowInputMethodInformation=False\n\
                  ShowFirstInputMethodInformation=False\n";
    let path = directory.join("config");
    if let Err(error) = std::fs::write(&path, config) {
        return Err(format!(
            "writing fcitx config {} failed: {error}",
            path.display()
        ));
    }
    return Ok(());
}

/// Write the private fcitx profile when a Chinese input method was chosen.
///
/// What:
///      `fn write_profile(environment: &InputMethodEnvironment, profile: InputMethodProfile) -> Result<(), String>`.
///  For `None` it writes nothing and leaves fcitx's default keyboard-only profile.
///  For Pinyin or Shuangpin it writes a Default group with `keyboard-us` first
///  and the named method as the default input method.
/// Why:
///       Fcitx starts with only `keyboard-us` when no profile exists;
///  the named profile is what makes typing `nihao` compose Chinese.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProfile(env: InputMethodEnvironment, profile: InputMethodProfile): void { ... }
/// ```
fn write_profile(
    environment: &InputMethodEnvironment,
    profile: InputMethodProfile,
) -> Result<(), String> {
    let Some(method) = input_method_name(profile) else {
        return Ok(());
    };
    let directory = environment.config.join("fcitx5");
    if let Err(error) = std::fs::create_dir_all(&directory) {
        return Err(format!(
            "creating fcitx profile directory {} failed: {error}",
            directory.display()
        ));
    }
    let text = format!(
        "[Groups/0]\n\
         # Group Name\n\
         Name=Default\n\
         # Layout\n\
         Default Layout=us\n\
         # Default Input Method\n\
         DefaultIM={method}\n\
         \n\
         [Groups/0/Items/0]\n\
         # Name\n\
         Name=keyboard-us\n\
         # Layout\n\
         Layout=\n\
         \n\
         [Groups/0/Items/1]\n\
         # Name\n\
         Name={method}\n\
         # Layout\n\
         Layout=\n\
         \n\
         [GroupOrder]\n\
         0=Default\n"
    );
    let profile_path = directory.join("profile");
    if let Err(error) = std::fs::write(&profile_path, text) {
        return Err(format!(
            "writing fcitx profile {} failed: {error}",
            profile_path.display()
        ));
    }
    return Ok(());
}

/// Remove the private directory tree.
impl Drop for InputMethodEnvironment {
    /// Deletes the root so fcitx's test-only HOME and XDG folders leave nothing behind.
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            tracing::warn!(
                %error,
                path = %self.root.display(),
                "failed to remove private input method directory",
            );
        }
    }
}

/// Unit tests for desktop parsing and profile writing.
#[cfg(test)]
#[path = "input_method_environment_tests.rs"]
mod tests;

//! What:
//!  Configuration arguments and installation of the concurrent suite's hook and editor helper programs.
//! Why:
//!  The TypeScript suite writes three Node programs to a tools directory and
//!  registers config-based hooks with exact `-c` and `config` argument vectors.
//!  The Rust suite installs three real executables and must build the same argument vectors Git reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './hook-program-fixture.ts': configHookName, hookDisableArguments,
//! // configHookArguments, installPrograms, HookEvent
//! ```

/// What:
///  `fs` is the standard filesystem module,
///  which holds `fs::copy` for copying a file's bytes and `fs::create_dir_all` for making a folder tree.
///  Its sibling `std::io` holds the `io::Result` type they answer.
/// Why:
///  `install_programs` below makes the tools folder and copies the three helper executables into it with this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFileSync, mkdirSync, chmodSync, statSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `io` is the standard input/output module,
///  which holds `io::Result` for fallible file work.
///  Its sibling `std::fs` holds the copy and metadata functions the installer calls.
/// Why:
///  `install_programs` and `copy_executable` below answer `io::Result`,
///  so a failed copy or permission change reaches the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws on a failed copy; Rust returns the error.
/// ```
use std::io;
/// What:
///  `PermissionsExt` is the Unix-only trait that gives `Permissions` its `set_mode` and `from_mode` constructors,
///  taking the permission bits as a number.
///  Its sibling on the standard type is `Permissions::readonly`,
///  which only answers whether writing is allowed.
/// Why:
///  `copy_executable` below sets mode `0755` on each installed executable,
///  and that mode is the numeric `EXECUTABLE_MODE` constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(path, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the installer borrows the tools folder and the three source paths as `Path`,
///  and answers the three installed paths and holds the sources as owned `PathBuf` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Executable mode for installed helper programs.
/// Why:
///  Git starts hooks and editors directly,
///  and the TypeScript installer sets mode 0755 on every installed program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
pub const EXECUTABLE_MODE: u32 = 0o755;

/// What:
///  Installed file name of the hook program executable.
/// Why:
///  The copied executable keeps the name of the Rust helper binary it comes from.
pub use git_policy_cli_container_tests::concurrent_image_programs::HOOK_PROGRAM_FILE_NAME;

/// What:
///  Installed file name of the holding editor executable.
/// Why:
///  The copied executable keeps the name of the Rust helper binary it comes from.
pub use git_policy_cli_container_tests::concurrent_image_programs::HOLDING_EDITOR_FILE_NAME;

/// What:
///  Installed file name of the scripted editor executable.
/// Why:
///  The copied executable keeps the name of the Rust helper binary it comes from.
pub use git_policy_cli_container_tests::concurrent_image_programs::SCRIPTED_EDITOR_FILE_NAME;

/// What:
///  Hook events the suite can install.
/// Why:
///  A closed typed set keeps a misspelled config key out of hook registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookEvent = 'commit-msg' | 'post-commit' | 'pre-commit' | 'prepare-commit-msg';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HookEvent {
    /// What:
    /// A `commit-msg` hook event.
    CommitMsg,
    /// What:
    /// A `post-commit` hook event.
    PostCommit,
    /// What:
    /// A `pre-commit` hook event.
    PreCommit,
    /// What:
    /// A `prepare-commit-msg` hook event.
    PrepareCommitMsg,
}

/// What:
///  This `impl` block adds the whole typed set of hook events,
///  their Git event words and the word-to-event lookup to `HookEvent`.
/// Why:
///  scenario setup registers and disables the same four events in one fixed order,
///  and fixture rows arrive as Git's event words,
///  so those three things live beside the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_HOOK_EVENTS = ['pre-commit', 'prepare-commit-msg', 'commit-msg', 'post-commit'];
/// ```
impl HookEvent {
    /// What:
    ///  Every hook event the suite installs,
    ///  in the order the suite names them.
    /// Why:
    ///  Scenario setup disables and registers the same four events in this order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ALL_HOOK_EVENTS = ['pre-commit', 'prepare-commit-msg', 'commit-msg', 'post-commit'];
    /// ```
    pub const ALL: [Self; 4] = [
        Self::PreCommit,
        Self::PrepareCommitMsg,
        Self::CommitMsg,
        Self::PostCommit,
    ];

    /// What:
    ///  The Git event word of this hook event.
    /// Why:
    ///  Config keys and Git arguments use the same Git event spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// event
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            Self::CommitMsg => "commit-msg",
            Self::PostCommit => "post-commit",
            Self::PreCommit => "pre-commit",
            Self::PrepareCommitMsg => "prepare-commit-msg",
        };
    }

    /// What:
    ///  Parse a Git event word into the typed set.
    /// Why:
    ///  Fixture rows and repository options arrive as Git's event words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const event: HookEvent = word;
    /// ```
    pub fn from_word(word: &str) -> Option<Self> {
        return match word {
            "commit-msg" => Some(Self::CommitMsg),
            "post-commit" => Some(Self::PostCommit),
            "pre-commit" => Some(Self::PreCommit),
            "prepare-commit-msg" => Some(Self::PrepareCommitMsg),
            _ => None,
        };
    }
}

/// What:
///  The config section name of the hook registered for an event word.
/// Why:
///  `hook.<name>.command`,
///  `hook.<name>.event` and `hook.<name>.enabled` share this name,
///  and the TypeScript function accepts any runtime string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return `e2e-${event}`;
/// ```
pub fn config_hook_name(event: &str) -> String {
    return format!("e2e-{event}");
}

/// What:
///  Git `-c` argument pairs that switch the suite's config hooks off.
/// Why:
///  Fixture setup commits use real Git without running workload hooks,
///  and the TypeScript returns one `-c` and one key pair per event in event order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// events.flatMap((event) => ['-c', `hook.${configHookName(event)}.enabled=false`]);
/// ```
pub fn hook_disable_arguments(events: &[HookEvent]) -> Vec<String> {
    let mut arguments: Vec<String> = Vec::with_capacity(events.len().saturating_mul(2));
    for event in events {
        arguments.push("-c".to_owned());
        arguments.push(format!(
            "hook.{}.enabled=false",
            config_hook_name(event.word())
        ));
    }
    return arguments;
}

/// What:
///  Git `config` argument vectors registering config-based hooks for events.
/// Why:
///  Each event needs a command key and an `--add` event key in this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// events.flatMap((event) => [
///   ['config', `hook.${name}.command`, `${hookProgram} ${event}`],
///   ['config', '--add', `hook.${name}.event`, event],
/// ]);
/// ```
pub fn config_hook_arguments(
    hook_program: &Path,
    events: &[HookEvent],
) -> Vec<Vec<String>> {
    let program: String = hook_program.to_string_lossy().into_owned();
    let mut rows: Vec<Vec<String>> = Vec::with_capacity(events.len().saturating_mul(2));
    for event in events {
        let name: String = config_hook_name(event.word());
        rows.push(vec![
            "config".to_owned(),
            format!("hook.{name}.command"),
            format!("{program} {}", event.word()),
        ]);
        rows.push(vec![
            "config".to_owned(),
            "--add".to_owned(),
            format!("hook.{name}.event"),
            event.word().to_owned(),
        ]);
    }
    return rows;
}

/// What:
///  The three helper executables one installation copies into a tools directory.
/// Why:
///  Keeping the sources in one typed record lets tests pass the built helper
///  binary paths and production pass whichever executable locations its caller knows.
#[derive(Clone, Debug)]
pub struct HelperProgramSources {
    /// What:
    /// Built path of the hook executable.
    pub hook: PathBuf,
    /// What:
    /// Built path of the holding editor executable.
    pub holding_editor: PathBuf,
    /// What:
    /// Built path of the scripted editor executable.
    pub scripted_editor: PathBuf,
}

/// What:
///  Absolute installed paths returned by `install_programs`.
/// Why:
///  Scenario setup hands these paths to Git config keys and editor variables.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstalledPrograms {
    /// What:
    /// Installed path of the hook executable.
    pub hook: PathBuf,
    /// What:
    /// Installed path of the holding editor executable.
    pub holding_editor: PathBuf,
    /// What:
    /// Installed path of the scripted editor executable.
    pub scripted_editor: PathBuf,
}

/// What:
///  Copy the helper executables into a tools directory with mode 0755.
/// Why:
///  The TypeScript installer writes the three Node programs to one tools
///  directory per scenario and marks each executable;
///  copying the Rust executables gives each scenario the same private tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(toolsDir, { recursive: true });
/// await writeFile(join(toolsDir, names.hook), HOOK_PROGRAM, { mode: 0o755 });
/// await chmod(join(toolsDir, names.hook), 0o755);
/// return { hook, editor, scriptedEditor };
/// ```
pub fn install_programs(
    tools_directory: &Path,
    sources: &HelperProgramSources,
) -> io::Result<InstalledPrograms> {
    fs::create_dir_all(tools_directory)?;
    let hook: PathBuf = copy_executable(
        &sources.hook,
        &tools_directory.join(HOOK_PROGRAM_FILE_NAME),
    )?;
    let holding_editor: PathBuf = copy_executable(
        &sources.holding_editor,
        &tools_directory.join(HOLDING_EDITOR_FILE_NAME),
    )?;
    let scripted_editor: PathBuf = copy_executable(
        &sources.scripted_editor,
        &tools_directory.join(SCRIPTED_EDITOR_FILE_NAME),
    )?;
    return Ok(InstalledPrograms {
        hook,
        holding_editor,
        scripted_editor,
    });
}

/// What:
///  Copy one executable and set mode 0755.
/// Why:
///  `fs::copy` keeps the source permissions,
///  but the suite promises 0755 even
///  when the built executable arrived with another mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(destination, sourceBytes, { mode: 0o755 });
/// await chmod(destination, 0o755);
/// ```
fn copy_executable(
    source: &Path,
    destination: &Path,
) -> io::Result<PathBuf> {
    fs::copy(source, destination)?;
    let mut permissions = fs::metadata(destination)?.permissions();
    permissions.set_mode(EXECUTABLE_MODE);
    fs::set_permissions(destination, permissions)?;
    return Ok(destination.to_path_buf());
}

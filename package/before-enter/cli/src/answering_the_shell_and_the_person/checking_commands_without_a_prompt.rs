//! What:
//! Switches the check on and off for commands that run without a prompt,
//! as `bash -c` does.
//! Why:
//! bash reads the file that `BASH_ENV` names before such a command,
//! so the hook stands in a file of its own,
//! and a setting of the login names that file to every program.
//! bash passes over `BASH_ENV` and reads `~/.bashrc` when its input is a socket and no shell is around it,
//! as for a program on Node that was started from the desktop,
//! so a line there reads the hook as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function checkCommandsWithoutAPrompt(): void;
//! function stopCheckingCommandsWithoutAPrompt(): void;
//! ```

/// What:
/// The functions for files.
/// Why:
/// Two files are written,
/// and the others beside them are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The kinds of failure of a file function.
/// Why:
/// A file that is not there is no failure when it should go.
use std::io::ErrorKind;

/// What:
/// Paths,
/// lent and kept.
/// Why:
/// The places depend on the variables of the person.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The hook as text.
/// Why:
/// It is written into its file as `init` prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookTextWithoutAPrompt } from './hook_text_for_each_shell.ts';
/// ```
use crate::answering_the_shell_and_the_person::hook_text_for_each_shell::hook_text_without_a_prompt;

/// What:
/// The shells.
/// Why:
/// Only bash has such a hook so far.
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// The variable that names the file bash reads first.
/// Why:
/// It is written here and looked for in the files beside ours.
const VARIABLE: &str = "BASH_ENV";

/// What:
/// The name of our file in `environment.d`.
/// Why:
/// The files there are read in the order of their names,
/// and a person has to see whose it is.
const SETTING_NAME: &str = "60-monochromatic-before-enter.conf";

/// What:
/// Where the hook and the setting stand.
/// Why:
/// Both are written and removed together.
struct Places {
    /// The file bash reads.
    hook: PathBuf,
    /// The folder with the variables of the login.
    settings: PathBuf,
    /// The file that bash reads in place of the hook in one case.
    start_file: PathBuf,
}

/// What:
/// Writes the hook and then the setting that names it.
/// It gives the lines to tell the person,
/// none when everything stood there already.
/// Why:
/// In this order the variable never names a file that is not there.
pub fn check_commands_without_a_prompt() -> Result<Vec<String>, String> {
    // Only systemd reads the folder of settings.
    if !cfg!(target_os = "linux") {
        return Ok(Vec::new());
    }
    let places: Places = places()?;
    if let Some(other) = other_file_with_the_variable(&places.settings)? {
        return Err(format!(
            "{} already sets {VARIABLE}, and bash reads only one such file; \
             take it out there, or leave commands without a prompt unchecked",
            other.display()
        ));
    }
    let hook_changed: bool =
        write_when_different(&places.hook, &hook_text_without_a_prompt(Shell::Bash)?)?;
    let setting: PathBuf = places.settings.join(SETTING_NAME);
    let setting_changed: bool = write_when_different(&setting, &setting_text(&places.hook)?)?;
    let block: String = start_file_block(&places.hook)?;
    let start_file: String = text_or_nothing(&places.start_file)?;
    if !start_file.contains(&block) {
        // A line of an earlier version goes first, so there is never more than one.
        let text: String = with_our_block(&without_our_block(&start_file), &block);
        replace_start_file(&places.start_file, &text)?;
    }
    if !setting_changed {
        return Ok(if hook_changed {
            vec![format!("{}: updated.", places.hook.display())]
        } else {
            Vec::new()
        });
    }
    return Ok(vec![
        format!(
            "{}: from your next login on, commands that programs run with bash -c are checked too.",
            setting.display()
        ),
        String::from("Nobody can be asked there, so a command that a rule holds does not run."),
    ]);
}

/// What:
/// Takes the setting away and then the hook.
/// Why:
/// In this order the variable never names a file that is gone.
/// Programs that run already keep the variable,
/// and bash passes over a file that is not there.
pub fn stop_checking_commands_without_a_prompt() -> Result<Vec<String>, String> {
    if !cfg!(target_os = "linux") {
        return Ok(Vec::new());
    }
    let places: Places = places()?;
    let setting: PathBuf = places.settings.join(SETTING_NAME);
    let mut told: Vec<String> = Vec::new();
    let start_file: String = text_or_nothing(&places.start_file)?;
    let without: String = without_our_block(&start_file);
    if without != start_file {
        replace_start_file(&places.start_file, &without)?;
        told.push(format!(
            "The line in {} is gone.",
            places.start_file.display()
        ));
    }
    for path in [setting, places.hook] {
        match fs::remove_file(&path) {
            Ok(()) => told.push(format!("{} is gone.", path.display())),
            Err(problem) if problem.kind() == ErrorKind::NotFound => {}
            Err(problem) => return Err(format!("cannot remove {}: {problem}", path.display())),
        }
    }
    return Ok(told);
}

/// What:
/// Finds both places from the variables of the person.
/// Why:
/// A person can have moved either folder.
fn places() -> Result<Places, String> {
    let home: PathBuf = std::env::var_os("HOME")
        .filter(|value| return !value.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            return String::from("HOME is not set, so the settings of the login cannot be found");
        })?;
    let folder = |name: &str, usual: &[&str]| -> PathBuf {
        return std::env::var_os(name)
            .filter(|value| return !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                return usual
                    .iter()
                    .fold(home.clone(), |path, part| return path.join(part));
            });
    };
    return Ok(Places {
        start_file: home.join(".bashrc"),
        hook: folder("XDG_DATA_HOME", &[".local", "share"])
            .join("monochromatic-dev")
            .join("before-enter")
            .join("before-a-command-without-a-prompt.bash"),
        settings: folder("XDG_CONFIG_HOME", &[".config"]).join("environment.d"),
    });
}

/// What:
/// The text of the setting.
/// Why:
/// systemd reads it,
/// and Plasma can be made to read the same file as shell code,
/// so it has to mean the same to both.
fn setting_text(hook: &Path) -> Result<String, String> {
    let path: &str = plain_path(hook)?;
    return Ok(format!(
        "# bash reads this file before a command that a program runs with bash -c, and before-enter checks it there.\n\
         # To take it out, type: before-enter init --no-shell\n\
         {VARIABLE}=\"{path}\"\n"
    ));
}

/// What:
/// Lends the path as text that means itself between double quotes.
/// Why:
/// systemd and the shells read other signs in there in different ways.
fn plain_path(hook: &Path) -> Result<&str, String> {
    return hook
        .to_str()
        .filter(|path| return !path.contains(['"', '\\', '$', '`', '\n']))
        .ok_or_else(|| {
            return format!(
                "{} has a character that the settings of the login cannot hold",
                hook.display()
            );
        });
}

/// What:
/// The start of the comment above our line in `~/.bashrc`.
/// Why:
/// The line is found again by it,
/// also when a later version writes another one.
const START_FILE_COMMENT: &str = "# before-enter checks commands that programs run with bash -c,";

/// What:
/// The comment and the line for `~/.bashrc`.
/// Why:
/// It does nothing in a terminal,
/// nothing in a script,
/// and nothing when the hook is gone.
fn start_file_block(hook: &Path) -> Result<String, String> {
    let path: &str = plain_path(hook)?;
    return Ok(format!(
        "{START_FILE_COMMENT} also when bash reads this file and not BASH_ENV. To take it out, type: before-enter init --no-shell\n\
         if [[ $- != *i* && -n ${{BASH_EXECUTION_STRING+x}} && -r \"{path}\" ]]; then . \"{path}\"; fi\n"
    ));
}

/// What:
/// The text with our block in front of the line that loads the hook for Enter,
/// or at the end when there is none.
/// Why:
/// The hook for Enter keeps what Enter did before,
/// so its line has to stay the last one.
fn with_our_block(
    text: &str,
    block: &str,
) -> String {
    let mut place: usize = text.len();
    let mut line_start: usize = 0;
    let mut comment_start: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        if !line.starts_with('#') && line.contains("before-enter init bash") {
            // The comment above belongs to the line.
            place = comment_start.unwrap_or(line_start);
            break;
        }
        comment_start = line.starts_with('#').then_some(line_start);
        line_start += line.len();
    }
    let (before, after) = text.split_at(place);
    let gap: &str = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    return format!("{before}{gap}{block}{after}");
}

/// What:
/// The text without our comment and the line under it.
/// Why:
/// Everything a person wrote stays as it was.
fn without_our_block(text: &str) -> String {
    let mut kept: String = String::new();
    let mut is_under_comment: bool = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with(START_FILE_COMMENT) {
            is_under_comment = true;
            continue;
        }
        if !is_under_comment {
            kept.push_str(line);
        }
        is_under_comment = false;
    }
    return kept;
}

/// What:
/// Reads a file,
/// and gives an empty text when it is not there.
/// Why:
/// A person without a start file gets one.
fn text_or_nothing(path: &Path) -> Result<String, String> {
    return match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(problem) if problem.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(problem) => Err(format!("cannot read {}: {problem}", path.display())),
    };
}

/// What:
/// Writes the start file in one step,
/// behind a link and with the rights it had.
/// Why:
/// A start file is often a link into a folder of settings,
/// and a link that was replaced by a file would cut that.
fn replace_start_file(
    path: &Path,
    text: &str,
) -> Result<(), String> {
    let real: PathBuf = fs::canonicalize(path).unwrap_or_else(|_| return path.to_path_buf());
    let rights = fs::metadata(&real)
        .map(|found| return found.permissions())
        .ok();
    let failed = |problem: std::io::Error| -> String {
        return format!("cannot write {}: {problem}", real.display());
    };
    let mut name: std::ffi::OsString = real.clone().into_os_string();
    name.push(format!(".new-{}", std::process::id()));
    let beside: PathBuf = PathBuf::from(name);
    let written = fs::write(&beside, text)
        .and_then(|()| {
            return rights.map_or(Ok(()), |rights| return fs::set_permissions(&beside, rights));
        })
        .and_then(|()| return fs::rename(&beside, &real));
    if let Err(problem) = written {
        // The first failure is the one to tell.
        let _ = fs::remove_file(&beside);
        return Err(failed(problem));
    }
    return Ok(());
}

/// What:
/// Finds a file beside ours that sets the variable as well.
/// Why:
/// The later one would win without a word,
/// and either the other hook or ours would be dead.
fn other_file_with_the_variable(settings: &Path) -> Result<Option<PathBuf>, String> {
    let entries = match fs::read_dir(settings) {
        Ok(entries) => entries,
        Err(problem) if problem.kind() == ErrorKind::NotFound => return Ok(None),
        Err(problem) => return Err(format!("cannot read {}: {problem}", settings.display())),
    };
    for entry in entries {
        let path: PathBuf = entry
            .map_err(|problem| return format!("cannot read {}: {problem}", settings.display()))?
            .path();
        let is_setting: bool = path
            .extension()
            .is_some_and(|ending| return ending == "conf");
        if !is_setting || path.ends_with(SETTING_NAME) {
            continue;
        }
        let text: String = fs::read_to_string(&path)
            .map_err(|problem| return format!("cannot read {}: {problem}", path.display()))?;
        let sets_it: bool = text.lines().any(|line| {
            return line
                .trim_start()
                .strip_prefix(VARIABLE)
                .is_some_and(|rest| return rest.starts_with('='));
        });
        if sets_it {
            return Ok(Some(path));
        }
    }
    return Ok(None);
}

/// What:
/// Writes a file when it does not hold this text yet,
/// and says whether it did.
/// Why:
/// A bash that starts meanwhile reads the old file or the new one and never half of it.
fn write_when_different(
    path: &Path,
    text: &str,
) -> Result<bool, String> {
    if fs::read_to_string(path).is_ok_and(|there| return there == text) {
        return Ok(false);
    }
    let failed = |problem: std::io::Error| -> String {
        return format!("cannot write {}: {problem}", path.display());
    };
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    let beside: PathBuf = path.with_extension(format!("new-{}", std::process::id()));
    fs::write(&beside, text).map_err(failed)?;
    if let Err(problem) = fs::rename(&beside, path) {
        // The first failure is the one to tell.
        let _ = fs::remove_file(&beside);
        return Err(failed(problem));
    }
    return Ok(true);
}

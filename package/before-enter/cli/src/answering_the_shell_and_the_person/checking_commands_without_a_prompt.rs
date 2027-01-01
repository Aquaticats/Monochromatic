//! What:
//! Switches the check on and off for commands that run without a prompt,
//! as `bash -c`,
//! `zsh -c`,
//! `fish -c` and `pwsh -Command` do.
//! Why:
//! No key is pressed for such a command,
//! so the hook for Enter never sees it.
//! Each shell reads some file before it,
//! and a line there reads a hook that stands in a file of its own:
//!
//! - zsh reads `.zshenv`,
//!   and not `.zshrc`.
//! - fish and PowerShell read the same start file as with a prompt.
//! - bash reads the file that `BASH_ENV` names,
//!   so a setting of the login names the hook to every program.
//!   It passes over that and reads `~/.bashrc` when its input is a socket and no shell is around it,
//!   as for a program on Node that was started from the desktop,
//!   so a line stands there as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function checkCommandsWithoutAPrompt(installed: readonly SettingsFile[], home: string): void;
//! function stopCheckingCommandsWithoutAPrompt(home: string): void;
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// A variable names a folder.
use std::ffi::OsString;

/// What:
/// The functions for files.
/// Why:
/// The hooks and the setting are written,
/// and the files beside them are read.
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
/// A start file and the shells that have one.
/// Why:
/// The package knows where each shell keeps its start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile, Shell } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    settings_files_of_shells::SettingsFile,
    the_shells::Shell as ShellWithAHook,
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
/// The shells,
/// as the rest of this program names them.
/// Why:
/// The text of a hook is asked for by it.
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
/// The start of the comment above our line in a start file.
/// Why:
/// The line is found again by it,
/// also when another version writes another one.
const START_FILE_COMMENT: &str = "# before-enter checks commands that programs run with ";

/// What:
/// Reads one variable of this program.
/// Why:
/// The package asks for the folders a person has moved.
fn variable(name: &str) -> Option<OsString> {
    return std::env::var_os(name);
}

/// What:
/// What differs between the shells.
/// Why:
/// Everything else here is the same for each of them.
struct Words {
    /// The shell as the rest of this program names it.
    shell: Shell,
    /// The ending of a file in its language.
    ending: &'static str,
    /// How a program runs one command with it.
    call: &'static str,
}

/// What:
/// Looks up what differs for a shell.
/// Why:
/// The package has a type of its own for shells.
fn words_for(shell: ShellWithAHook) -> Words {
    return match shell {
        ShellWithAHook::Bash => Words {
            shell: Shell::Bash,
            ending: "bash",
            call: "bash -c",
        },
        ShellWithAHook::Zsh => Words {
            shell: Shell::Zsh,
            ending: "zsh",
            call: "zsh -c",
        },
        ShellWithAHook::Fish => Words {
            shell: Shell::Fish,
            ending: "fish",
            call: "fish -c",
        },
        ShellWithAHook::Pwsh => Words {
            shell: Shell::Pwsh,
            ending: "ps1",
            call: "pwsh -Command",
        },
    };
}

/// What:
/// Writes the hook of every installed shell and the line that reads it,
/// and says what it changed.
/// Why:
/// The hook is written first,
/// so nothing ever names a file that is not there.
pub fn check_commands_without_a_prompt(
    installed: &[SettingsFile],
    home: &Path,
) -> Result<(), String> {
    // The hooks look into `/proc`, and only systemd reads the folder of settings.
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    let mut has_changed: bool = false;
    let mut problem: Option<String> = None;
    for start in installed {
        let words: Words = words_for(start.shell);
        if start.shell == ShellWithAHook::Bash
            && let Some(other) = other_file_with_the_variable(&folder_of_settings(home))?
        {
            // The other shells are still worth checking.
            problem = Some(format!(
                "{} already sets {VARIABLE}, and bash reads only one such file; \
                 take it out there, or leave commands without a prompt unchecked in bash",
                other.display()
            ));
            continue;
        }
        let hook: PathBuf = hook_file(home, &words);
        write_when_different(&hook, hook_text_without_a_prompt(words.shell))?;
        if start.shell == ShellWithAHook::Bash {
            let setting: PathBuf = folder_of_settings(home).join(SETTING_NAME);
            if write_when_different(&setting, &setting_text(&hook)?)? {
                has_changed = true;
                println!(
                    "{}: from your next login on, commands that programs run with {} are checked too.",
                    shown(&setting, home),
                    words.call
                );
            }
        }
        let block: String = start_file_block(start.shell, &words, &hook)?;
        for path in files_read_without_a_prompt(start.shell, home)? {
            let text: String = text_or_nothing(&path)?;
            if text.contains(&block) {
                continue;
            }
            // A line of another version goes first, so there is never more than one.
            replace_start_file(
                &path,
                &with_our_block(start.shell, &without_our_block(&text), &block),
            )?;
            has_changed = true;
            println!(
                "{}: commands that programs run with {} are checked too.",
                shown(&path, home),
                words.call
            );
        }
    }
    if has_changed {
        println!("Nobody can be asked there, so a command that a rule holds does not run.");
    }
    return problem.map_or(Ok(()), Err);
}

/// What:
/// Takes the lines and the setting away and then the hooks.
/// Why:
/// In this order nothing names a file that is gone.
/// Programs that run already keep the variable,
/// and bash passes over a file that is not there.
/// A shell that was removed from the computer can have left its start file,
/// so this looks at all of them.
pub fn stop_checking_commands_without_a_prompt(home: &Path) -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    for shell in ShellWithAHook::ALL {
        for path in files_read_without_a_prompt(shell, home)? {
            let text: String = text_or_nothing(&path)?;
            let without: String = without_our_block(&text);
            if without == text {
                continue;
            }
            // A file that holds nothing else was made for this line.
            if without.is_empty() && !path.is_symlink() {
                remove_when_there(&path)?;
            } else {
                replace_start_file(&path, &without)?;
            }
            println!("The line in {} is gone.", shown(&path, home));
        }
    }
    let setting: PathBuf = folder_of_settings(home).join(SETTING_NAME);
    let hooks = ShellWithAHook::ALL
        .into_iter()
        .map(|shell| return hook_file(home, &words_for(shell)));
    for path in std::iter::once(setting).chain(hooks) {
        if remove_when_there(&path)? {
            println!("{} is gone.", shown(&path, home));
        }
    }
    return Ok(());
}

/// What:
/// Writes a path the way a person would type it.
/// Why:
/// The package writes the paths of start files like this,
/// and both stand below each other.
fn shown(
    path: &Path,
    home: &Path,
) -> String {
    return path.strip_prefix(home).map_or_else(
        |_| return path.display().to_string(),
        |rest| return format!("~/{}", rest.display()),
    );
}

/// What:
/// A folder that a variable can move.
/// Why:
/// The standard for these folders says that an empty variable counts as not set.
fn folder(
    name: &str,
    usual: PathBuf,
) -> PathBuf {
    return variable(name)
        .filter(|value| return !value.is_empty())
        .map_or(usual, PathBuf::from);
}

/// What:
/// The folder with the variables of the login.
/// Why:
/// systemd reads it once at the login.
fn folder_of_settings(home: &Path) -> PathBuf {
    return folder("XDG_CONFIG_HOME", home.join(".config")).join("environment.d");
}

/// What:
/// The file with the hook of a shell.
/// Why:
/// It is data of this program and no setting of the person.
fn hook_file(
    home: &Path,
    words: &Words,
) -> PathBuf {
    return folder("XDG_DATA_HOME", home.join(".local").join("share"))
        .join("monochromatic-dev")
        .join("before-enter")
        .join(format!(
            "before-a-command-without-a-prompt.{}",
            words.ending
        ));
}

/// What:
/// The files that a shell reads before a command it was started for.
/// Why:
/// zsh reads `.zshenv` in the home folder,
/// or in the folder that `ZDOTDIR` names when the program that started zsh had the variable.
/// A person often sets it in the first of these files,
/// so some programs have it and others do not,
/// and the line has to stand in both.
fn files_read_without_a_prompt(
    shell: ShellWithAHook,
    home: &Path,
) -> Result<Vec<PathBuf>, String> {
    if shell == ShellWithAHook::Zsh {
        let mut files: Vec<PathBuf> = vec![home.join(".zshenv")];
        let moved: PathBuf = folder("ZDOTDIR", home.to_path_buf()).join(".zshenv");
        if !files.contains(&moved) {
            files.push(moved);
        }
        return Ok(files);
    }
    return shell
        .start_file(home, variable)
        .map(|path| return vec![path])
        .map_err(|problem| {
            return format!(
                "the start file of {} cannot be found: {problem}",
                shell.name()
            );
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
                "{} has a character that a start file cannot hold in quotes",
                hook.display()
            );
        });
}

/// What:
/// The comment and the line for a start file.
/// Why:
/// The line does nothing when the hook is gone,
/// and in a terminal and a script the hook itself does nothing.
fn start_file_block(
    shell: ShellWithAHook,
    words: &Words,
    hook: &Path,
) -> Result<String, String> {
    let path: &str = plain_path(hook)?;
    let line: String = match shell {
        ShellWithAHook::Bash => {
            format!(
                "if [[ -n ${{BASH_EXECUTION_STRING+x}} && -r \"{path}\" ]]; then . \"{path}\"; fi"
            )
        }
        ShellWithAHook::Zsh => {
            format!(
                "if [[ -n ${{ZSH_EXECUTION_STRING+x}} && -r \"{path}\" ]]; then . \"{path}\"; fi"
            )
        }
        ShellWithAHook::Fish => format!("test -r \"{path}\"; and source \"{path}\""),
        ShellWithAHook::Pwsh => {
            format!("if (Test-Path -LiteralPath \"{path}\") {{ . \"{path}\" }}")
        }
    };
    return Ok(format!(
        "{START_FILE_COMMENT}{}. To take it out, type: before-enter init --no-shell\n{line}\n",
        words.call
    ));
}

/// What:
/// The text with our block in front of the line that loads the hook for Enter,
/// or at the end when there is none.
/// Why:
/// The hook for Enter keeps what Enter did before,
/// so its line has to stay the last one.
fn with_our_block(
    shell: ShellWithAHook,
    text: &str,
    block: &str,
) -> String {
    let start_of_the_other: String = format!("before-enter init {}", shell.name());
    let mut place: usize = text.len();
    let mut line_start: usize = 0;
    let mut comment_start: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        if !line.starts_with('#') && line.contains(&start_of_the_other) {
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
/// Removes a file and says whether there was one.
/// Why:
/// A second run has nothing to tell.
fn remove_when_there(path: &Path) -> Result<bool, String> {
    return match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(problem) if problem.kind() == ErrorKind::NotFound => Ok(false),
        Err(problem) => Err(format!("cannot remove {}: {problem}", path.display())),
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
    if let Some(parent) = real.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    let mut name: OsString = real.clone().into_os_string();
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

//! What:
//! Finds where the hook and the setting stand for each shell.
//! Why:
//! Each shell reads its start file from a place of its own,
//! and the standard lets a variable move that place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function wordsFor(shell: Shell): Words;
//! function hookFile(home: string, words: Words): string;
//! function folderOfSettings(home: string): string;
//! function filesReadWithoutAPrompt(shell: Shell, home: string): string[];
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// A variable names a folder.
use std::ffi::OsString;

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
use monochromatic_putting_a_hook_into_every_shell::the_shells::Shell as ShellWithAHook;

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
pub(crate) const VARIABLE: &str = "BASH_ENV";

/// What:
/// The name of our file in `environment.d`.
/// Why:
/// The files there are read in the order of their names,
/// and a person has to see whose it is.
pub(crate) const SETTING_NAME: &str = "60-monochromatic-before-enter.conf";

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
pub(crate) struct Words {
    /// The shell as the rest of this program names it.
    pub(crate) shell: Shell,
    /// The ending of a file in its language.
    pub(crate) ending: &'static str,
    /// How a program runs one command with it.
    pub(crate) call: &'static str,
}

/// What:
/// Looks up what differs for a shell.
/// Why:
/// The package has a type of its own for shells.
pub(crate) fn words_for(shell: ShellWithAHook) -> Words {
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
/// Writes a path the way a person would type it.
/// Why:
/// The package writes the paths of start files like this,
/// and both stand below each other.
pub(crate) fn shown(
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
pub(crate) fn folder_of_settings(home: &Path) -> PathBuf {
    return folder("XDG_CONFIG_HOME", home.join(".config")).join("environment.d");
}

/// What:
/// The file with the hook of a shell.
/// Why:
/// It is data of this program and no setting of the person.
pub(crate) fn hook_file(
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
pub(crate) fn files_read_without_a_prompt(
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

//! What:
//! Whether something else could start when a person types `secret`.
//! Why:
//! A shell takes the first program of that name along PATH.
//! In many setups folders of the person come first there,
//! and any of their programs can put something into those.
//! A false `secret` would get the next value that is typed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function whatComesFirst(searchPath: string): string | undefined;
//! ```

/// What:
/// Text of the system.
/// Why:
/// PATH and the name of the shell come in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsStr;

/// What:
/// Files.
/// Why:
/// A link counts as the program it leads to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The types for paths.
/// Why:
/// PATH is a list of folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Asking Linux whether this program may do something with a file.
/// Why:
/// What this program may write,
/// every other program of the person may write too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { accessSync, constants } from 'node:fs';
/// ```
use rustix::fs::{
    Access,
    access,
};

/// What:
/// Where the installed command is.
/// Why:
/// It is the only right one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::COMMAND;

/// What:
/// Says in words what is wrong with the order of the folders in PATH,
/// and which line puts it right.
/// Nothing comes back when the order is good.
/// Why:
/// `secret doctor` shows it.
/// fish has a command for this,
/// PowerShell has a spelling of its own for the variable,
/// and each shell reads another file when it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrongOrder(searchPath: string, shell: string): string | undefined
/// ```
pub fn wrong_order(
    search_path: &OsStr,
    shell: &OsStr,
) -> Option<String> {
    let command: &Path = Path::new(COMMAND);
    let right: &Path = command.parent()?;
    let folder: PathBuf = what_comes_first(search_path, command, programs_can_change)?;
    let name: Option<&str> = Path::new(shell)
        .file_name()
        .and_then(|file| return file.to_str());
    let first: std::path::Display<'_> = right.display();
    let line: String = match name {
        Some("fish") => {
            format!("~/.config/fish/config.fish: fish_add_path --path --prepend --move {first}")
        }
        Some("pwsh") => format!("the file named by $PROFILE: $env:PATH = \"{first}:$env:PATH\""),
        Some("bash") => format!("~/.bashrc: PATH=\"{first}:$PATH\""),
        Some("zsh") => format!("~/.zshrc: PATH=\"{first}:$PATH\""),
        _ => format!("the file that your shell reads when it starts: PATH=\"{first}:$PATH\""),
    };
    return Some(format!(
        "PATH: {} comes before {}, and any of your programs can put a false secret there, which would get what you type; to change that, add this at the end of {line}",
        folder.display(),
        right.display()
    ));
}

/// What:
/// The first folder in PATH that others can change and that comes before the right command.
/// `can_change` decides which folders those are.
/// Why:
/// When the right command comes first,
/// nothing behind it matters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatComesFirst(searchPath: string, command: string, canChange: (folder: string) => boolean): string | undefined
/// ```
fn what_comes_first(
    search_path: &OsStr,
    command: &Path,
    can_change: fn(&Path) -> bool,
) -> Option<PathBuf> {
    let name: &OsStr = command.file_name()?;
    for folder in std::env::split_paths(search_path) {
        if is_the_same(&folder.join(name), command) {
            return None;
        }
        if can_change(&folder) {
            return Some(folder);
        }
    }
    return None;
}

/// What:
/// Whether both paths lead to the same file.
/// Why:
/// On some systems one folder has two names,
/// such as `/bin` and `/usr/bin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheSame = (one: string, other: string) => realpathSync(one) === realpathSync(other);
/// ```
fn is_the_same(
    one: &Path,
    other: &Path,
) -> bool {
    return match (fs::canonicalize(one), fs::canonicalize(other)) {
        (Ok(first), Ok(second)) => first == second,
        _ => false,
    };
}

/// What:
/// Whether a program of this person can put something into a folder,
/// or put another folder in its place.
/// Why:
/// For the second one,
/// a folder further up is enough.
/// A folder that is missing can be made in the same way.
/// A name that does not start at the top depends on where the person is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsCanChange(folder: string): boolean
/// ```
fn programs_can_change(folder: &Path) -> bool {
    if !folder.is_absolute() {
        return true;
    }
    let real: PathBuf = fs::canonicalize(folder).unwrap_or_else(|_| return folder.to_path_buf());
    for place in folder.ancestors().chain(real.ancestors()) {
        if access(place, Access::WRITE_OK).is_ok() {
            return true;
        }
    }
    return false;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // whether_another_secret_comes_first.unit.test.ts
/// ```
#[cfg(test)]
#[path = "whether_another_secret_comes_first_tests.rs"]
mod tests;

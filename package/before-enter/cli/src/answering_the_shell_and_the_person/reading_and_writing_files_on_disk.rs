//! What:
//! Reads,
//! writes and removes the files that switch the check on and off.
//! Why:
//! A file must never be half written,
//! and a start file is often a link whose rights must stay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function textOrNothing(path: string): string;
//! function removeWhenThere(path: string): boolean;
//! function replaceStartFile(path: string, text: string): void;
//! function otherFileWithTheVariable(settings: string): string | undefined;
//! function writeWhenDifferent(path: string, text: string): boolean;
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// The name of the new file beside the start file carries a number.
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
/// The variable the settings set,
/// and the name of our file among them.
/// Why:
/// Another file setting the same variable would win without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SETTING_NAME, VARIABLE } from './where_the_hook_and_the_setting_live.ts';
/// ```
use crate::answering_the_shell_and_the_person::where_the_hook_and_the_setting_live::{
    SETTING_NAME,
    VARIABLE,
};

/// What:
/// Reads a file,
/// and gives an empty text when it is not there.
/// Why:
/// A person without a start file gets one.
pub(crate) fn text_or_nothing(path: &Path) -> Result<String, String> {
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
pub(crate) fn remove_when_there(path: &Path) -> Result<bool, String> {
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
pub(crate) fn replace_start_file(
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
pub(crate) fn other_file_with_the_variable(settings: &Path) -> Result<Option<PathBuf>, String> {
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
pub(crate) fn write_when_different(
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

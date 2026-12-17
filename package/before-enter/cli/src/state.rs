//! What:
//! Remembers which rule-file mistakes were already reported for each shell.
//! Why:
//! Each mistake is reported once for each shell and again when a file changes;
//! nothing typed is ever stored.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function newMistakes(program: CompiledProgram, shell: Shell): Mistake[];
//! ```

/// Imports a dependency this module uses.
use std::collections::HashSet;
/// Imports a dependency this module uses.
use std::fs;
/// Imports a dependency this module uses.
use std::path::PathBuf;

/// Imports a dependency this module uses.
use crate::rule_compile::CompiledProgram;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::content_hash;
/// Imports a dependency this module uses.
use crate::shell::Shell;
/// Imports a dependency this module uses.
use crate::shell::shell_name;

/// What:
/// The directory holding one state file per shell.
/// Why:
/// XDG_STATE_HOME keeps the state out of the config folder and out of the repository.
fn state_directory() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME")
        && !xdg.is_empty()
    {
        return Some(
            PathBuf::from(xdg)
                .join("monochromatic-dev")
                .join("before-enter"),
        );
    }
    let home: std::ffi::OsString = std::env::var_os("HOME")?;
    return Some(
        PathBuf::from(home)
            .join(".local")
            .join("state")
            .join("monochromatic-dev")
            .join("before-enter"),
    );
}

/// What:
/// One mistake's identity:
/// its file hash,
/// place and message hash.
/// Why:
/// A compact key lets an unchanged mistake stay silent while a changed file or a new mistake reports again.
fn mistake_key(
    program: &CompiledProgram,
    mistake: &Mistake,
) -> Option<String> {
    let meta = program.metas.get(mistake.place.file)?;
    let message_hash: u64 = content_hash(mistake.message.as_bytes());
    return Some(format!(
        "{}\t{:016x}\t{}\t{}\t{:016x}",
        meta.path.display(),
        meta.hash,
        mistake.place.line,
        mistake.place.column,
        message_hash
    ));
}

/// What:
/// Reads the previously reported mistake keys for one shell.
/// Why:
/// An unchanged mistake is suppressed on the next check.
fn read_state(path: &PathBuf) -> HashSet<String> {
    let mut keys: HashSet<String> = HashSet::new();
    let Ok(text) = fs::read_to_string(path) else {
        return keys;
    };
    for line in text.lines() {
        if !line.is_empty() {
            keys.insert(line.to_string());
        }
    }
    return keys;
}

/// What:
/// Writes the currently reported mistake keys for one shell.
/// Why:
/// The next check compares against this set;
/// a write failure only makes mistakes repeat.
fn write_state(
    path: &PathBuf,
    keys: &HashSet<String>,
) {
    let Some(directory) = path.parent() else {
        return;
    };
    if fs::create_dir_all(directory).is_err() {
        return;
    }
    let mut sorted: Vec<&String> = keys.iter().collect();
    sorted.sort();
    let mut text: String = String::new();
    for key in sorted {
        text.push_str(key);
        text.push('\n');
    }
    let _ = fs::write(path, text);
}

/// What:
/// Filters the program's mistakes to those not yet reported in this shell's state file.
/// Why:
/// The hook runs for every submitted line,
/// but a mistake prints once per shell until its file changes.
pub fn new_mistakes(
    program: &CompiledProgram,
    shell: Shell,
) -> Vec<Mistake> {
    let Some(directory) = state_directory() else {
        return program.mistakes.clone();
    };
    let state_path: PathBuf = directory.join(format!("{}.state", shell_name(shell)));
    let previous: HashSet<String> = read_state(&state_path);
    let mut current: HashSet<String> = HashSet::new();
    let mut fresh: Vec<Mistake> = Vec::new();
    for mistake in &program.mistakes {
        match mistake_key(program, mistake) {
            Some(key) => {
                if !previous.contains(&key) {
                    fresh.push(mistake.clone());
                }
                current.insert(key);
            }
            None => fresh.push(mistake.clone()),
        }
    }
    write_state(&state_path, &current);
    return fresh;
}

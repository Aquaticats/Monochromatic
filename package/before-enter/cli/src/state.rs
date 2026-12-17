//! What:
//! Remembers which rule files were already reported for each shell, keyed by the file's content hash.
//! Why:
//! Each mistake is reported once for each shell and again when a file changes; nothing typed is ever stored.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function newMistakes(program: CompiledProgram, shell: Shell): Mistake[];
//! ```

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::rule_compile::CompiledProgram;
use crate::rule_source::Mistake;
use crate::shell::Shell;
use crate::shell::shell_name;

/// What:
/// The directory holding one state file per shell.
/// Why:
/// XDG_STATE_HOME keeps the state out of the config folder and out of the repository.
fn state_directory() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("monochromatic-dev").join("before-enter"));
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
/// Reads the previous hash per file path for one shell.
/// Why:
/// An unchanged file suppresses its mistakes on the next check.
fn read_state(path: &PathBuf) -> HashMap<String, u64> {
    let mut map: HashMap<String, u64> = HashMap::new();
    let Ok(text) = fs::read_to_string(path) else {
        return map;
    };
    for line in text.lines() {
        let Some((hash_text, file_path)) = line.split_once('\t') else {
            continue;
        };
        if let Ok(hash) = u64::from_str_radix(hash_text, 16) {
            map.insert(file_path.to_string(), hash);
        }
    }
    return map;
}

/// What:
/// Writes the current hash per file path for one shell.
/// Why:
/// The next check sees whether each file changed; a write failure only makes mistakes repeat.
fn write_state(path: &PathBuf, hashes: &HashMap<String, u64>) {
    let Some(directory) = path.parent() else {
        return;
    };
    if fs::create_dir_all(directory).is_err() {
        return;
    }
    let mut keys: Vec<&String> = hashes.keys().collect();
    keys.sort();
    let mut text: String = String::new();
    for key in keys {
        if let Some(hash) = hashes.get(key) {
            text.push_str(&format!("{hash:016x}\t{key}\n"));
        }
    }
    let _ = fs::write(path, text);
}

/// What:
/// Filters the program's mistakes to those whose file is new or changed for this shell.
/// Why:
/// The hook runs for every submitted line, but a mistake is printed once per shell until its file changes.
pub fn new_mistakes(program: &CompiledProgram, shell: Shell) -> Vec<Mistake> {
    let Some(directory) = state_directory() else {
        return program.mistakes.clone();
    };
    let state_path: PathBuf = directory.join(format!("{}.state", shell_name(shell)));
    let previous: HashMap<String, u64> = read_state(&state_path);
    let mut current: HashMap<String, u64> = HashMap::new();
    for meta in &program.metas {
        current.insert(meta.path.display().to_string(), meta.hash);
    }
    let fresh: Vec<Mistake> = program
        .mistakes
        .iter()
        .filter(|mistake| {
            let Some(meta) = program.metas.get(mistake.place.file) else {
                return true;
            };
            let key: String = meta.path.display().to_string();
            return previous.get(&key) != Some(&meta.hash);
        })
        .cloned()
        .collect();
    write_state(&state_path, &current);
    return fresh;
}

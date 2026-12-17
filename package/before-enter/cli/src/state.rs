//! What:
//! Remembers which rule-file mistakes were already reported for each shell
//! and each shell session.
//! Why:
//! Each mistake is reported once for each shell session and again when a file changes;
//! nothing typed is ever stored,
//! and ended sessions' entries are dropped so the state never grows with the number of sessions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function newMistakes(program: CompiledProgram, shell: Shell, session?: string): Mistake[];
//! ```

/// Imports a dependency this module uses.
use std::collections::HashMap;
/// Imports a dependency this module uses.
use std::collections::HashSet;
/// Imports a dependency this module uses.
use std::fs;
/// Imports a dependency this module uses.
use std::os::unix::process::parent_id;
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
/// The identifier of the shell session that ran this check.
/// Why:
/// The hook passes the shell's own token;
/// a direct run uses its parent process id,
/// which stays the same for one shell and changes with the shell.
fn session_token(session: Option<&str>) -> String {
    if let Some(value) = session
        && !value.is_empty()
    {
        return value
            .chars()
            .map(|character| {
                return if character.is_whitespace() || character.is_control() {
                    '_'
                } else {
                    character
                };
            })
            .collect();
    }
    return format!("ppid-{}", parent_id());
}

/// What:
/// The process id at the start of a hook's session token.
/// Why:
/// A token shaped `pid-random` lets a later check drop entries of ended sessions.
fn token_process_id(token: &str) -> Option<u32> {
    let prefix: &str = token.split('-').next()?;
    if prefix.is_empty() || !prefix.bytes().all(|byte| return byte.is_ascii_digit()) {
        return None;
    }
    return prefix.parse::<u32>().ok();
}

/// What:
/// Whether another session's token still names a running process.
/// Why:
/// Dropping ended sessions keeps the state file from growing with every shell ever opened.
fn token_is_alive(token: &str) -> bool {
    let Some(pid) = token_process_id(token) else {
        return false;
    };
    return PathBuf::from(format!("/proc/{pid}")).exists();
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
/// Reads the state file into one key set per session token.
/// Why:
/// Each shell session suppresses only the mistakes it already reported.
fn read_state(path: &PathBuf) -> HashMap<String, HashSet<String>> {
    let mut sessions: HashMap<String, HashSet<String>> = HashMap::new();
    let Ok(text) = fs::read_to_string(path) else {
        return sessions;
    };
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let Some((token, key)) = line.split_once('\t') else {
            continue;
        };
        sessions
            .entry(token.to_string())
            .or_default()
            .insert(key.to_string());
    }
    return sessions;
}

/// What:
/// Writes the live sessions' reported mistake keys to one shell's state file.
/// Why:
/// The next check compares against this map;
/// a write failure only makes mistakes repeat.
fn write_state(
    path: &PathBuf,
    sessions: &HashMap<String, HashSet<String>>,
) {
    let Some(directory) = path.parent() else {
        return;
    };
    if fs::create_dir_all(directory).is_err() {
        return;
    }
    let mut tokens: Vec<&String> = sessions.keys().collect();
    tokens.sort();
    let mut text: String = String::new();
    for token in tokens {
        let mut keys: Vec<&String> = sessions
            .get(token)
            .map(|set| return set.iter().collect())
            .unwrap_or_default();
        keys.sort();
        for key in keys {
            text.push_str(token);
            text.push('\t');
            text.push_str(key);
            text.push('\n');
        }
    }
    let _ = fs::write(path, text);
}

/// What:
/// Filters the program's mistakes to those not yet reported in this shell session.
/// Why:
/// The hook runs for every submitted line,
/// but a mistake prints once per shell session until its file changes.
pub fn new_mistakes(
    program: &CompiledProgram,
    shell: Shell,
    session: Option<&str>,
) -> Vec<Mistake> {
    let Some(directory) = state_directory() else {
        return program.mistakes.clone();
    };
    let current_token: String = session_token(session);
    let state_path: PathBuf = directory.join(format!("{}.state", shell_name(shell)));
    let mut sessions: HashMap<String, HashSet<String>> = read_state(&state_path);
    sessions.retain(|token, _| return token == &current_token || token_is_alive(token));
    let previous: HashSet<String> = sessions.remove(&current_token).unwrap_or_default();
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
    if !current.is_empty() {
        sessions.insert(current_token, current);
    }
    write_state(&state_path, &sessions);
    return fresh;
}

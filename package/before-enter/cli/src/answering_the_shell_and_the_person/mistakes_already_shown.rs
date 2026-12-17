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

/// What:
/// A table that finds a value by its key,
/// like a TS `Map`;
/// its sibling `BTreeMap` also keeps the keys sorted.
/// Why:
/// Keeps apart what each open shell session was told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HashMap } from 'std/collections';
/// ```
use std::collections::HashMap;

/// What:
/// A set in which each value is there once,
/// like a TS `Set`.
/// Why:
/// The only question is whether a mistake was told before,
/// never in which order.
use std::collections::HashSet;

/// What:
/// The part of the standard library that reads and writes files.
/// Why:
/// This program runs once for each Enter,
/// so what it remembers has to be in a file.
use std::fs;

/// What:
/// A function that gives the process number of the program that started this one.
/// Why:
/// When `check` is run without a session token,
/// the program that started it stands for the session.
use std::os::unix::process::parent_id;

/// What:
/// A file path that this code owns;
/// its sibling `Path` is only lent.
/// Why:
/// The path of that file is put together from the home folder and the name of the shell.
use std::path::PathBuf;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Each shell has a file of its own.
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that gives a shell's name as text.
/// Why:
/// The file is named after the shell.
use crate::reading_shell_text::shell_names::shell_name;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Those a session was not told yet are given back to be shown.
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A function that makes a number from bytes,
/// the same one for the same bytes.
/// Why:
/// A mistake is remembered by a number made from its text,
/// so no text of a rule is stored.
use crate::reading_rule_files::json_values_with_their_places::content_hash;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// It has the mistakes,
/// and for each file a number that changes when the file is edited.
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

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

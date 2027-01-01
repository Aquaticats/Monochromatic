//! What:
//! `chromapm fetch status [--folder <folder>]` prints each tool a background install is fetching,
//! with its state and failure cause,
//! and whether the record's worker still holds the record;
//! the hidden `chromapm fetch worker --record <file>` runs the worker process.
//! Why:
//! The synchronous face of `install --background` returns before any download,
//! so people read the worker's progress and failure through this verb.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function fetchVerb(matches: ParsedArgs, env: EnvMap): number
//! ```

/// Imports `ArgMatches` from `clap`.
use clap::ArgMatches;
/// Imports the Unix descriptor types the inherited lock is read through.
#[cfg(unix)]
use std::os::fd::{
    AsFd,
    OwnedFd,
};
/// Imports `Path` and `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the record read,
/// path and state words from `super::super::fetch_record`.
use super::super::fetch_record::{
    FetchRelink,
    FetchState,
    fetch_record_path,
    read_fetch_record,
    relink_state_word,
    state_word,
};
/// Imports the record lock check from `super::super::fetch_scheduling`.
use super::super::fetch_scheduling::record_lock_is_held;
/// Imports the worker entry point.
use super::super::fetch_worker::run_fetch_worker;
/// Imports `load_agreeing` from `super::super::load`.
use super::super::load::load_agreeing;
/// Imports `lock_digest` from `super::super::lock`.
use super::super::lock::lock_digest;
/// Imports `EnvMap`,
/// `Scope` and `resolve_scope` from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
    resolve_scope,
};
/// Imports the error printer and starting directory from the sibling module.
use super::what_every_verb_prints::{
    report,
    start_directory,
};

/// Renders one tool's status line.
fn tool_line(
    id: &str,
    version: &str,
    state: FetchState,
    cause: Option<&str>,
    lock_held: bool,
) -> String {
    if matches!(state, FetchState::Waiting | FetchState::Downloading) && !lock_held {
        return format!(
            "chromapm fetch: {id} {version}: the worker ended before it was done; the next chromapm install tries again\n"
        );
    }
    let word: &str = state_word(state);
    if state == FetchState::Failed {
        return format!(
            "chromapm fetch: {id} {version}: {word}: {}\n",
            cause.unwrap_or("no cause was recorded")
        );
    }
    return format!("chromapm fetch: {id} {version}: {word}\n");
}

/// Renders the copied folder relink's status line.
fn relink_line(
    relink: &FetchRelink,
    lock_held: bool,
) -> String {
    if matches!(relink.state, FetchState::Waiting | FetchState::Downloading) && !lock_held {
        return String::from(
            "chromapm fetch: relinking packages: the worker ended before it was done; the next chromapm install tries again\n",
        );
    }
    let word: &str = relink_state_word(relink.state);
    if relink.state == FetchState::Failed {
        return format!(
            "chromapm fetch: relinking packages: {word}: {}\n",
            relink.cause.as_deref().unwrap_or("no cause was recorded")
        );
    }
    return format!("chromapm fetch: relinking packages: {word}\n");
}

/// Takes the worker's inherited record lock from standard input on Unix.
#[cfg(unix)]
fn lock_from_standard_input() -> Result<Option<std::fs::File>, ToolchainError> {
    let fd: OwnedFd = match std::io::stdin().as_fd().try_clone_to_owned() {
        Ok(fd) => fd,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot hold the fetch record lock from standard input: {error}"
            )));
        }
    };
    return Ok(Some(std::fs::File::from(fd)));
}

/// Other systems reopen the lock,
/// as they cannot inherit it as standard input.
#[cfg(not(unix))]
fn lock_from_standard_input() -> Result<Option<std::fs::File>, ToolchainError> {
    return Ok(None);
}

/// What:
/// Runs `fetch status` in the scope its `--folder` or `--global` names.
/// Why:
/// A missing record answers with one sentence and exit 0,
/// and every tool in the record gets its own state line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fetchStatusVerb(matches: ArgMatches, env: EnvMap): number
/// ```
fn fetch_status_verb(
    matches: &ArgMatches,
    env: &EnvMap,
) -> i32 {
    let global: bool = matches.get_flag("global");
    let start: PathBuf = match matches.get_one::<String>("folder") {
        Some(folder) => PathBuf::from(folder),
        None => start_directory(),
    };
    let scope: Scope = match resolve_scope(global, &start, env) {
        Ok(found) => found,
        Err(error) => return report(&error),
    };
    let lock = match load_agreeing(&scope) {
        Ok((_plan, lock)) => lock,
        Err(error) => return report(&error),
    };
    let record_path = fetch_record_path(&scope, &lock_digest(&lock));
    let Some(record) = read_fetch_record(&record_path) else {
        crate::notices::report_line(&format!(
            "chromapm fetch: nothing is being fetched in {}",
            crate::a_path_in_a_printed_line::shown_in_a_sentence(&scope.root)
        ));
        return 0;
    };
    let lock_held: bool = match record_lock_is_held(&record_path) {
        Ok(held) => held,
        Err(error) => return report(&error),
    };
    let mut text: String = String::new();
    for tool in &record.tools {
        text.push_str(&tool_line(
            &tool.id,
            &tool.version,
            tool.state,
            tool.cause.as_deref(),
            lock_held,
        ));
    }
    if let Some(relink) = &record.relink {
        text.push_str(&relink_line(relink, lock_held));
    }
    // What: the line that tells a caller whether the worker still holds the record.
    // Why: a failed or killed record stays after its worker ended, so the task states alone
    //      cannot tell a running worker from an ended one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text += lock_held ? 'chromapm fetch: worker is running\n' : 'chromapm fetch: no worker is running\n';
    // ```
    text.push_str(match lock_held {
        true => "chromapm fetch: worker is running\n",
        false => "chromapm fetch: no worker is running\n",
    });
    crate::notices::report(&text);
    return 0;
}

/// What:
/// Runs the `fetch` verb and its subcommands.
/// Why:
/// The worker subcommand needs no scope and starts before scope resolution;
/// `status` resolves its own scope from `--folder`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fetchVerb(matches: ParsedArgs, env: EnvMap): number
/// ```
pub(super) fn fetch_verb(
    matches: &ArgMatches,
    env: &EnvMap,
) -> i32 {
    let Some((name, sub)) = matches.subcommand() else {
        return report(&ToolchainError::config(
            "fetch needs a subcommand named status",
        ));
    };
    return match name {
        "status" => fetch_status_verb(sub, env),
        "worker" => {
            let Some(record) = sub.get_one::<String>("record") else {
                return report(&ToolchainError::config("fetch worker needs --record"));
            };
            let lock = match lock_from_standard_input() {
                Ok(lock) => lock,
                Err(error) => return report(&error),
            };
            return run_fetch_worker(Path::new(record), env, lock);
        }
        other => report(&ToolchainError::config(format!(
            "unknown fetch subcommand {other}"
        ))),
    };
}

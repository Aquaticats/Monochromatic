//! What:
//! `chromapm fetch status [--folder <folder>]` prints each tool a background install is fetching,
//! with its state and failure cause;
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
/// Imports `Path` and `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the record read and the path helper from `super::super::fetch_record`.
use super::super::fetch_record::{
    FetchState,
    read_fetch_record,
    state_word,
};
/// Imports the worker entry point and the record path helper.
use super::super::fetch_worker::{
    record_path_for,
    run_fetch_worker,
};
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
) -> String {
    let word: &str = state_word(state);
    if state == FetchState::Failed {
        return format!(
            "chromapm fetch: {id} {version}: {word}: {}\n",
            cause.unwrap_or("no cause was recorded")
        );
    }
    return format!("chromapm fetch: {id} {version}: {word}\n");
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
    let record_path = record_path_for(&scope, &lock_digest(&lock));
    let Some(record) = read_fetch_record(&record_path) else {
        crate::notices::report_line(&format!(
            "chromapm fetch: nothing is being fetched in {}",
            crate::a_path_in_a_printed_line::shown_in_a_sentence(&scope.root)
        ));
        return 0;
    };
    let mut text: String = String::new();
    for tool in &record.tools {
        text.push_str(&tool_line(
            &tool.id,
            &tool.version,
            tool.state,
            tool.cause.as_deref(),
        ));
    }
    if record.next_attempt_unix_seconds > 0 {
        let now: u64 = super::super::fetch_record::unix_now_seconds();
        let remaining: u64 = record.next_attempt_unix_seconds.saturating_sub(now);
        text.push_str(&format!(
            "chromapm fetch: next attempt in {remaining} seconds; retry: chromapm install --frozen-lockfile\n"
        ));
    }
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
            return run_fetch_worker(Path::new(record), env);
        }
        other => report(&ToolchainError::config(format!(
            "unknown fetch subcommand {other}"
        ))),
    };
}

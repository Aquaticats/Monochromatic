//! What:
//! The `chromapm fetch worker --record <file>` process:
//! takes the record's lock,
//! downloads each unfinished tool into the existing staging directory through the existing installer,
//! records its state and any failure cause,
//! links what is installed with a local sync,
//! and leaves the record ready for the next look.
//! Why:
//! This is the process that owns the network work of a background install;
//! the command that started it opened no connection.
//! The record lock makes a second worker exit without downloading,
//! and a killed worker leaves its record for the next look to take up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runFetchWorker(recordPath: string, env: EnvMap): number
//! ```

/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports `Context` and `Host` from `super::context`.
use super::context::{
    Context,
    Host,
};
/// Imports the record types and writes.
use super::fetch_record::{
    FetchRecord,
    FetchState,
    fetch_record_path,
    read_fetch_record,
    retry_delay_seconds,
    unix_now_seconds,
    write_fetch_record,
};
/// Imports the record lock and the path helper.
use super::fetch_scheduling::try_lock_the_record;
/// Imports the real HTTP client.
use super::http::HyperClient;
/// Imports `install_tool` from `super::install`.
use super::install::install_tool;
/// Imports `load_agreeing` from `super::load`.
use super::load::load_agreeing;
/// Imports `record_an_install` from `super::manager_installs`.
use super::manager_installs::record_an_install;
/// Imports `ProcessRunner` from `super::runner`.
use super::runner::ProcessRunner;
/// Imports `EnvMap` and `resolve_scope` from `super::scope`.
use super::scope::{
    EnvMap,
    resolve_scope,
};
/// Imports the local sync entry point.
use super::sync::run_sync_in_the_background;

/// Marks every unfinished tool failed with `cause` and records the next retry time.
fn fail_unfinished(
    record: &mut FetchRecord,
    cause: &str,
) {
    record.attempts = record.attempts.saturating_add(1);
    record.next_attempt_unix_seconds =
        unix_now_seconds().saturating_add(retry_delay_seconds(record.attempts));
    for tool in &mut record.tools {
        if tool.state != FetchState::Done {
            tool.state = FetchState::Failed;
            tool.cause = Some(cause.to_string());
        }
    }
}

/// What:
/// Runs the worker for the record at `record_path`.
/// Why:
/// `fetch_verb` calls this for the hidden `fetch worker` subcommand;
/// the command's own process returns immediately after starting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runFetchWorker(recordPath: string, env: EnvMap): number
/// ```
pub fn run_fetch_worker(
    record_path: &Path,
    env: &EnvMap,
) -> i32 {
    let lock = match try_lock_the_record(record_path) {
        Ok(Some(held)) => held,
        Ok(None) => return 0,
        Err(error) => {
            crate::notices::say(&format!(
                "chromapm fetch worker: cannot lock the record: {}",
                error.text()
            ));
            return 1;
        }
    };
    let Some(mut record) = read_fetch_record(record_path) else {
        return 0;
    };
    let pid: u32 = std::process::id();
    record.worker_pid = pid;
    record.next_attempt_unix_seconds = 0;
    if let Err(error) = write_fetch_record(record_path, &record) {
        crate::notices::say(&format!(
            "chromapm fetch worker: cannot write the record: {}",
            error.text()
        ));
        return 1;
    }
    let scope = match resolve_scope(record.global, Path::new(&record.folder), env) {
        Ok(found) => found,
        Err(error) => {
            fail_unfinished(&mut record, &error.text());
            record.worker_pid = 0;
            let _ = write_fetch_record(record_path, &record);
            return 1;
        }
    };
    let lock_file = match load_agreeing(&scope) {
        Ok((_plan, lock)) => lock,
        Err(error) => {
            fail_unfinished(&mut record, &error.text());
            record.worker_pid = 0;
            let _ = write_fetch_record(record_path, &record);
            return 1;
        }
    };
    let host: Host = Host::current();
    let http = match HyperClient::new() {
        Ok(client) => client,
        Err(reason) => {
            fail_unfinished(&mut record, &reason);
            record.worker_pid = 0;
            let _ = write_fetch_record(record_path, &record);
            return 1;
        }
    };
    for index in 0..record.tools.len() {
        if record.tools[index].state == FetchState::Done {
            continue;
        }
        record.tools[index].state = FetchState::Downloading;
        record.tools[index].cause = None;
        record.worker_pid = pid;
        if let Err(error) = write_fetch_record(record_path, &record) {
            crate::notices::say(&format!(
                "chromapm fetch worker: cannot write the record: {}",
                error.text()
            ));
            return 1;
        }
        let id: String = record.tools[index].id.clone();
        let Some(tool) = lock_file.tool(&id) else {
            record.tools[index].state = FetchState::Failed;
            record.tools[index].cause = Some(format!("{id} is not in the lock"));
            record.attempts = record.attempts.saturating_add(1);
            record.next_attempt_unix_seconds =
                unix_now_seconds().saturating_add(retry_delay_seconds(record.attempts));
            let _ = write_fetch_record(record_path, &record);
            continue;
        };
        let context = Context {
            scope: &scope,
            env,
            runner: &ProcessRunner,
            http: &http,
            host: &host,
            tools: &lock_file.tools,
        };
        match install_tool(&context, tool) {
            Ok(_warnings) => {
                if let Err(error) = record_an_install(&context, tool) {
                    crate::notices::say(&format!(
                        "chromapm fetch worker: cannot record the install of {id}: {}",
                        error.text()
                    ));
                }
                record.tools[index].state = FetchState::Done;
                record.tools[index].cause = None;
            }
            Err(error) => {
                record.tools[index].state = FetchState::Failed;
                record.tools[index].cause = Some(error.text());
                record.attempts = record.attempts.saturating_add(1);
                record.next_attempt_unix_seconds =
                    unix_now_seconds().saturating_add(retry_delay_seconds(record.attempts));
            }
        }
        let _ = write_fetch_record(record_path, &record);
    }
    if let Err(error) = run_sync_in_the_background(&scope, env, &ProcessRunner, &host) {
        crate::notices::say(&format!(
            "chromapm fetch worker: the local sync after the download failed: {}",
            error.text()
        ));
    }
    record.worker_pid = 0;
    let _ = write_fetch_record(record_path, &record);
    drop(lock);
    return 0;
}

/// What:
/// The record path for `scope` and `lock_digest`,
/// re-exported for the fetch verbs.
/// Why:
/// Callers outside this module reach the record path through its owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordPathFor(scope: Scope, lockDigest: string): string
/// ```
pub fn record_path_for(
    scope: &super::scope::Scope,
    lock_digest: &str,
) -> std::path::PathBuf {
    return fetch_record_path(scope, lock_digest);
}

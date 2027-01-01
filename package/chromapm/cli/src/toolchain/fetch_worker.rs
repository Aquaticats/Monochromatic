//! What:
//! The `chromapm fetch worker --record <file>` process:
//! takes the record's lock,
//! downloads each unfinished tool into the existing staging directory through the existing installer,
//! records its state and any failure cause,
//! links what is installed with a local sync,
//! relinks a copied folder's pnpm links when the record asks for that,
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

/// Imports `File` from `std::fs`.
use std::fs::File;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports `Context` and `Host` from `super::context`.
use super::context::{
    Context,
    Host,
};
/// Imports the record types,
/// paths and writes.
use super::fetch_record::{
    FetchRecord,
    FetchState,
    read_fetch_record,
    record_lock_path,
    record_log_path,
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
/// Imports the copied folder's pnpm relink.
use super::background_package_relink::relink_the_copied_packages;

/// Marks every unfinished tool failed with `cause`.
fn fail_unfinished(
    record: &mut FetchRecord,
    cause: &str,
) {
    for tool in &mut record.tools {
        if tool.state != FetchState::Done {
            tool.state = FetchState::Failed;
            tool.cause = Some(cause.to_string());
        }
    }
    if let Some(relink) = &mut record.relink
        && relink.state != FetchState::Done
    {
        relink.state = FetchState::Failed;
        relink.cause = Some(cause.to_string());
    }
}

/// Writes the record,
/// saying a failed write in the worker's log.
fn write_record(
    record_path: &Path,
    record: &FetchRecord,
) -> bool {
    if let Err(error) = write_fetch_record(record_path, record) {
        crate::notices::say(&format!(
            "chromapm fetch worker: cannot write the record: {}",
            error.text()
        ));
        return false;
    }
    return true;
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
    inherited_lock: Option<File>,
) -> i32 {
    let record_lock = match inherited_lock {
        Some(inherited) => inherited,
        None => match try_lock_the_record(record_path) {
            Ok(Some(held)) => held,
            Ok(None) => return 0,
            Err(error) => {
                crate::notices::say(&format!(
                    "chromapm fetch worker: cannot lock the record: {}",
                    error.text()
                ));
                return 1;
            }
        },
    };
    let Some(mut record) = read_fetch_record(record_path) else {
        return 0;
    };
    let pid: u32 = std::process::id();
    record.worker_pid = pid;
    if !write_record(record_path, &record) {
        return 1;
    }
    let scope = match resolve_scope(record.global, Path::new(&record.folder), env) {
        Ok(found) => found,
        Err(error) => {
            fail_unfinished(&mut record, &error.text());
            record.worker_pid = 0;
            write_record(record_path, &record);
            return 1;
        }
    };
    let lock_file = match load_agreeing(&scope) {
        Ok((_plan, agreed)) => agreed,
        Err(error) => {
            fail_unfinished(&mut record, &error.text());
            record.worker_pid = 0;
            write_record(record_path, &record);
            return 1;
        }
    };
    let host: Host = Host::current();
    let mut http: Option<HyperClient> = None;
    for index in 0..record.tools.len() {
        if record.tools[index].state == FetchState::Done {
            continue;
        }
        record.tools[index].state = FetchState::Downloading;
        record.tools[index].cause = None;
        record.worker_pid = pid;
        if !write_record(record_path, &record) {
            return 1;
        }
        let id: String = record.tools[index].id.clone();
        let Some(tool) = lock_file.tool(&id) else {
            record.tools[index].state = FetchState::Failed;
            record.tools[index].cause = Some(format!("{id} is not in the lock"));
            continue;
        };
        let client: &HyperClient = match http.as_ref() {
            Some(client) => client,
            None => {
                let built = match HyperClient::new() {
                    Ok(client) => client,
                    Err(reason) => {
                        fail_unfinished(&mut record, &reason);
                        record.worker_pid = 0;
                        write_record(record_path, &record);
                        return 1;
                    }
                };
                &*http.insert(built)
            }
        };
        let context = Context {
            scope: &scope,
            env,
            runner: &ProcessRunner,
            http: client,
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
            }
        }
    }
    if let Err(error) = run_sync_in_the_background(&scope, env, &ProcessRunner, &host) {
        crate::notices::say(&format!(
            "chromapm fetch worker: the local sync after the download failed: {}",
            error.text()
        ));
    }
    let relink_unfinished: bool = record
        .relink
        .as_ref()
        .is_some_and(|relink| return relink.state != FetchState::Done);
    if relink_unfinished {
        if let Some(relink) = record.relink.as_mut() {
            relink.state = FetchState::Downloading;
            relink.cause = None;
        }
        record.worker_pid = pid;
        if !write_record(record_path, &record) {
            return 1;
        }
        let outcome = relink_the_copied_packages(&scope.root, &scope.home, env);
        if let Some(relink) = record.relink.as_mut() {
            match outcome {
                Ok(()) => {
                    relink.state = FetchState::Done;
                    relink.cause = None;
                }
                Err(cause) => {
                    relink.state = FetchState::Failed;
                    relink.cause = Some(cause);
                }
            }
        }
    }
    record.worker_pid = 0;
    write_record(record_path, &record);
    let mut all_done: bool = true;
    for tool in &record.tools {
        if tool.state != FetchState::Done {
            all_done = false;
        }
    }
    if record
        .relink
        .as_ref()
        .is_some_and(|relink| return relink.state != FetchState::Done)
    {
        all_done = false;
    }
    if all_done {
        // The lock stays held while the files go away:
        // a second scheduler that opened the old lock file sees it held and starts nothing,
        // and one arriving after the unlink starts fresh.
        let log_path = record_log_path(record_path);
        let lock_path = record_lock_path(record_path);
        let _ = std::fs::remove_file(record_path);
        let _ = std::fs::remove_file(log_path);
        let _ = std::fs::remove_file(lock_path);
    }
    drop(record_lock);
    return 0;
}

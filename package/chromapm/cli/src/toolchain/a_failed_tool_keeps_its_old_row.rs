//! What:
//! The two `install` options that hold back only the tools that failed:
//! write the failed tools and their reasons to a JSON file,
//! and put back in the lock the row each failed tool had in an old lock.
//! Why:
//! The daily update moves several rows of the machine-global lock at once,
//! and an install that cannot put one of them in place must give back that one row
//! while every other row stays new (issue 7393).
//! The lock belongs to chromapm and only chromapm computes its checksum,
//! so the row and the checksum are written here rather than by a caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function writeTheFailedToolsAndHoldBackTheirRows(scope, failed, oldLockFile, failedFile): boolean;
//! ```

/// Imports `fs` from `std`,
/// which reads the old lock file.
use std::fs;
/// Imports `Path` from `std::path`,
/// the borrowed path type the two option values are.
use std::path::Path;

/// Imports the trait that lets the report be written as JSON.
use serde::Serialize;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this file uses from `super::load`.
use super::load::{
    Loaded,
    load,
};
/// Imports what this file uses from `super::lock`.
use super::lock::{
    Lock,
    parse_lock,
    render_lock,
};
/// Imports the locked row type the old lock's rows are copied from.
use super::model::LockedTool;
/// Imports the two write paths of the lock and of another file.
use super::publish::{
    publish_lock,
    write_atomically,
};
/// Imports the scope the install runs in.
use super::scope::Scope;
/// Imports the builder of the command a machine-wide lock's record names.
use super::the_command_a_remedy_prints::the_command;

/// What:
/// One failed tool in the JSON file:
/// its id and the reason the install gave.
/// Why:
/// The daily update reads which tools failed and why from this one file,
/// and the reason is the tool's own failure text unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneFailedTool = { id: string; reason: string };
/// ```
#[derive(Serialize)]
struct OneFailedTool<'a> {
    /// The tool's id as the plan and lock spell it.
    id: &'a str,
    /// The failure text the install reported for it.
    reason: &'a str,
}

/// What:
/// The JSON file's document:
/// one list named `failed`,
/// empty when nothing failed.
/// Why:
/// The shape is what both sides of the daily update agreed on,
/// and the list is always there so a reader never has to tell absent from empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFailedToolsFile = { failed: OneFailedTool[] };
/// ```
#[derive(Serialize)]
struct TheFailedToolsFile<'a> {
    /// The failed tools in the order the report named them.
    failed: Vec<OneFailedTool<'a>>,
}

/// What:
/// Reads the old lock file's rows,
/// or `None` when the file cannot be read or is not a lock.
/// Why:
/// An old lock that cannot be read is the one case where no row can be put back,
/// and the caller leaves the new lock as the install left it instead of failing the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOldLock(scope: Scope, path: string): Lock | undefined {
///   try { return parseLock(scope.kind, readFileSync(path, 'utf8'), path).lock; } catch { return undefined; }
/// }
/// ```
fn the_old_lock(
    scope: &Scope,
    path: &Path,
) -> Option<Lock> {
    // What: the old lock file's text, or `None` when the file cannot be read.
    // Why: a missing or unreadable file is the answer "no old row can be put back", not a failure of the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(path, 'utf8');  // on a throw return undefined
    // ```
    let text: String = fs::read_to_string(path).ok()?;
    // What: the decoded lock, or `None` when the text is not a lock chromapm accepts.
    // Why: a file that is not a lock cannot name any row to put back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseLock(scope.kind, text, path);  // on a throw return undefined
    // ```
    let parsed = parse_lock(scope.kind, &text, "the old lock file").ok()?;
    // What: the old lock's rows, as the success value of this fallible reader.
    // Why: the caller copies each failed tool's row from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parsed.lock;
    // ```
    return Some(parsed.lock);
}

/// What:
/// Writes the failed tools to their JSON file and,
/// when an old lock can be read and every failure names a row of the current lock,
/// publishes a lock in which each failed tool holds its old row (or no row when the old lock never named it).
/// Answers whether every failed tool was held back that way.
/// Why:
/// The JSON file is always written,
/// even when nothing failed or the old lock is unreadable,
/// and the lock is left as the install left it whenever a row cannot be identified,
/// so a caller can tell from the answer whether the run ends as a success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeTheFailedToolsAndHoldBackTheirRows(scope: Scope, failed: [string, string][], oldLockFile: string, failedFile: string): boolean
/// ```
pub fn write_the_failed_tools_and_hold_back_their_rows(
    scope: &Scope,
    failed: &[(String, String)],
    old_lock_file: &Path,
    failed_file: &Path,
) -> Result<bool, ToolchainError> {
    // What: one JSON entry per failed tool, borrowing the install report's own texts.
    // Why: the file's shape is fixed by the contract, and the reasons are copied without rewriting them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = failed.map(([id, reason]) => ({ id, reason }));
    // ```
    let entries: Vec<OneFailedTool<'_>> = failed
        .iter()
        .map(|(id, reason)| {
            return OneFailedTool {
                id: id.as_str(),
                reason: reason.as_str(),
            };
        })
        .collect();
    // What: the document with its always-present `failed` list.
    // Why: the report file is read even when there was no failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = { failed: entries };
    // ```
    let document = TheFailedToolsFile {
        failed: entries,
    };
    // What: the document as compact JSON text, or the failure to render it.
    // Why: the file is the program's whole answer about which tools failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(document);
    // ```
    let text: String = match serde_json::to_string(&document) {
        Ok(rendered) => rendered,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot render the failed tools report: {error}"
            )));
        }
    };
    // What: the bytes of that text written atomically to the file the option named.
    // Why: the file is always written, before any lock question, so a caller gets the failed list in every case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(failedFile, text);
    // ```
    write_atomically(failed_file, text.as_bytes())?;
    if failed.is_empty() {
        // What: no failed tool means there is no row to hold back.
        // Why: the lock needs no change and the run's status is already a success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }
    // What: the current lock's rows and the revisions its next publish must still see.
    // Why: every row that did not fail stays the new one this install worked from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = load(scope);
    // ```
    let loaded: Loaded = load(scope)?;
    // What: the current lock, or an answer that there is none to change.
    // Why: without a current lock the failure names no row, so the lock stays as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (loaded.lock === undefined) return false;
    // ```
    let Some(parsed) = &loaded.lock else {
        return Ok(false);
    };
    for (id, _) in failed {
        if parsed.lock.tool(id).is_none() {
            // What: a failure whose id is no row of the current lock, such as a postinstall step's.
            // Why: the lock is left as the install left it and the caller keeps today's failure status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return Ok(false);
        }
    }
    // What: the old lock's rows, or an answer that its file cannot be used.
    // Why: the old row of a failed tool comes only from a lock that could be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldLock = theOldLock(scope, oldLockFile);
    // if (oldLock === undefined) return false;
    // ```
    let Some(old_lock) = the_old_lock(scope, old_lock_file) else {
        return Ok(false);
    };
    // What: the current lock's rows, copied so the failed rows can be replaced.
    // Why: every other row must stay new, and the current lock value is borrowed only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = [...parsed.lock.tools];
    // ```
    let mut tools: Vec<LockedTool> = parsed.lock.tools.clone();
    for (id, _) in failed {
        match old_lock.tool(id) {
            Some(old_row) => {
                for tool in tools.iter_mut() {
                    if tool.declaration.id == *id {
                        // What: the old lock's whole row takes the failed tool's row.
                        // Why: the row carries the old version, artifacts and declaration together.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // tools[index] = oldRow;
                        // ```
                        *tool = old_row.clone();
                        break;
                    }
                }
            }
            None => {
                // What: keeps every row except the failed tool's.
                // Why: a tool the old lock never named has no old row to put back and loses its new one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // tools = tools.filter((tool) => tool.declaration.id !== id);
                // ```
                tools.retain(|tool| return tool.declaration.id != *id);
            }
        }
    }
    // What: the lock with its failed rows held back.
    // Why: it is the whole document the writer renders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = { tools };
    // ```
    let held: Lock = Lock {
        tools,
    };
    // What: the lock's text with the checksum recomputed over the held-back rows.
    // Why: the written lock must be one `install --frozen-lockfile` and `list` accept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rendered = renderLock(held);
    // ```
    let rendered: String = render_lock(&held);
    // What: re-reads the text about to be published, as `install --lockfile-only` does.
    // Why: a lock the reader refuses never reaches the disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parseLock(scope.kind, rendered, 'the new chromapm.lock.json');
    // ```
    parse_lock(scope.kind, &rendered, "the new chromapm.lock.json")?;
    // What: publishes the rendered lock if the plan and lock still have the revisions this run read.
    // Why: another writer's changes during the install are never overwritten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishLock(scope, loaded.revisions, rendered, theCommand(scope.kind, 'install', ''));
    // ```
    publish_lock(
        scope,
        &loaded.revisions,
        &rendered,
        &the_command(scope.kind, "install", ""),
    )?;
    return Ok(true);
}

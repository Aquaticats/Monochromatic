//! What:
//! The first row of a lock's `tools` object that this build cannot read,
//! named with the file it stands in:
//! a row whose value is not a JSON object,
//! and a row whose object carries no `route` text.
//! Why:
//! `prune --toolchain` deletes version directories,
//! and a reader of one lock's text that asks such a row for its `route` gets nothing back and skips it,
//! so the tool the row installs is judged as a tool no lock names and every finished copy of it goes,
//! the version the lock itself asks for among them.
//! The owner answered on 2026-11-15 that a damaged row in a lock file makes the whole file unreadable and is named
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 30 to 32),
//! and `prune --managers` refuses these two shapes in the same words
//! (`manager_installs/what_the_known_locks_name.rs`,
//! line 574 and line 579).
//! Every row this tool writes carries a `route`:
//! `model_decode/a_declaration.rs` refuses a lock entry without one,
//! so a row that has none is damage in the same sense,
//! and reading it as naming nothing costs the copies it installs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theRowThisBuildCannotRead(lockText: string, origin: string): void; // throws
//! ```

/// Imports the JSON value a lock's text is read as.
/// Why:
/// Only the shape of each `tools` row is read here,
/// never the fields a whole row carries,
/// so the value is enough and the lock's own model is not decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown; // JSON.parse already answers `unknown`
/// ```
use serde_json::Value;

/// Imports the failure type of the toolchain commands.
/// Why:
/// The refusal travels as the same failure the readers of the lock answer with,
/// so the command that reads every known lock prints it once,
/// with the words a person acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolchainError } from '../error.ts';
/// ```
use super::super::error::ToolchainError;

/// What:
/// The first row of `lock_text` that this build cannot read,
/// as a failure naming `origin` (the lock's path) and the row,
/// or `Ok` when every row is a shape this build reads.
/// Why:
/// One call stands before every reader of the same lock's text,
/// so no reader can see such a row and no sentence about it is written twice;
/// a text that is not JSON,
/// and a `tools` field that is not an object,
/// are the answers the readers already give in their own words,
/// so this read leaves those two states alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRowThisBuildCannotRead(lockText: string, origin: string): void {
///   const lock = tryParse(lockText);            // a text that is not JSON: the readers say so
///   if (!isObject(lock?.tools)) return;          // no `tools` object: the readers say so
///   for (const [id, row] of Object.entries(lock.tools)) {
///     if (!isObject(row)) throw new Error(`${origin} holds tools.${id}, which is not an object, so the install it names cannot be told`);
///     if (row.route === undefined) throw new Error(`${origin} holds tools.${id}, which has no route text, so the install it names cannot be told`); // the command's own words put backticks around route
///   }
/// }
/// ```
pub(crate) fn the_row_this_build_cannot_read(
    lock_text: &str,
    origin: &str,
) -> Result<(), ToolchainError> {
    // What: the lock's text as JSON, or a return that reads no row at all.
    // Why: a text this build cannot parse is no JSON, which the reader of the crate versions refuses before this
    //  one is reached, with the words a person acts on; two refusals for one state would leave the reader choosing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lock; try { lock = JSON.parse(lockText); } catch { return; }
    // ```
    let Ok(lock) = serde_json::from_str::<Value>(lock_text) else {
        return Ok(());
    };
    // What: the `tools` object, or the same kind of return for a lock that holds none.
    // Why: a lock with no `tools` object answers no install at all, and the reader of the crate versions says so in
    //  its own words, so this read adds no second sentence about one state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = isObject(lock?.tools) ? lock.tools : undefined;
    // if (!tools) return;
    // ```
    let Some(tools) = lock.get("tools").and_then(Value::as_object) else {
        return Ok(());
    };
    for (id, row) in tools {
        // What: whether the row's value is a JSON object at all.
        // Why: a text, a number or a list where the object belongs is no row any reader below can read, and reading
        //  it as naming no copy is what let the walk remove every version of the tool.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof row !== 'object' || row === null || Array.isArray(row)) throw new Error(`${origin} holds tools.${id}, which is not an object, so the install it names cannot be told`);
        // ```
        if row.as_object().is_none() {
            return Err(ToolchainError::failure(format!(
                "{origin} holds tools.{id}, which is not an object, so the install it names cannot be told"
            )));
        }
        // What: whether the row carries a `route` key at all, whatever shape that key's value has.
        // Why: every row this tool writes carries a `route`, and a row without one names no route, so every reader
        //  below skips it and the copies it installs are removed; a `route` that is there and is not text stays the
        //  reading `main` already has, an unknown route whose directory is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (row.route === undefined) throw new Error(`${origin} holds tools.${id}, which has no route text, so the install it names cannot be told`); // the message puts backticks around route
        // ```
        if row.get("route").is_none() {
            return Err(ToolchainError::failure(format!(
                "{origin} holds tools.{id}, which has no `route` text, so the install it names cannot be told"
            )));
        }
    }
    // What: the success answer of a lock whose every row this build reads.
    // Why: the callers go on to read the rows themselves, and this read's silence is what says no row stops them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return; // no row stops the read
    // ```
    return Ok(());
}

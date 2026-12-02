//! What:
//! What one row's own fields name:
//! the operating systems it applies to,
//! the package or the channel it installs,
//! and the programs a `bin` route declares.
//! Why:
//! These four readers are the vocabulary one lock row is read with,
//! and the file that walks every lock's rows is near the crate's code-line limit,
//! so the vocabulary stands in a file of its own and a reader can answer "what does this field mean" without the walk.
//! Every one of them refuses a field it cannot read rather than reading it as naming nothing,
//! because a name read as nothing is what lets a removal take what the row asks for.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theOsTheRowNames(id: string, row: object): OsFamily[] | undefined;  // throws
//! export function thePackageTheRowInstalls(id: string, row: object, origin: string): string;  // throws
//! export function theChannelTheRowNames(id: string, row: object, origin: string): string;  // throws
//! export function theProgramsTheRowDeclares(id: string, row: object, origin: string): string[];  // throws
//! ```

/// Imports what this file reads a row's fields with.
use serde_json::{
    Map,
    Value,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the OS family a row may be restricted to.
use super::super::model::OsFamily;
/// Imports the rule that says what package a lock row installs,
/// so this reader and the decoded lock answer the same question.
use super::super::observe::the_name_a_row_installs;
/// Imports `Request` from `super::super::request`.
use super::super::request::Request;

/// What:
/// The OS families a row is restricted to,
/// or `None` when it names none and so applies everywhere.
/// Why:
/// A row for another family is one the decoded lock skips,
/// so the raw reader has to skip it too or the two disagree about what a worktree asks for.
/// A family name this release does not know is an error rather than a row read as applying here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOsTheRowNames(id: string, row: object, origin: string): OsFamily[] | undefined  // throws
/// ```
pub(super) fn the_os_the_row_names(
    id: &str,
    row: &Map<String, Value>,
) -> Result<Option<Vec<OsFamily>>, ToolchainError> {
    // What: an `os` of `null`, or no `os` at all, is the spelling this repository's older locks use for
    //  "every family".
    // Why: the raw reader exists to read a lock of an older shape that this release's decoder refuses, so a
    //  spelling only the older locks carry must be read, never refused: the lock of `e7e3be50ab` writes
    //  `"os": null` on every row, and refusing it would make every worktree on an older commit unreadable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declared = row.os;
    // if (declared === undefined || declared === null) return undefined;
    // ```
    let Some(declared) = row.get("os").filter(|value| return !value.is_null()) else {
        return Ok(None);
    };
    let Some(names) = declared.as_array() else {
        return Err(ToolchainError::failure(format!(
            "holds tools.{id}.os, which is not a list of operating systems"
        )));
    };
    let mut families: Vec<OsFamily> = Vec::new();
    for name in names {
        let Some(text) = name.as_str() else {
            return Err(ToolchainError::failure(format!(
                "holds tools.{id}.os, which lists something that is not an operating system name"
            )));
        };
        let Some(family) = OsFamily::parse(text) else {
            return Err(ToolchainError::failure(format!(
                "holds tools.{id}.os, which names {text:?}, and this release knows only linux, macos and windows"
            )));
        };
        families.push(family);
    }
    return Ok(Some(families));
}

/// What:
/// The package a `mpm-pnpm` or `mpm-uvx` row installs,
/// from its `packageId` or the package its request names.
/// Why:
/// The name is the install's identity,
/// so it is asked exactly the way the decoded lock asks it
/// (`declared_package_name`),
/// and a row that names neither is refused rather than read as naming nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePackageTheRowInstalls(id: string, row: object, origin: string): string  // throws
/// ```
pub(super) fn the_package_the_row_installs(
    id: &str,
    row: &Map<String, Value>,
    origin: &str,
) -> Result<String, ToolchainError> {
    if let Some(package) = row.get("packageId").and_then(Value::as_str)
        && !package.is_empty()
    {
        return Ok(package.to_string());
    }
    let Some(request_text) = row.get("request").and_then(Value::as_str) else {
        return Err(ToolchainError::failure(format!(
            "{origin}: tools.{id} names no package and has no `request` text"
        )));
    };
    let request: Request = match Request::parse(request_text) {
        Ok(parsed) => parsed,
        Err(why) => {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id} has a request this release cannot read ({why}), \
                 so the package it installs cannot be told"
            )));
        }
    };
    return Ok(the_name_a_row_installs(id, &request.origin()));
}

/// What:
/// The channel a `rustup-toolchain` row names:
/// its `packageId`,
/// else its `version`.
/// Why:
/// `rustup` names a toolchain by the channel it was installed as,
/// and `LockedTool::rustup_channel` reads the same two fields;
/// a row that carries neither is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChannelTheRowNames(id: string, row: object, origin: string): string  // throws
/// ```
pub(super) fn the_channel_the_row_names(
    id: &str,
    row: &Map<String, Value>,
    origin: &str,
) -> Result<String, ToolchainError> {
    if let Some(channel) = row.get("packageId").and_then(Value::as_str)
        && !channel.is_empty()
    {
        return Ok(channel.to_string());
    }
    return match row.get("version").and_then(Value::as_str) {
        Some(version) if !version.is_empty() => Ok(version.to_string()),
        _ => Err(ToolchainError::failure(format!(
            "{origin}: tools.{id} names no rustup channel: it has no `packageId` and no `version` text"
        ))),
    };
}

/// What:
/// The programs a `bin-sourced` row declares,
/// which are what `bin remove` takes one at a time.
/// Why:
/// The `bin` CLI names its programs and never a package,
/// so a row's `bins` is the only text that says which install it asks for.
/// A `bins` field that is present and is not a list of names is refused,
/// while a row with no `bins` at all declares no program and so names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProgramsTheRowDeclares(id: string, row: object, origin: string): string[]  // throws
/// ```
pub(super) fn the_programs_the_row_declares(
    id: &str,
    row: &Map<String, Value>,
    origin: &str,
) -> Result<Vec<String>, ToolchainError> {
    let Some(declared) = row.get("bins") else {
        return Ok(Vec::new());
    };
    let Some(names) = declared.as_array() else {
        return Err(ToolchainError::failure(format!(
            "{origin}: tools.{id}.bins is not a list of program names"
        )));
    };
    let mut programs: Vec<String> = Vec::new();
    for name in names {
        let Some(text) = name.as_str() else {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id}.bins holds something that is not a program name"
            )));
        };
        programs.push(text.to_string());
    }
    return Ok(programs);
}

//! What:
//! The record file's text:
//! what it holds read as entries,
//! the warning a text this release cannot read earns,
//! and the write that publishes a record.
//! Why:
//! The file is read by people as well as by this tool,
//! so its shape is written once here and every reader goes through it;
//! an entry this release cannot read names no install,
//! and a text that is not a record is refused rather than read as an empty one.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readRecord(file: string): [Record, string | undefined];
//! export function writeRecord(ctx: Context, record: Record): void;  // throws
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells "nothing is recorded yet" from "the record cannot be read".
use std::io::ErrorKind;
/// Imports the path type the file is named by.
use std::path::Path;

/// Imports what this file uses from `serde_json`.
use serde_json::{
    Map,
    Value,
};

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the route a row installs by.
use super::super::super::model::Route;
/// Imports `write_atomically` from `super::super::super::publish`.
use super::super::super::publish::write_atomically;
/// Imports `ScopeKind` from `super::super::super::scope`,
/// the scope whose record a refusal names the repair for.
use super::super::super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::super::super::the_command_a_remedy_prints::the_command;
/// Imports the entry and record types,
/// the managers,
/// the keys of the file,
/// the entry as JSON,
/// and the file the record of a scope lives in.
use super::{
    Entry,
    INSTALLS_KEY,
    Manager,
    Record,
    SUPERSEDED_KEY,
    record_file,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The recorded installs,
/// and a warning when the record exists but cannot be read,
/// in which case nothing is retired this run.
/// Why:
/// A missing record means this tool has recorded no install in this scope,
/// which is the state before this release;
/// an unreadable one is a fault a person has to see,
/// and reading it as empty would make every recorded install invisible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecord(scope: 'repo' | 'global', file: string): [Record, string | undefined]
/// ```
pub fn read_record(
    scope: ScopeKind,
    file: &Path,
) -> (Record, Option<String>) {
    let text: String = match fs::read_to_string(file) {
        Ok(text) => {
            #[cfg(test)]
            super::super::super::the_calls_a_run_makes::one_manager_record_read();
            text
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return (Record::default(), None);
        }
        Err(error) => {
            return (
                Record::default(),
                Some(format!(
                    "cannot read {}, so no manager install is retired: {error}; \
                     make the file readable, or delete it to start the record again",
                    shown_in_a_sentence(file)
                )),
            );
        }
    };
    return decode_record(scope, &text, file);
}

/// What:
/// The recorded installs the JSON text holds,
/// and the warning a text that is not a record of them earns.
/// Why:
/// The text comes from a file this tool writes,
/// so a text that is not that record means someone edited it or a disk lost part of it,
/// and no entry of it can be trusted to name an install.
/// The warning names the file and both ways out,
/// because the run that reads it stops there and a person is the only one who can choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRecord(scope: 'repo' | 'global', text: string, file: string): [Record, string | undefined]
/// ```
fn decode_record(
    scope: ScopeKind,
    text: &str,
    file: &Path,
) -> (Record, Option<String>) {
    let mut record: Record = Record::default();
    let parsed: Option<Value> = serde_json::from_str(text).ok();
    let held: Option<&Map<String, Value>> = parsed
        .as_ref()
        .and_then(|value| return value.get(INSTALLS_KEY))
        .and_then(Value::as_object);
    let Some(entries) = held else {
        return (record, Some(the_unreadable_record_sentence(scope, file)));
    };
    for (id, value) in entries {
        if let Some(entry) = decode_entry(Some(id), value) {
            record.installs.insert(id.clone(), entry);
        }
    }
    if let Some(superseded) = parsed
        .as_ref()
        .and_then(|value| return value.get(SUPERSEDED_KEY))
    {
        let Some(list) = superseded.as_array() else {
            return (record, Some(the_unreadable_record_sentence(scope, file)));
        };
        for value in list {
            if let Some(entry) = decode_entry(None, value) {
                record.superseded.push(entry);
            }
        }
    }
    return (record, None);
}

/// What:
/// The sentence a record this release cannot read earns,
/// naming the file and what a person can do about it.
/// Why:
/// `install` fails on this file and the daily update runs `install` as a step that must pass,
/// so the message has to say what to delete or restore rather than only what did not happen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnreadableRecordSentence(scope: 'repo' | 'global', file: string): string
/// ```
pub fn the_unreadable_record_sentence(
    scope: ScopeKind,
    file: &Path,
) -> String {
    return format!(
        "{} is not a record of manager installs, so no manager install is retired: restore it from a copy, \
         or delete it and run `{}` again to record what that install makes",
        shown_in_a_sentence(file),
        the_command(scope, "install", "")
    );
}

/// What:
/// One entry read from its JSON object,
/// or `None` for an object this tool cannot read as one.
/// Why:
/// An entry that cannot be read names no install,
/// and a removal made on a guessed manager or package would touch something this tool cannot show it installed.
/// A name that starts with `-` is refused the same way:
/// the tool writes every name it records from a lock,
/// so such a name can only come from an edited file,
/// and it would reach a manager's command line as an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeEntry(key: string | undefined, value: unknown): Entry | undefined
/// ```
fn decode_entry(
    key: Option<&str>,
    value: &Value,
) -> Option<Entry> {
    let object: &Map<String, Value> = value.as_object()?;
    let text = |name: &str| return object.get(name).and_then(Value::as_str).map(str::to_string);
    let id: String = match text("id") {
        Some(id) => id,
        None => key?.to_string(),
    };
    let scope: String = text("scope")?;
    let route: Route = Route::parse(&text("route")?)?;
    let manager: Manager = Manager::parse(&text("manager")?)?;
    let version: String = text("version")?;
    let package: String = text("package").unwrap_or_default();
    let mut programs: Vec<String> = Vec::new();
    for program in object
        .get("programs")
        .and_then(Value::as_array)
        .unwrap_or(&Vec::new())
    {
        if let Some(name) = program.as_str() {
            programs.push(name.to_string());
        }
    }
    if package.starts_with('-') {
        return None;
    }
    for program in &programs {
        if program.starts_with('-') {
            return None;
        }
    }
    return Some(Entry {
        id,
        scope,
        route,
        manager,
        package,
        version,
        programs,
    });
}

/// The JSON object of one entry.
fn render_entry(entry: &Entry) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("id".to_string(), Value::String(entry.id.clone()));
    object.insert("scope".to_string(), Value::String(entry.scope.clone()));
    object.insert(
        "route".to_string(),
        Value::String(entry.route.as_str().to_string()),
    );
    object.insert(
        "manager".to_string(),
        Value::String(entry.manager.as_str().to_string()),
    );
    object.insert("package".to_string(), Value::String(entry.package.clone()));
    object.insert("version".to_string(), Value::String(entry.version.clone()));
    let mut programs: Vec<Value> = Vec::new();
    for program in &entry.programs {
        programs.push(Value::String(program.clone()));
    }
    object.insert("programs".to_string(), Value::Array(programs));
    return Value::Object(object);
}

/// What:
/// The record as the JSON text this tool publishes.
/// Why:
/// The file is read by people as well as by this tool,
/// so it is pretty-printed,
/// and its keys are written in one fixed order so a diff reads as a change of entries and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderRecord(record: Record): string  // throws
/// ```
fn render_record(record: &Record) -> Result<String, ToolchainError> {
    let mut entries: Map<String, Value> = Map::new();
    for (id, entry) in &record.installs {
        entries.insert(id.clone(), render_entry(entry));
    }
    let mut superseded: Vec<Value> = Vec::new();
    for entry in &record.superseded {
        superseded.push(render_entry(entry));
    }
    let mut root: Map<String, Value> = Map::new();
    root.insert(INSTALLS_KEY.to_string(), Value::Object(entries));
    root.insert(SUPERSEDED_KEY.to_string(), Value::Array(superseded));
    return match serde_json::to_string_pretty(&Value::Object(root)) {
        Ok(text) => Ok(format!("{text}\n")),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot render the record of manager installs: {error}"
        ))),
    };
}

/// What:
/// Publishes `record` as the record of the scope at `ctx`.
/// Why:
/// A reader sees the old record or the new one,
/// never half of each,
/// and a scope whose launcher directory does not exist yet gets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecord(ctx: Context, record: Record): void  // throws
/// ```
pub fn write_record(
    ctx: &Context,
    record: &Record,
) -> Result<(), ToolchainError> {
    return write_record_at(&record_file(ctx), record);
}

/// What:
/// Publishes `record` as the record in `file`,
/// making its folder when it does not exist yet.
/// Why:
/// A removal of an install another worktree recorded has to be written back to that worktree's file,
/// so the write cannot be tied to the run's own scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecordAt(file: string, record: Record): void  // throws
/// ```
pub fn write_record_at(
    file: &Path,
    record: &Record,
) -> Result<(), ToolchainError> {
    let text: String = render_record(record)?;
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    return write_atomically(file, &text);
}

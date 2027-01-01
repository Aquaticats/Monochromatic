//! What:
//! Turns the record into JSON and reads the JSON back.
//! Why:
//! The record lives in one exported variable,
//! so both shells of every kind can pass the same text to a child.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function recordAsJson(record: Record): string
//! function parseRecord(text: string): Record
//! ```

/// Import the record types.
/// What:
/// `Record` holds entries and `RecordEntry` and `RecordMode` describe one variable.
/// Why:
/// This module only turns those types into JSON and back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Record, type RecordEntry, type RecordMode } from './mod';
/// ```
use super::{
    Record,
    RecordEntry,
    RecordMode,
};

/// Import the JSON string escaper.
/// What:
/// `escape_json_text` escapes a text as the inside of a JSON string.
/// Why:
/// Values in the record may hold quotes and line breaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escape_json_text } from '../deciding/suggested_line';
/// ```
use crate::deciding::suggested_line::escape_json_text;

/// Import the check for a name a shell can set.
/// What:
/// `is_a_shell_name` answers whether a text holds only letters and digits and underscores.
/// The first one may not be a digit.
/// Why:
/// The names in a record end up in lines that the shell runs,
/// and a record comes from outside of this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAShellName } from '../names_with_extra_power';
/// ```
use crate::names_with_extra_power::is_a_shell_name;

/// Import the placed JSONC tree and its kinds.
/// What:
/// `place` parses JSONC into `PlacedValue` nodes with lines.
/// Why:
/// Reading the record uses the parser the two files already use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { place, type PlacedValue, PlacedKind } from '../reading_the_texts/placed_jsonc';
/// ```
use crate::reading_the_texts::placed_jsonc::{
    PlacedKind,
    PlacedValue,
    place,
};

/// What:
/// Writes a record as JSON.
/// Why:
/// Apply exports this text as `FOLDER_VARIABLES_RECORD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordAsJson(record: Record): string
/// ```
pub fn record_as_json(record: &Record) -> String {
    let mut parts: Vec<String> = Vec::new();
    for entry in &record.entries {
        parts.push(entry_as_json(entry));
    }
    return format!("{{\"variables\":[{}]}}", parts.join(","));
}

/// What:
/// Writes one entry as JSON.
/// Why:
/// Every entry carries the same fields so the reader stays simple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryAsJson = (entry: RecordEntry): string => JSON.stringify({ name: entry.name, before: entry.hadBefore ? entry.before : null, mode: ..., value: ... });
/// ```
fn entry_as_json(entry: &RecordEntry) -> String {
    let before: String = if entry.had_before {
        format!("\"{}\"", escape_json_text(&entry.before))
    } else {
        String::from("null")
    };
    let (mode, value, text, separator): (&str, String, String, String) = match &entry.mode {
        RecordMode::Set {
            value,
        } => ("set", escape_json_text(value), String::new(), String::new()),
        RecordMode::Append {
            text,
            separator,
            value,
        } => (
            "append",
            escape_json_text(value),
            escape_json_text(text),
            escape_json_text(separator),
        ),
    };
    return format!(
        "{{\"name\":\"{}\",\"before\":{},\"mode\":\"{}\",\"value\":\"{}\",\"text\":\"{}\",\"separator\":\"{}\"}}",
        escape_json_text(&entry.name),
        before,
        mode,
        value,
        text,
        separator
    );
}

/// What:
/// Reads a record from its JSON text.
/// Why:
/// An unreadable record counts as empty and is reported once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRecord(text: string): Record // throws Error
/// ```
pub fn parse_record(text: &str) -> Result<Record, String> {
    let tree: PlacedValue = match place(text) {
        Ok(tree) => tree,
        Err(problem) => {
            return Err(format!("line {}: {}", problem.line, problem.message));
        }
    };
    let PlacedKind::Record {
        entries: fields,
    } = &tree.kind
    else {
        return Err(String::from("the record is not a JSON object"));
    };
    let mut variables: Option<&PlacedValue> = None;
    for field in fields {
        if field.key == "variables" {
            if variables.is_some() {
                return Err(String::from("\"variables\" is written more than once"));
            }
            variables = Some(&field.value);
        } else {
            return Err(format!("unknown field \"{}\" in the record", field.key));
        }
    }
    let Some(variables_value) = variables else {
        return Err(String::from("the record has no \"variables\" list"));
    };
    let PlacedKind::Array {
        elements: items,
    } = &variables_value.kind
    else {
        return Err(String::from("the record's \"variables\" is not a list"));
    };
    let mut record: Record = Record::default();
    for item in items {
        record.entries.push(read_entry(item)?);
    }
    return Ok(record);
}

/// What:
/// Reads one record entry from a JSON object.
/// Why:
/// Each field is checked before the program relies on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEntry(item: PlacedValue): RecordEntry // throws Error
/// ```
fn read_entry(item: &PlacedValue) -> Result<RecordEntry, String> {
    let PlacedKind::Record {
        entries: fields,
    } = &item.kind
    else {
        return Err(format!(
            "line {}: a record entry is not an object",
            item.line
        ));
    };
    let mut name_text: Option<String> = None;
    let mut before_field: Option<Option<String>> = None;
    let mut mode_text: Option<String> = None;
    let mut value_text: Option<String> = None;
    let mut appended_text: Option<String> = None;
    let mut separator_field: Option<String> = None;
    for field in fields {
        match field.key.as_str() {
            "name" => name_text = Some(text_of(&field.value, "name")?),
            "before" => {
                before_field = match &field.value.kind {
                    PlacedKind::Text {
                        text: placed_text,
                    } => Some(Some(placed_text.clone())),
                    PlacedKind::Other {
                        what: "null",
                    } => Some(None),
                    _ => {
                        return Err(format!(
                            "\"before\" of entry line {} is not text or null",
                            item.line
                        ));
                    }
                };
            }
            "mode" => mode_text = Some(text_of(&field.value, "mode")?),
            "value" => value_text = Some(text_of(&field.value, "value")?),
            "text" => appended_text = Some(text_of(&field.value, "text")?),
            "separator" => separator_field = Some(text_of(&field.value, "separator")?),
            other => return Err(format!("unknown field \"{other}\" in a record entry")),
        }
    }
    let name = name_text.ok_or_else(|| return String::from("a record entry has no \"name\""))?;
    // What: a name with anything but letters, digits and underscores makes the whole record unreadable.
    // Why: the name is printed without quotes in a line that the shell runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isAShellName(name)) throw new Error(`"${name}" is not a name a shell can set`);
    // ```
    if !is_a_shell_name(&name) {
        return Err(format!("\"{name}\" is not a name a shell can set"));
    }
    let before =
        before_field.ok_or_else(|| return String::from("a record entry has no \"before\""))?;
    let mode = mode_text.ok_or_else(|| return String::from("a record entry has no \"mode\""))?;
    let value = value_text.ok_or_else(|| return String::from("a record entry has no \"value\""))?;
    let had_before: bool = before.is_some();
    let before_text: String = before.unwrap_or_default();
    let record_mode: RecordMode = match mode.as_str() {
        "set" => RecordMode::Set {
            value,
        },
        "append" => RecordMode::Append {
            text: appended_text
                .ok_or_else(|| return String::from("an appended record entry has no \"text\""))?,
            separator: separator_field.ok_or_else(|| {
                return String::from("an appended record entry has no \"separator\"");
            })?,
            value,
        },
        other => return Err(format!("unknown mode \"{other}\" in a record entry")),
    };
    return Ok(RecordEntry {
        name,
        had_before,
        before: before_text,
        mode: record_mode,
    });
}

/// What:
/// Reads one required text field.
/// Why:
/// A missing or non-text field makes the whole record unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOf = (value: PlacedValue, field: string): string => { if (value.kind.kind !== 'text') throw new Error(...); return value.kind.text; };
/// ```
fn text_of(
    value: &PlacedValue,
    field: &str,
) -> Result<String, String> {
    return match &value.kind {
        PlacedKind::Text {
            text,
        } => Ok(text.clone()),
        _ => Err(format!("field \"{field}\" of a record entry is not text")),
    };
}

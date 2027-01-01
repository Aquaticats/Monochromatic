//! What:
//! Reads a project's `.folder-variables.jsonc` into names and value forms.
//! Why:
//! A value is either a text or an append with a separator,
//! and a wrong value must say its line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ProjectValue = { kind: 'set'; text: string } | { kind: 'append'; text: string; separator: string };
//! ```

/// Import the placed tree and its kinds.
/// What:
/// `PlacedValue`,
/// `PlacedKind` and `PlacedEntry` are the parsed JSONC with lines.
/// Why:
/// Every name and value keeps the line its key was written on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PlacedEntry, type PlacedKind, type PlacedValue } from './placed_jsonc';
/// ```
use crate::reading_the_texts::placed_jsonc::{
    PlacedEntry,
    PlacedKind,
    PlacedValue,
};

/// What:
/// One variable a project asks for and the form of its value.
/// Why:
/// Setting and appending are worked out and taken back differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProjectValue = { kind: 'set'; text: string } | { kind: 'append'; text: string; separator: string };
/// ```
#[derive(Clone, Debug)]
pub enum ProjectValue {
    /// The variable is set to the text.
    Set {
        /// The text as written in the project's file.
        text: String,
    },
    /// The text is put behind what the variable holds.
    Append {
        /// The text to put behind,
        /// as written in the project's file.
        text: String,
        /// The separator between the old value and the new text.
        separator: String,
    },
}

/// What:
/// One variable a project asks for.
/// Why:
/// The decision uses the name and projected value,
/// and a message names the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProjectVariable = { name: string; value: ProjectValue; line: number };
/// ```
#[derive(Clone, Debug)]
pub struct ProjectVariable {
    /// The variable name.
    pub name: String,
    /// The value form the project asks for.
    pub value: ProjectValue,
    /// The line the name was written on.
    pub line: usize,
}

/// What:
/// Everything reading the project's file found.
/// Why:
/// A mistake stops the whole file,
/// while a good file gives its variables in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProjectReading = { variables: ProjectVariable[]; mistakes: string[] };
/// ```
#[derive(Clone, Debug, Default)]
pub struct ProjectReading {
    /// The variables when there is no mistake.
    pub variables: Vec<ProjectVariable>,
    /// Places where the file is not what it must be.
    pub mistakes: Vec<String>,
}

/// What:
/// Reads a project's tree into names and value forms.
/// Why:
/// The hook sets what this gives,
/// and doctor explains it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProject(tree: PlacedValue): ProjectReading
/// ```
pub fn read_project(tree: &PlacedValue) -> ProjectReading {
    let mut reading: ProjectReading = ProjectReading::default();
    let PlacedKind::Record {
        entries,
    } = &tree.kind
    else {
        reading.mistakes.push(format!(
            "line {}: the project's file must be an object of names and text values",
            tree.line
        ));
        return reading;
    };
    let mut seen: Vec<&str> = Vec::new();
    for entry in entries {
        if seen.contains(&entry.key.as_str()) {
            reading.mistakes.push(format!(
                "line {}: \"{}\" is written more than once",
                entry.key_line, entry.key
            ));
            continue;
        }
        seen.push(entry.key.as_str());
        let Some(value) = read_value(entry, &mut reading.mistakes) else {
            continue;
        };
        reading.variables.push(ProjectVariable {
            name: entry.key.clone(),
            value,
            line: entry.key_line,
        });
    }
    if !reading.mistakes.is_empty() {
        reading.variables.clear();
    }
    return reading;
}

/// What:
/// Reads the value of one project variable.
/// Why:
/// A text sets the variable,
/// and an object with `append` and `separator` appends to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readValue(entry: PlacedEntry, mistakes: string[]): ProjectValue | undefined
/// ```
fn read_value(
    entry: &PlacedEntry,
    mistakes: &mut Vec<String>,
) -> Option<ProjectValue> {
    let value: &PlacedValue = &entry.value;
    return match &value.kind {
        PlacedKind::Text {
            text,
        } => Some(ProjectValue::Set {
            text: text.clone(),
        }),
        PlacedKind::Record {
            entries: fields,
        } => read_append(entry, fields, mistakes),
        PlacedKind::Other {
            what,
        } => {
            mistakes.push(format!(
                "line {}: \"{}\" must be a text or an append object, not {what}",
                value.line, entry.key
            ));
            None
        }
        PlacedKind::UnreadableText => {
            mistakes.push(format!(
                "line {}: \"{}\" holds a text that cannot be read",
                value.line, entry.key
            ));
            None
        }
        PlacedKind::Array {
            ..
        } => {
            mistakes.push(format!(
                "line {}: \"{}\" must be a text or an append object",
                value.line, entry.key
            ));
            None
        }
    };
}

/// What:
/// Reads an append object.
/// Why:
/// `separator` is required and must be one of four signs,
/// and `prepend` is refused with a way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAppend(entry: PlacedEntry, fields: PlacedEntry[], mistakes: string[]): ProjectValue | undefined
/// ```
fn read_append(
    entry: &PlacedEntry,
    fields: &[PlacedEntry],
    mistakes: &mut Vec<String>,
) -> Option<ProjectValue> {
    let mut append: Option<&PlacedValue> = None;
    let mut separator: Option<&PlacedValue> = None;
    for field in fields {
        match field.key.as_str() {
            "append" => {
                if append.is_some() {
                    mistakes.push(format!(
                        "line {}: \"append\" is written more than once",
                        field.key_line
                    ));
                }
                append = Some(&field.value);
            }
            "separator" => {
                if separator.is_some() {
                    mistakes.push(format!(
                        "line {}: \"separator\" is written more than once",
                        field.key_line
                    ));
                }
                separator = Some(&field.value);
            }
            "prepend" => {
                mistakes.push(format!(
                    "line {}: there is no prepend, because what stands in front of a list of folders wins over the person's own; write the value with ${{configDir}} and ${{NAME}}, as \"${{configDir}}/lib:${{NAME}}\"; the pattern then has to fit the whole value, with the part that was there before",
                    field.key_line
                ));
            }
            _ => {
                mistakes.push(format!(
                    "line {}: unknown field \"{}\" in the value of \"{}\"",
                    field.key_line, field.key, entry.key
                ));
            }
        }
    }
    let append_text: String = match append.map(|value| return &value.kind) {
        Some(PlacedKind::Text {
            text,
        }) => text.clone(),
        _ => {
            mistakes.push(format!(
                "line {}: \"{}\" needs an \"append\" text",
                entry.value.line, entry.key
            ));
            return None;
        }
    };
    let separator_text: String = match separator.map(|value| return &value.kind) {
        Some(PlacedKind::Text {
            text,
        }) => text.clone(),
        _ => {
            mistakes.push(format!(
                "line {}: \"{}\" needs a \"separator\" text, one of space, colon, comma or semicolon",
                entry.value.line, entry.key
            ));
            return None;
        }
    };
    if !matches!(separator_text.as_str(), " " | ":" | "," | ";") {
        mistakes.push(format!(
            "line {}: separator of \"{}\" must be one of space, colon, comma or semicolon",
            entry.value.line, entry.key
        ));
        return None;
    }
    return Some(ProjectValue::Append {
        text: append_text,
        separator: separator_text,
    });
}

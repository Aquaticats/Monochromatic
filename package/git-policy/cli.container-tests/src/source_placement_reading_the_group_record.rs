//! What:
//!  Reading the group record file into shelves,
//!  libraries and target folder rows.
//! Why:
//!  A fixture names its own group file,
//!  and the placement path rules need the shelves,
//!  rows and libraries without the wider validation check.
//!  Malformed shelves and rows are refused with the group-related error message.
//!  Captured from `the-group-of-each-target-folder-reading-the-record.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readGroupRecord } from './the-group-of-each-target-folder.ts';
//! ```

/// Import the typed group records.
use crate::source_placement_group_record::{
    Library,
    Shelf,
    ShelfKind,
    TargetRow,
    TheGroupOfEachTargetFolder,
};
/// Import JSON values for record narrowing.
use serde_json::Value;
/// Import formatting for the refusal sentence.
use std::fmt;
/// Import paths for the injected record file.
use std::path::Path;

/// The group record file whose shape a refusal names.
pub const THE_GROUP_FILE: &str =
    "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json";

/// A record whose shelf or row breaks the shape the placement reading needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheGroupOfEachTargetFolderError extends Error { readonly findings: string[] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupRecordError {
    /// The findings this reading made,
    /// each naming its shelf or row.
    findings: Vec<String>,
}

/// Helpers on the group record refusal.
impl GroupRecordError {
    /// Build the refusal from its findings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new TheGroupOfEachTargetFolderError(findings);
    /// ```
    pub fn new(findings: Vec<String>) -> Self {
        return Self {
            findings,
        };
    }

    /// The TypeScript error class name this refusal stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const name = 'TheGroupOfEachTargetFolderError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "TheGroupOfEachTargetFolderError";
    }

    /// The findings the refusal reports,
    /// in the order made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.findings
    /// ```
    pub fn findings(&self) -> &[String] {
        return self.findings.as_slice();
    }
}

/// Render the findings as the TypeScript error message.
impl fmt::Display for GroupRecordError {
    /// Write the header line and one indented line per finding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [header, ...findings.map((finding) => `  ${finding}`)].join('\n')
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(
            formatter,
            "{THE_GROUP_FILE} does not hold what the placement data, the decided rows and the lifts file ask of it:"
        )?;
        for finding in &self.findings {
            write!(formatter, "\n  {finding}")?;
        }
        return Ok(());
    }
}

/// The standard error trait for the group refusal.
impl std::error::Error for GroupRecordError {}

/// The strings a JSON array member holds,
/// ignoring non-string entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textsOf(value: unknown): string[] { return Array.isArray(value) ? value.filter((one) => typeof one === 'string') : []; }
/// ```
fn texts_of(value: Option<&Value>) -> Vec<String> {
    // The strings found so far.
    let mut texts: Vec<String> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(found) => found,
        None => return texts,
    };
    for entry in entries {
        if let Some(text) = entry.as_str() {
            texts.push(text.to_string());
        }
    }
    return texts;
}

/// Read one shelf member,
/// refusing a wrong kind or missing purpose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shelfOf({ name, value }: { name: string; value: unknown }): Shelf
/// ```
fn shelf_of(
    name: &str,
    value: &Value,
) -> Result<Shelf, GroupRecordError> {
    let object = match value.as_object() {
        Some(found) => found,
        None => {
            return Err(GroupRecordError::new(vec![format!(
                "the shelf {name} is no object"
            )]));
        }
    };
    // The kind the shelf writes.
    let kind: Option<&str> = object.get("kind").and_then(Value::as_str);
    // The sentence saying what the shelf is for.
    let purpose: Option<&str> = object.get("purpose").and_then(Value::as_str);
    match kind {
        Some("group") | Some("entry") => {}
        _ => {
            return Err(GroupRecordError::new(vec![format!(
                "the shelf {name} is neither a group nor an entry"
            )]));
        }
    }
    let purpose_text: &str = match purpose {
        Some(text) if !text.is_empty() => text,
        _ => {
            return Err(GroupRecordError::new(vec![format!(
                "the shelf {name} has no purpose sentence"
            )]));
        }
    };
    // The shelf kind as the typed record.
    let typed_kind: ShelfKind = if kind == Some("group") {
        ShelfKind::Group
    } else {
        ShelfKind::Entry
    };
    return Ok(Shelf {
        kind: typed_kind,
        purpose: purpose_text.to_string(),
        children: texts_of(object.get("children")),
    });
}

/// Read one target folder row,
/// refusing one that lacks its four strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowOfRecord({ key, value }: { key: string; value: unknown }): TargetRow
/// ```
fn row_of_record(
    key: &str,
    value: &Value,
) -> Result<TargetRow, GroupRecordError> {
    let object = match value.as_object() {
        Some(found) => found,
        None => {
            return Err(GroupRecordError::new(vec![format!(
                "the row {key} is no object"
            )]));
        }
    };
    let crate_text: Option<&str> = object.get("crate").and_then(Value::as_str);
    let folder_text: Option<&str> = object.get("folder").and_then(Value::as_str);
    let stands_text: Option<&str> = object.get("stands_under").and_then(Value::as_str);
    let why_text: Option<&str> = object.get("why").and_then(Value::as_str);
    let (crate_value, folder_value, stands_value, why_value) =
        match (crate_text, folder_text, stands_text, why_text) {
            (Some(crate_inner), Some(folder_inner), Some(stands_inner), Some(why_inner)) => {
                (crate_inner, folder_inner, stands_inner, why_inner)
            }
            _ => {
                return Err(GroupRecordError::new(vec![format!(
                    "the row {key} does not hold four strings"
                )]));
            }
        };
    // The sentence saying what the folder holds, when the row carries one.
    let what_it_holds: Option<String> = object
        .get("what_it_holds")
        .and_then(Value::as_str)
        .map(str::to_string);
    return Ok(TargetRow {
        crate_name: crate_value.to_string(),
        folder: folder_value.to_string(),
        stands_under: stands_value.to_string(),
        why: why_value.to_string(),
        what_it_holds,
    });
}

/// Read one parsed group record into shelves,
/// libraries and target rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGroupOfRecord({ record }: { record: Record<string, unknown> }): TheGroupOfEachTargetFolder
/// ```
pub fn group_of_record(record: &Value) -> Result<TheGroupOfEachTargetFolder, GroupRecordError> {
    let root = match record.as_object() {
        Some(found) => found,
        None => {
            return Err(GroupRecordError::new(vec![
                "the group record holds no object".to_string(),
            ]));
        }
    };
    // Each shelf of the record by its own name.
    let mut shelves = std::collections::BTreeMap::new();
    if let Some(shelf_values) = root.get("shelves").and_then(Value::as_object) {
        for (name, value) in shelf_values {
            shelves.insert(name.clone(), shelf_of(name, value)?);
        }
    }
    // Each library the record writes by its crate name.
    let mut libraries = std::collections::BTreeMap::new();
    if let Some(library_values) = root.get("libraries").and_then(Value::as_object) {
        for (crate_name, value) in library_values {
            let object = match value.as_object() {
                Some(found) => found,
                None => continue,
            };
            let spelled_text: Option<&str> = object.get("spelled_as").and_then(Value::as_str);
            let stands_text: Option<&str> = object.get("stands").and_then(Value::as_str);
            let holds_value: Option<bool> =
                object.get("holds_target_folders").and_then(Value::as_bool);
            match (spelled_text, stands_text, holds_value) {
                (Some(spelled_value), Some(stands_value), Some(holds_inner)) => {
                    libraries.insert(
                        crate_name.clone(),
                        Library {
                            spelled_as: spelled_value.to_string(),
                            stands: stands_value.to_string(),
                            holds_target_folders: holds_inner,
                        },
                    );
                }
                _ => continue,
            }
        }
    }
    // Each row of the record by its target folder key.
    let mut rows = std::collections::BTreeMap::new();
    if let Some(row_values) = root.get("target_folders").and_then(Value::as_object) {
        for (key, value) in row_values {
            rows.insert(key.clone(), row_of_record(key, value)?);
        }
    }
    return Ok(TheGroupOfEachTargetFolder {
        shelves,
        libraries,
        rows,
    });
}

/// Read the record of the group file from an injected path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readGroupRecord({ path }: { path: string }): Promise<TheGroupOfEachTargetFolder>
/// ```
pub fn read_group_record(path: &Path) -> Result<TheGroupOfEachTargetFolder, GroupRecordError> {
    // The record file's whole text.
    let text: String = match std::fs::read_to_string(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(GroupRecordError::new(vec![format!(
                "{} holds no object: {error}",
                path.to_string_lossy()
            )]));
        }
    };
    // The record as it parsed.
    let record: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            return Err(GroupRecordError::new(vec![format!(
                "{} holds no object: {error}",
                path.to_string_lossy()
            )]));
        }
    };
    if !record.is_object() {
        return Err(GroupRecordError::new(vec![format!(
            "{} holds no object",
            path.to_string_lossy()
        )]));
    }
    return group_of_record(&record);
}

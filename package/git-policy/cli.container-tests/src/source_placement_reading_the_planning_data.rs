//! What:
//!  Reading the planning data's `after_the_reformat` section and single-item targets.
//! Why:
//!  Every field is narrowed from JSON before a caller reads it,
//!  so a data file of another shape is refused by section name rather than read empty.
//!  Reading happens at an injected path so tests and callers name the file.
//!  Captured from `native-source-folder-placement-reading-the-planning-data.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readPlacementData } from './native-source-folder-placement-reading-the-planning-data.ts';
//! ```

/// Import the data refusal and typed records.
use crate::source_placement::{
    FolderTarget,
    PlacementData,
    PlacementDataError,
    PlacementRow,
};
/// Import JSON values for shape narrowing.
use serde_json::Value;
/// Import sorted maps for the parsed sections.
use std::collections::BTreeMap;
/// Import filesystem reading for the injected path.
use std::path::Path;

/// Whether a value is the three strings a placement row holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPlacementRow(value: unknown): value is [string, string, string]
/// ```
fn is_placement_row(value: &Value) -> Option<PlacementRow> {
    // The JSON array form the planning data owes.
    let parts: &Vec<Value> = value.as_array()?;
    if parts.len() != 3 {
        return None;
    }
    // Each of the three string values, or None when one is not a string.
    let crate_text: Option<&str> = parts[0].as_str();
    let folder_text: Option<&str> = parts[1].as_str();
    let file_text: Option<&str> = parts[2].as_str();
    match (crate_text, folder_text, file_text) {
        (Some(crate_value), Some(folder_value), Some(file_value)) => {
            return Some(PlacementRow {
                crate_name: crate_value.to_string(),
                folder: folder_value.to_string(),
                file: file_value.to_string(),
            });
        }
        _ => return None,
    }
}

/// Whether a value is one folder's list of `{ target, files }` records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFolderTargets(value: unknown): FolderTarget[]
/// ```
fn folder_targets_of(value: &Value) -> Option<Vec<FolderTarget>> {
    // The JSON array form the data owes.
    let entries: &Vec<Value> = value.as_array()?;
    // The parsed targets in the data's order.
    let mut targets: Vec<FolderTarget> = Vec::new();
    for entry in entries {
        let target_text: Option<&str> = entry.get("target").and_then(Value::as_str);
        let files_number: Option<u64> = entry.get("files").and_then(Value::as_u64);
        match (target_text, files_number) {
            (Some(target_value), Some(files_value)) => {
                targets.push(FolderTarget {
                    target: target_value.to_string(),
                    files: files_value as usize,
                });
            }
            _ => return None,
        }
    }
    return Some(targets);
}

/// The crate and target a `folder_placement` entry names,
/// split at its one slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderNamed({ target }: { target: string }): { crate: string; folder: string }
/// ```
pub fn folder_named(target: &str) -> Result<(String, String), PlacementDataError> {
    // Where the crate's name ends and the target folder's begins.
    let slash: Option<usize> = target.find('/');
    match slash {
        Some(at) if at > 0 && at + 1 < target.len() => {
            return Ok((
                target[..at].to_string(),
                target[at + 1..].to_string(),
            ));
        }
        _ => {
            return Err(PlacementDataError::new(format!(
                "The planning data's target '{target}' is not '<crate>/<folder>'."
            )));
        }
    }
}

/// The sentences map,
/// with non-string entries ignored as the data reader does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentencesOf(value: unknown): Map<string, string>
/// ```
fn sentences_of(value: Option<&Value>) -> BTreeMap<String, String> {
    // The sentences found so far.
    let mut sentences: BTreeMap<String, String> = BTreeMap::new();
    let object = match value.and_then(Value::as_object) {
        Some(found) => found,
        None => return sentences,
    };
    for (name, entry) in object {
        if let Some(text) = entry.as_str() {
            sentences.insert(name.clone(), text.to_string());
        }
    }
    return sentences;
}

/// The target of each single item,
/// refusing any non-string value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemTargetsOf(value: unknown): Map<string, string>
/// ```
fn item_targets_of(value: Option<&Value>) -> Result<BTreeMap<String, String>, PlacementDataError> {
    // The item targets found so far.
    let mut items: BTreeMap<String, String> = BTreeMap::new();
    let object = match value.and_then(Value::as_object) {
        Some(found) => found,
        None => return Ok(items),
    };
    for (key, entry) in object {
        match entry.as_str() {
            Some(target) => {
                items.insert(key.clone(), target.to_string());
            }
            None => {
                return Err(PlacementDataError::new(format!(
                    "The planning data's row for the item '{key}' is not a target folder's name."
                )));
            }
        }
    }
    return Ok(items);
}

/// Read the planning data's `after_the_reformat` section from a JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readPlacementData({ path }: { path: string }): Promise<PlacementData>
/// ```
pub fn read_placement_data(path: &Path) -> Result<PlacementData, PlacementDataError> {
    let path_text: String = path.to_string_lossy().into_owned();
    // The data file's whole text.
    let text: String = match std::fs::read_to_string(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(PlacementDataError::new(format!(
                "The planning data '{path_text}' could not be read: {error}"
            )));
        }
    };
    // The file parsed as JSON, refused by sentence when malformed.
    let parsed: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            return Err(PlacementDataError::new(format!(
                "The planning data '{path_text}' is not JSON: {error}"
            )));
        }
    };
    // The section this reading places every file by.
    let after: &Value = match parsed.get("after_the_reformat") {
        Some(section) if section.is_object() => section,
        _ => {
            return Err(PlacementDataError::new(format!(
                "The planning data '{path_text}' holds no 'after_the_reformat' section."
            )));
        }
    };
    // The raw placements map, refused when absent or not an object.
    let placements_value: &Value = match after.get("placements") {
        Some(value) if value.is_object() => value,
        _ => {
            return Err(PlacementDataError::new(format!(
                "The planning data '{path_text}' holds no 'placements' map."
            )));
        }
    };
    // The rows, each narrowed to the three strings the data writes.
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    if let Some(object) = placements_value.as_object() {
        for (module, value) in object {
            match is_placement_row(value) {
                Some(row) => {
                    rows.insert(module.clone(), row);
                }
                None => {
                    return Err(PlacementDataError::new(format!(
                        "The planning data's row for '{module}' is not [crate, folder, file]."
                    )));
                }
            }
        }
    }
    // The raw folder placement map, refused when absent or not an object.
    let folder_value: &Value = match after.get("folder_placement") {
        Some(value) if value.is_object() => value,
        _ => {
            return Err(PlacementDataError::new(format!(
                "The planning data '{path_text}' holds no 'folder_placement' map."
            )));
        }
    };
    // The targets of each source folder, read as the data writes them.
    let mut folders: BTreeMap<String, Vec<FolderTarget>> = BTreeMap::new();
    if let Some(object) = folder_value.as_object() {
        for (folder, value) in object {
            match folder_targets_of(value) {
                Some(targets) => {
                    folders.insert(folder.clone(), targets);
                }
                None => {
                    return Err(PlacementDataError::new(format!(
                        "The planning data's folder row for '{folder}' is not a list of targets."
                    )));
                }
            }
        }
    }
    // The row names whose files are gone, keeping only string entries.
    let mut gone: Vec<String> = Vec::new();
    if let Some(entries) = after.get("rows_whose_file_is_gone").and_then(Value::as_array) {
        for entry in entries {
            if let Some(name) = entry.as_str() {
                gone.push(name.to_string());
            }
        }
    }
    return Ok(PlacementData {
        placements: rows,
        folder_placement: folders,
        new_target_folders: sentences_of(after.get("new_target_folders")),
        rows_whose_file_is_gone: gone,
        item_placements: item_targets_of(parsed.get("items"))?,
    });
}

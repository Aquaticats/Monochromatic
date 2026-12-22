//! What:
//!  Reading the decided rows under `layout-placement/decided/`.
//! Why:
//!  A row is `{ crate, folder, file, why }` keyed by the file's source path,
//!  and one file of rows holds the decisions of one source folder with its slashes doubled.
//!  A folder with no file of rows or no folder at all answers an empty map.
//!  Captured from `native-source-folder-placement-reading-the-decided-rows.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readDecidedRows, readEveryDecidedRow } from './native-source-folder-placement-reading-the-decided-rows.ts';
//! ```

/// Import the data refusal and row record.
use crate::source_placement::{
    PlacementDataError,
    PlacementRow,
};
/// Import JSON values for row narrowing.
use serde_json::Value;
/// Import sorted maps for deterministic row order.
use std::collections::BTreeMap;
/// Import filesystem reading for injected paths.
use std::path::Path;

/// Whether a file read error is the kernel saying a path is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMissingPathError(error: unknown): boolean { return code === 'ENOENT' || code === 'ENOTDIR'; }
/// ```
fn is_missing_path_error(error: &std::io::Error) -> bool {
    return error.kind() == std::io::ErrorKind::NotFound;
}

/// One decided row's four strings,
/// or None when a field is not a string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isADecidedRow(value: unknown): boolean
/// ```
fn decided_row_of(value: &Value) -> Option<PlacementRow> {
    let object = value.as_object()?;
    let crate_text: Option<&str> = object.get("crate").and_then(Value::as_str);
    let folder_text: Option<&str> = object.get("folder").and_then(Value::as_str);
    let file_text: Option<&str> = object.get("file").and_then(Value::as_str);
    let why_text: Option<&str> = object.get("why").and_then(Value::as_str);
    match (crate_text, folder_text, file_text, why_text) {
        (Some(crate_value), Some(folder_value), Some(file_value), Some(_)) => {
            return Some(PlacementRow {
                crate_name: crate_value.to_string(),
                folder: folder_value.to_string(),
                file: file_value.to_string(),
            });
        }
        _ => return None,
    }
}

/// The name of one folder's decided rows file,
/// with slashes doubled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = `${folder.split('/').join('__')}.json`;
/// ```
fn decided_file_name(folder: &str) -> String {
    return format!("{}.json", folder.replace('/', "__"));
}

/// Read the decided rows of one source folder under an injected decided folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readDecidedRows({ path, folder }: { path: string; folder: string }): Promise<Map<string, PlacementRow>>
/// ```
pub fn read_decided_rows(
    path: &Path,
    folder: &str,
) -> Result<BTreeMap<String, PlacementRow>, PlacementDataError> {
    let file_path = path.join(decided_file_name(folder));
    // The file's text, or absent when no round wrote the file yet.
    let text: String = match std::fs::read_to_string(&file_path) {
        Ok(read) => read,
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(BTreeMap::new());
            }
            return Err(PlacementDataError::new(format!(
                "The decided rows '{}' could not be read: {error}",
                file_path.to_string_lossy()
            )));
        }
    };
    // The file parsed as JSON, refused by sentence when malformed.
    let parsed: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            return Err(PlacementDataError::new(format!(
                "The decided rows '{}' are not JSON: {error}",
                file_path.to_string_lossy()
            )));
        }
    };
    if !parsed.is_object() {
        return Err(PlacementDataError::new(format!(
            "The decided rows '{}' are not one JSON object.",
            file_path.to_string_lossy()
        )));
    }
    // The decided row of each source file.
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    if let Some(object) = parsed.as_object() {
        for (source, value) in object {
            match decided_row_of(value) {
                Some(row) => {
                    rows.insert(source.clone(), row);
                }
                None => {
                    return Err(PlacementDataError::new(format!(
                        "The decided row for '{source}' in '{}' is not {{ crate, folder, file, why }}.",
                        file_path.to_string_lossy()
                    )));
                }
            }
        }
    }
    return Ok(rows);
}

/// Every decided row of the tree,
/// read from every JSON file of the decided folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readEveryDecidedRow({ path }: { path: string }): Promise<Map<string, PlacementRow>>
/// ```
pub fn read_every_decided_row(
    path: &Path
) -> Result<BTreeMap<String, PlacementRow>, PlacementDataError> {
    // The names the decided folder holds, or an empty list when it is absent.
    let mut names: Vec<String> = Vec::new();
    match std::fs::read_dir(path) {
        Ok(entries) => {
            for entry_result in entries {
                let found_entry = match entry_result {
                    Ok(found) => found,
                    Err(error) => {
                        return Err(PlacementDataError::new(format!(
                            "The decided folder '{}' could not be read: {error}",
                            path.to_string_lossy()
                        )));
                    }
                };
                names.push(found_entry.file_name().to_string_lossy().into_owned());
            }
        }
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(BTreeMap::new());
            }
            return Err(PlacementDataError::new(format!(
                "The decided folder '{}' could not be read: {error}",
                path.to_string_lossy()
            )));
        }
    }
    names.sort();
    // Every row, by the source file it decides.
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    for name in names {
        if !name.ends_with(".json") {
            continue;
        }
        // The source folder this file of rows decides, from its name.
        let folder: String = name
            .strip_suffix(".json")
            .unwrap_or(name.as_str())
            .replace("__", "/");
        let one: BTreeMap<String, PlacementRow> = read_decided_rows(path, &folder)?;
        for (source, row) in one {
            rows.insert(source, row);
        }
    }
    return Ok(rows);
}

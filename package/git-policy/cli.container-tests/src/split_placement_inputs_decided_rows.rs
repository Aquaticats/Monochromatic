//! What:
//!  The rows the coordinating session decided under `layout-placement/decided/`,
//!  one file for each source folder.
//! Why:
//!  A file neither the planning rows nor the two rules place has a row here;
//!  the row reader accepts the three-string array and the decided object shape
//!  through the shared `row_of` guard and skips malformed rows while still
//!  refusing a file that holds no object.
//!  File names are processed sorted so duplicate keys resolve deterministically
//!  instead of following the operating system's directory order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-decided-rows.ts
//! ```

/// Import the parsed JSON tree used for each decided row file.
use crate::crate_loop_json_order::{
    OrderedJson,
    ordered_json_from_str,
};
/// Import the shared row record and row guard.
use crate::split_placement_inputs_data_shapes::{
    PlacementRow,
    is_an_object,
    row_of,
};
/// Import the typed read and parse refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the shared reading context.
use crate::split_placement_inputs_reading::ReadingContext;
/// Import the folder and file checks and the text reader.
use crate::split_placement_inputs_sources::{
    is_directory,
    read_text,
};
/// Import the ordered map for decided rows.
/// `BTreeMap` is chosen over `HashMap` so iterating the result is deterministic.
use std::collections::BTreeMap;

/// What:
///  The folder the decided rows of the coordinating session sit in,
///  relative to the repository root.
/// Why:
///  The folder path is reused from the group-record port so one constant names
///  the decided rows folder across readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECIDED_FOLDER = 'package/git-policy/cli/layout-placement/decided';
/// ```
pub const DECIDED_FOLDER: &str = crate::source_groups_group_record::THE_DECIDED_ROWS;

/// What:
///  Read every decided row of one repository root,
///  keyed by the file's path under `src`.
/// Why:
///  A tree with no decided folder or a path that is no folder answers an empty
///  map.
///  A folder with `.json` files reads each in sorted name order,
///  refuses a parsed value that is no object or array with the exact TypeScript
///  sentence,
///  and keeps each row that `row_of` accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function decidedRowsOf(context): Promise<ReadonlyMap<string, PlacementRow>> {
///   const folder = join(context.root, DECIDED_FOLDER);
///   if (!await isDirectory({ path: folder })) return new Map();
///   const listed = await readdir(folder);
///   const perFile = await Promise.all(listed
///     .filter((name) => name.endsWith('.json'))
///     .map(async (name) => ({
///       name,
///       written: JSON.parse(await readText({ path: join(folder, name) })),
///     })));
///   const decided = new Map();
///   for (const one of perFile) {
///     if (!isAnObject(one.written)) {
///       throw new Error(`${DECIDED_FOLDER}/${one.name} holds no object`);
///     }
///     for (const [under, value] of Object.entries(one.written)) {
///       const { row: placed } = rowOf(value);
///       if (placed !== undefined) decided.set(under, placed);
///     }
///   }
///   return decided;
/// }
/// ```
pub fn decided_rows_of(
    context: &ReadingContext
) -> Result<BTreeMap<String, PlacementRow>, SplitPlacementInputsError> {
    // The folder holding the decided row files.
    let folder: std::path::PathBuf = context.root.join(DECIDED_FOLDER);
    if !is_directory(&folder) {
        return Ok(BTreeMap::new());
    }
    // The JSON file names in sorted order; other entries are ignored.
    let entries = match std::fs::read_dir(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(SplitPlacementInputsError::read(&folder, &error));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => {
                return Err(SplitPlacementInputsError::read(&folder, &error));
            }
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".json") {
            names.push(name);
        }
    }
    names.sort();
    // Every accepted row, keyed by its file path under `src`.
    let mut decided: BTreeMap<String, PlacementRow> = BTreeMap::new();
    for name in names {
        // The row file's path and parsed document.
        let file_path: std::path::PathBuf = folder.join(&name);
        let text: String = read_text(&file_path)?;
        let written: OrderedJson = match ordered_json_from_str(&text) {
            Ok(found) => found,
            Err(error) => {
                return Err(SplitPlacementInputsError::parse(
                    &file_path,
                    error.to_string(),
                ));
            }
        };
        if !is_an_object(&written) {
            return Err(SplitPlacementInputsError::not_object(format!(
                "{DECIDED_FOLDER}/{name}"
            )));
        }
        // Object members in document order, or array index keys through
        // `Object.entries`.
        for (under, value) in OrderedJson::entries_of(&written) {
            if let Some(placed) = row_of(&value) {
                let _ = decided.insert(under, placed);
            }
        }
    }
    return Ok(decided);
}

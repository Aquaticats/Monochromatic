//! What:
//!  The target folders the placement data,
//!  the decided rows and the lifts file name,
//!  read into the lists the group check uses.
//! Why:
//!  The check judges every target folder of the three row sources,
//!  and the decided rows are read from the disposable root a caller names.
//!  Captured from `the-group-of-each-target-folder-reading-the-row-sources.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readTheGroupOfEachTargetFolder } from './the-group-of-each-target-folder.ts';
//! ```

/// Import document-ordered JSON and its file reader.
use crate::crate_loop_json_order::OrderedJson;
/// Import the group record reader and its refusal.
use crate::source_groups_group_record::{
    GroupRecordReadError,
    OrderedGroupRecord,
    THE_DECIDED_ROWS,
    THE_GROUP_FILE,
    THE_LIFTED_LIBRARIES,
    THE_PLACEMENT_DATA,
    group_of_record_ordered,
    is_a_record_ordered,
    read_ordered_json,
};
/// Import the lifts file reader.
use crate::source_groups_group_libraries::{
    LibrariesLists,
    libraries_of,
};
/// Import the shared refusal type.
use crate::source_placement_reading_the_group_record::GroupRecordError;
/// Import maps for decided row keys.
use std::collections::BTreeMap;
/// Import paths for the repository root.
use std::path::Path;

/// The target folders and library lists the group check reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementLists = { targets: ReadonlySet<string>; folded: ReadonlySet<string>; lifted: readonly string[] };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlacementLists {
    /// Every target folder,
    /// written `crate/folder`,
    /// in the order the sources name them.
    pub targets: Vec<String>,
    /// The crate names folded into the program.
    pub folded: Vec<String>,
    /// The crate names lifted later,
    /// in lift order.
    pub lifted: Vec<String>,
}

/// One group record and the lists its placement sources give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type { theGroup: TheGroupOfEachTargetFolder; placement: PlacementLists }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupAndPlacement {
    /// The record read in document order.
    pub the_group: OrderedGroupRecord,
    /// The placement lists.
    pub placement: PlacementLists,
}

/// Append one target name when it is not present yet,
/// keeping the first-seen order of the TypeScript set.
fn push_unique(
    targets: &mut Vec<String>,
    target: String,
) {
    if !targets.contains(&target) {
        targets.push(target);
    }
}

/// The placements member when it is an object or array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memberOf({ holder: afterTheReformat, name: 'placements' }).member
/// ```
fn member_of<'value>(
    holder: &'value OrderedJson,
    name: &str,
) -> Option<&'value OrderedJson> {
    for (key, value) in OrderedJson::entries_of(holder) {
        if key != name {
            continue;
        }
        if is_a_record_ordered(&value) {
            return holder.member(name);
        }
        return None;
    }
    return None;
}

/// Every target folder the placement data's three row sources name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// targetFoldersOf({ afterTheReformat })
/// ```
pub fn target_folders_of(after_the_reformat: &OrderedJson) -> Vec<String> {
    // The targets every source names.
    let mut targets: Vec<String> = Vec::new();
    if let Some(placements) = member_of(after_the_reformat, "placements") {
        for (_, row) in OrderedJson::entries_of(placements) {
            let items = match &row {
                OrderedJson::Array(found) => found,
                _ => continue,
            };
            let crate_text = items.first().and_then(OrderedJson::as_str);
            let folder_text = items.get(1).and_then(OrderedJson::as_str);
            match (crate_text, folder_text) {
                (Some(crate_name), Some(folder)) if !folder.is_empty() => {
                    push_unique(&mut targets, format!("{crate_name}/{folder}"));
                }
                _ => {}
            }
        }
    }
    if let Some(folders) = member_of(after_the_reformat, "folder_placement") {
        for (_, written) in OrderedJson::entries_of(folders) {
            let rows = match &written {
                OrderedJson::Array(found) => found,
                _ => continue,
            };
            for row in rows {
                if !is_a_record_ordered(row) {
                    continue;
                }
                if let Some(target) = row.member("target").and_then(OrderedJson::as_str) {
                    push_unique(&mut targets, target.to_string());
                }
            }
        }
    }
    if let Some(added) = member_of(after_the_reformat, "new_target_folders") {
        for (key, _) in OrderedJson::entries_of(added) {
            push_unique(&mut targets, key);
        }
    }
    return targets;
}

/// The target folders the decided rows name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decidedTargetFoldersOf({ decided })
/// ```
pub fn decided_target_folders_of(rows: &[(String, String)]) -> Vec<String> {
    // The targets those rows name.
    let mut targets: Vec<String> = Vec::new();
    for (crate_name, folder) in rows {
        if folder.is_empty() || crate_name.is_empty() {
            continue;
        }
        push_unique(&mut targets, format!("{crate_name}/{folder}"));
    }
    return targets;
}

/// One decided row's crate and folder texts read from its JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rowOf(value)
/// ```
fn decided_row_of(value: &OrderedJson) -> Option<(String, String)> {
    if let OrderedJson::Array(items) = value {
        let crate_text = items.first().and_then(OrderedJson::as_str);
        let folder_text = items.get(1).and_then(OrderedJson::as_str);
        let file_text = items.get(2).and_then(OrderedJson::as_str);
        if let (Some(crate_name), Some(folder), Some(_)) = (crate_text, folder_text, file_text) {
            return Some((crate_name.to_string(), folder.to_string()));
        }
        return None;
    }
    if !is_a_record_ordered(value) {
        return None;
    }
    // The named member's string value, empty when absent or not a string.
    let text_of = |name: &str| -> String {
        return value
            .member(name)
            .and_then(OrderedJson::as_str)
            .unwrap_or("")
            .to_string();
    };
    let crate_name: String = text_of("crate");
    if crate_name.is_empty() {
        return None;
    }
    return Some((crate_name, text_of("folder")));
}

/// The decided rows read under the root,
/// keyed by source path in first-seen order.
struct DecidedRows {
    /// The keys in first-seen order.
    order: Vec<String>,
    /// The row's crate and folder by key.
    rows: BTreeMap<String, (String, String)>,
}

/// Every decided row under `layout-placement/decided/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decided = await decidedRowsOf({ root });
/// ```
fn read_decided_rows(root: &Path) -> Result<DecidedRows, GroupRecordReadError> {
    // The rows found so far.
    let mut decided = DecidedRows {
        order: Vec::new(),
        rows: BTreeMap::new(),
    };
    let folder = root.join(THE_DECIDED_ROWS);
    let metadata = match std::fs::metadata(&folder) {
        Ok(found) => found,
        Err(_) => return Ok(decided),
    };
    if !metadata.is_dir() {
        return Ok(decided);
    }
    let entries = match std::fs::read_dir(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(GroupRecordReadError::failed(
                "Error",
                error.to_string(),
            ));
        }
    };
    // The JSON file names in a stable order.
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => {
                return Err(GroupRecordReadError::failed(
                    "Error",
                    error.to_string(),
                ));
            }
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".json") {
            names.push(name);
        }
    }
    names.sort();
    for name in names {
        let written: OrderedJson = read_ordered_json(&folder.join(&name))?;
        if !is_a_record_ordered(&written) {
            return Err(GroupRecordReadError::failed(
                "Error",
                format!("{THE_DECIDED_ROWS}/{name} holds no object"),
            ));
        }
        for (under, value) in OrderedJson::entries_of(&written) {
            let found = decided_row_of(&value);
            if let Some((crate_name, folder_name)) = found {
                if !decided.rows.contains_key(&under) {
                    decided.order.push(under.clone());
                }
                let _ = decided.rows.insert(under, (crate_name, folder_name));
            }
        }
    }
    return Ok(decided);
}

/// Read the record,
/// the placement data,
/// the decided rows and the lifts file from one root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readTheGroupOfEachTargetFolder({ root })
/// ```
pub fn read_the_group_of_each_target_folder(
    root: &Path
) -> Result<GroupAndPlacement, GroupRecordReadError> {
    // The three record files parsed in document order.
    let record: OrderedJson = read_ordered_json(&root.join(THE_GROUP_FILE))?;
    let lifts: OrderedJson = read_ordered_json(&root.join(THE_LIFTED_LIBRARIES))?;
    let plan: OrderedJson = read_ordered_json(&root.join(THE_PLACEMENT_DATA))?;
    if !is_a_record_ordered(&record) {
        return Err(GroupRecordReadError::Record(GroupRecordError::new(vec![
            format!("{THE_GROUP_FILE} holds no object"),
        ])));
    }
    if !is_a_record_ordered(&lifts) {
        return Err(GroupRecordReadError::Record(GroupRecordError::new(vec![
            format!("{THE_LIFTED_LIBRARIES} holds no object"),
        ])));
    }
    if !is_a_record_ordered(&plan) {
        return Err(GroupRecordReadError::Record(GroupRecordError::new(vec![
            format!("{THE_PLACEMENT_DATA} holds no object"),
        ])));
    }
    // The plan's rows for the reformat.
    let after = match plan.member("after_the_reformat") {
        Some(found) if is_a_record_ordered(found) => found,
        _ => {
            return Err(GroupRecordReadError::Record(GroupRecordError::new(vec![
                format!("{THE_PLACEMENT_DATA} holds no after_the_reformat object"),
            ])));
        }
    };
    // The group record, the lifts lists, the planned targets and the decided targets.
    let the_group: OrderedGroupRecord = match group_of_record_ordered(&record) {
        Ok(found) => found,
        Err(error) => return Err(GroupRecordReadError::Record(error)),
    };
    let libraries: LibrariesLists = match libraries_of(&lifts) {
        Ok(found) => found,
        Err(error) => return Err(GroupRecordReadError::Record(error)),
    };
    let planned: Vec<String> = target_folders_of(after);
    let decided_rows: DecidedRows = read_decided_rows(root)?;
    // The decided rows' crate and folder pairs in first-seen order.
    let mut decided_pairs: Vec<(String, String)> = Vec::new();
    for key in &decided_rows.order {
        if let Some(pair) = decided_rows.rows.get(key) {
            decided_pairs.push(pair.clone());
        }
    }
    let decided_targets: Vec<String> = decided_target_folders_of(&decided_pairs);
    let mut targets: Vec<String> = Vec::new();
    for target in planned {
        push_unique(&mut targets, target);
    }
    for target in decided_targets {
        push_unique(&mut targets, target);
    }
    return Ok(GroupAndPlacement {
        the_group,
        placement: PlacementLists {
            targets,
            folded: libraries.folded,
            lifted: libraries.lifted,
        },
    });
}

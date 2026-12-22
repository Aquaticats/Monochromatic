//! What:
//!  Reading the plan's placement data,
//!  the group shelf file and the decided rows under `layout-placement/decided/`.
//! Why:
//!  Every move decision is data before any file moves,
//!  and a placement row names a module's crate,
//!  target folder and new file name.
//!  Rows read in document order keep a fixture's first row when a file stands
//!  twice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-data.ts (fixture path)
//! ```

/// Import the order-preserving JSON tree.
use crate::crate_loop_json_order::{OrderedJson, ordered_json_from_str};
/// Import the placement row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import ordered maps and sets.
use std::collections::{BTreeMap, BTreeSet};

/// The package folder whose sources are read.
pub const PACKAGE: &str = "package/git-policy/cli";
/// The crate's manifest path.
pub const MANIFEST: &str = "package/git-policy/cli/Cargo.toml";
/// The plan's placement data file.
pub const PLACEMENT_DATA: &str = "doc/planning/cli-git-source-layout-groups.json";
/// The group shelf file path.
pub const GROUPS_FILE: &str = "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json";
/// The decided rows folder.
const DECIDED_FOLDER: &str = "package/git-policy/cli/layout-placement/decided";

/// Where each target folder stands after the move,
/// when the group file holds
/// both its target-folder and library maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetStands = { shelfOf: Map<string, string>; crateOfSpelledFolder: Map<string, string>; liftedCrates: Set<string> };
/// ```
#[derive(Debug, Clone, Default)]
pub struct TargetStands {
    // The shelf each target folder stands under, keyed `crate/folder`.
    pub shelf_of: BTreeMap<String, String>,
    // The crate each spelled folder names, for lifted libraries.
    pub crate_of_spelled_folder: BTreeMap<String, String>,
    // The crate names the split lifts.
    pub lifted_crates: BTreeSet<String>,
}

/// The plan's placement data as the placement step holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementData = { placements: Map<string, PlacementRow>; folderTargets: Map<string, string[]>; decided: Map<string, PlacementRow>; stands?: TargetStands; level: string };
/// ```
#[derive(Debug, Clone, Default)]
pub struct PlacementData {
    // Each module's planning row.
    pub placements: BTreeMap<String, PlacementRow>,
    // Each source folder's target list.
    pub folder_targets: BTreeMap<String, Vec<String>>,
    // Each decided row keyed by its source path.
    pub decided: BTreeMap<String, PlacementRow>,
    // Where target folders stand, when the group file holds the full maps.
    pub stands: Option<TargetStands>,
    // The leading segment every path key carries, or empty.
    pub level: String,
}

// Read one text file, naming what failed.
pub(crate) fn read_text_file(path: &std::path::Path) -> Result<String, String> {
    return match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => Err(format!("{}: {error}", path.display())),
    };
}

// Parse one JSON text, naming the file when it is invalid.
pub(crate) fn parse_json_file(path: &std::path::Path, text: &str) -> Result<OrderedJson, String> {
    return match ordered_json_from_str(text) {
        Ok(value) => Ok(value),
        Err(error) => Err(format!("{} is not valid JSON: {error}", path.display())),
    };
}

// Read one placement row from a value that is either [crate, folder, file] or
// an object naming crate, folder and file.
fn row_from(value: &OrderedJson) -> Option<PlacementRow> {
    let items: &[OrderedJson] = value.items();
    if items.len() == 3 {
        let crate_name: String = items[0].as_str()?.to_string();
        let folder: String = items[1].as_str()?.to_string();
        let file: String = items[2].as_str()?.to_string();
        return Some(PlacementRow {
            crate_name,
            folder,
            file,
        });
    }
    let crate_name: String = value.member("crate")?.as_str()?.to_string();
    if crate_name.is_empty() {
        return None;
    }
    let folder: String = match value.member("folder") {
        Some(found) => found.as_str()?.to_string(),
        None => String::new(),
    };
    let file: String = match value.member("file") {
        Some(found) => found.as_str()?.to_string(),
        None => String::new(),
    };
    return Some(PlacementRow {
        crate_name,
        folder,
        file,
    });
}

// Read the placements map and folder targets from after_the_reformat.
fn read_plan_maps(
    parsed: &OrderedJson,
    path: &std::path::Path,
) -> Result<(BTreeMap<String, PlacementRow>, BTreeMap<String, Vec<String>>), String> {
    let after: &OrderedJson = match parsed.member("after_the_reformat") {
        Some(value) => value,
        None => return Err(format!("{} holds no after_the_reformat object", path.display())),
    };
    let placements_value: &OrderedJson = match after.member("placements") {
        Some(value) if !value.members().is_empty() || matches!(value, OrderedJson::Object(_)) => value,
        _ => return Err(format!("{} holds no placements map", path.display())),
    };
    let mut placements: BTreeMap<String, PlacementRow> = BTreeMap::new();
    for (module, value) in placements_value.members() {
        let row: PlacementRow = match row_from(value) {
            Some(found) => found,
            None => {
                return Err(format!(
                    "{}: row for '{module}' is not [crate, folder, file]",
                    path.display()
                ));
            }
        };
        let _ = placements.insert(module.clone(), row);
    }
    let folder_value: &OrderedJson = match after.member("folder_placement") {
        Some(value) => value,
        None => return Err(format!("{} holds no folder_placement map", path.display())),
    };
    let mut folder_targets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (folder, value) in folder_value.members() {
        let mut targets: Vec<String> = Vec::new();
        if matches!(value, OrderedJson::Array(_)) {
            for entry in value.items() {
                if let Some(target) = entry
                    .member("target")
                    .and_then(|field| return field.as_str())
                    && entry.member("files").is_some()
                {
                    targets.push(target.to_string());
                }
            }
        }
        let _ = folder_targets.insert(folder.clone(), targets);
    }
    return Ok((placements, folder_targets));
}

// Read every decided row file under the decided folder.
fn read_decided_rows(root: &std::path::Path) -> Result<BTreeMap<String, PlacementRow>, String> {
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    let folder_path: std::path::PathBuf = root.join(DECIDED_FOLDER);
    let entries = match std::fs::read_dir(&folder_path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(rows),
        Err(error) => return Err(format!("{}: {error}", folder_path.display())),
    };
    let mut names: Vec<String> = Vec::new();
    for listed in entries {
        let directory_entry = match listed {
            Ok(found) => found,
            Err(error) => return Err(format!("{}: {error}", folder_path.display())),
        };
        let name: String = directory_entry
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".json") {
            names.push(name);
        }
    }
    names.sort();
    for name in names {
        let file_path: std::path::PathBuf = folder_path.join(&name);
        let text: String = read_text_file(&file_path)?;
        let parsed: OrderedJson = parse_json_file(&file_path, &text)?;
        if !matches!(parsed, OrderedJson::Object(_)) {
            return Err(format!("{} is not one JSON object", file_path.display()));
        }
        for (source, value) in parsed.members() {
            let crate_name: String = match value
                .member("crate")
                .and_then(|field| return field.as_str())
            {
                Some(field_text) => field_text.to_string(),
                None => return Err(format!("decided row for '{source}' is malformed")),
            };
            let folder: String = match value
                .member("folder")
                .and_then(|field| return field.as_str())
            {
                Some(field_text) => field_text.to_string(),
                None => return Err(format!("decided row for '{source}' is malformed")),
            };
            let file: String = match value
                .member("file")
                .and_then(|field| return field.as_str())
            {
                Some(field_text) => field_text.to_string(),
                None => return Err(format!("decided row for '{source}' is malformed")),
            };
            if value
                .member("why")
                .and_then(|field| return field.as_str())
                .is_none()
            {
                return Err(format!("decided row for '{source}' is malformed"));
            }
            let _ = rows.insert(
                source.clone(),
                PlacementRow {
                    crate_name,
                    folder,
                    file,
                },
            );
        }
    }
    return Ok(rows);
}

// Read the group shelf file when it holds both maps this reading needs.
fn read_target_stands(root: &std::path::Path) -> Option<TargetStands> {
    let file_path: std::path::PathBuf = root.join(GROUPS_FILE);
    let text: String = std::fs::read_to_string(&file_path).ok()?;
    let parsed: OrderedJson = ordered_json_from_str(&text).ok()?;
    let target_folders: &OrderedJson = parsed.member("target_folders")?;
    let libraries: &OrderedJson = parsed.member("libraries")?;
    let mut stands: TargetStands = TargetStands::default();
    for (key, row) in target_folders.members() {
        let shelf: &str = row.member("stands_under")?.as_str()?;
        let _ = stands.shelf_of.insert(key.clone(), shelf.to_string());
    }
    for (crate_name, row) in libraries.members() {
        let spelled: &str = row.member("spelled_as")?.as_str()?;
        let state: &str = row.member("stands")?.as_str()?;
        if state != "lifted" {
            continue;
        }
        let _ = stands.lifted_crates.insert(crate_name.clone());
        let _ = stands
            .crate_of_spelled_folder
            .insert(spelled.to_string(), crate_name.clone());
    }
    return Some(stands);
}

// The leading segment every path key carries, or empty when keys disagree.
fn level_of_paths(
    decided: &BTreeMap<String, PlacementRow>,
    folder_targets: &BTreeMap<String, Vec<String>>,
) -> String {
    let mut segments: BTreeSet<String> = BTreeSet::new();
    for key in decided.keys() {
        let first: &str = key.split('/').next().unwrap_or("");
        let _ = segments.insert(first.to_string());
    }
    for key in folder_targets.keys() {
        let first: &str = key.split('/').next().unwrap_or("");
        let _ = segments.insert(first.to_string());
    }
    if segments.len() != 1 {
        return String::new();
    }
    return segments.into_iter().next().unwrap_or_default();
}

/// Read the plan's placement data from one repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementDataOf({ root });
/// ```
pub fn placement_data_of(root: &std::path::Path) -> Result<PlacementData, String> {
    let data_path: std::path::PathBuf = root.join(PLACEMENT_DATA);
    let text: String = read_text_file(&data_path)?;
    let parsed: OrderedJson = parse_json_file(&data_path, &text)?;
    if !matches!(parsed, OrderedJson::Object(_)) {
        return Err(format!("{} holds no object", PLACEMENT_DATA));
    }
    let (placements, folder_targets): (
        BTreeMap<String, PlacementRow>,
        BTreeMap<String, Vec<String>>,
    ) = read_plan_maps(&parsed, &data_path)?;
    let decided: BTreeMap<String, PlacementRow> = read_decided_rows(root)?;
    let stands: Option<TargetStands> = read_target_stands(root);
    let level: String = level_of_paths(&decided, &folder_targets);
    return Ok(PlacementData {
        placements,
        folder_targets,
        decided,
        stands,
        level,
    });
}

/// The path a key of the plan spells a standing path with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keyOfStandingPath({ pathUnderSource, level });
/// ```
pub fn key_of_standing_path(path_under_source: &str, level: &str) -> String {
    if level.is_empty() || path_under_source.starts_with(&format!("{level}/")) {
        return path_under_source.to_string();
    }
    return format!("{level}/{path_under_source}");
}

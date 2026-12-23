//! What:
//!  The path,
//!  target-folder and destination-key helpers the placement row reader stands on.
//! Why:
//!  Module names,
//!  old-index and sidecar names,
//!  standing keys and the shelf lookup are shared arithmetic,
//!  kept out of the row-order reader so each file stays small and readable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-source-paths.ts
//! ```

/// Import the placement data and target shelf records.
use crate::crate_loop_placement_data::{PlacementData, TargetStands};
/// Import the placement row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import ordered collections.
use std::collections::btree_map::Entry;
/// Import ordered maps and sets.
///
/// What:
///     `BTreeMap` keeps its keys sorted and `BTreeSet` keeps its values sorted without repeats;
///     their siblings `HashMap` and `HashSet` make no order promise.
/// Why:
///     the helpers answer ordered maps and sets,
///     so the reading's records come out in one fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(); new Set();
/// ```
use std::collections::{BTreeMap, BTreeSet};

/// The module a file declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moduleOf({ pathUnderSource });
/// ```
pub fn module_of(path_under_source: &str) -> String {
    let segments: Vec<&str> = path_under_source.split('/').collect();
    let name: &str = segments.last().copied().unwrap_or("");
    let stem: &str = name.strip_suffix(".rs").unwrap_or(name);
    if stem != "mod" {
        return stem.to_string();
    }
    return match segments.len() >= 2 {
        true => segments[segments.len() - 2].to_string(),
        false => String::new(),
    };
}

/// The folder a file sits in,
/// as a path under the crate's `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folderOf({ pathUnderSource });
/// ```
pub fn folder_of(path_under_source: &str) -> String {
    return match path_under_source.rfind('/') {
        Some(index) => path_under_source[..index].to_string(),
        None => String::new(),
    };
}

/// Whether a path is an old folder index file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isOldIndexFile({ pathUnderSource });
/// ```
pub fn is_old_index(path_under_source: &str) -> bool {
    return path_under_source
        .rsplit('/')
        .next()
        .map(|name| return name == "mod.rs")
        .unwrap_or(false);
}

/// Whether a path is a sidecar following its subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isSidecar({ pathUnderSource });
/// ```
pub fn is_sidecar(path_under_source: &str) -> bool {
    return path_under_source.ends_with("_tests.rs");
}

/// The own name of a folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folderNameOf(folder);
/// ```
pub fn folder_name_of(folder: &str) -> String {
    return folder
        .split('/')
        .next_back()
        .unwrap_or("")
        .to_string();
}

/// The key a row's destination and a file's standing place are looked up by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standingKeyOf({ folder, file });
/// ```
pub fn standing_key(folder: &str, file: &str) -> String {
    return format!("{}/{}", folder_name_of(folder), file);
}

/// The file name of a path without its folder and `.rs` ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeOf({ pathUnderSource }).file;
/// ```
pub fn place_file_of(path_under_source: &str) -> String {
    let name: &str = path_under_source
        .rsplit('/')
        .next()
        .unwrap_or("");
    return name.strip_suffix(".rs").unwrap_or(name).to_string();
}

/// Read the manifest's `[[test]]` roots under `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// testTargetsOf({ root });
/// ```
pub fn test_targets_of(manifest_text: &str) -> BTreeSet<String> {
    let mut targets: BTreeSet<String> = BTreeSet::new();
    let mut section: String = String::new();
    for line in manifest_text.split('\n') {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed.to_string();
            continue;
        }
        if section != "[[test]]" || !trimmed.starts_with("path") {
            continue;
        }
        if let Some(written) = crate::crate_loop_crate_manifest::value_of(trimmed, "path")
            && let Some(rest) = written.strip_prefix("src/")
        {
            let _ = targets.insert(rest.to_string());
        }
    }
    return targets;
}

/// Hold one row at the place its file stands,
/// forgetting a doubled place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hold({ at, row, held, doubled });
/// ```
pub fn hold_row(
    held: &mut BTreeMap<String, PlacementRow>,
    doubled: &mut BTreeSet<String>,
    at: String,
    row: &PlacementRow,
) {
    if doubled.contains(&at) {
        return;
    }
    match held.entry(at.clone()) {
        Entry::Vacant(vacant) => {
            let _ = vacant.insert(row.clone());
            return;
        }
        Entry::Occupied(_) => {}
    }
    let _ = held.remove(&at);
    let _ = doubled.insert(at);
}

/// What:
///  answer the folder one row's target sits in inside its crate,
///  taken from the shelf its `crate/folder` key stands under;
///  the second value names the key whose shelf is missing,
///  when the group data holds none.
/// Why:
///  `target_folder_under_source` needs that standing folder,
///  and a missing shelf stops it instead of guessing a folder.
/// An empty target folder answers empty with no missing key,
///  and a lifted crate answers its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shelf = stands.shelfOf.get(`${row.crate}/${row.folder}`);
/// if (shelf === undefined) return ['', key];
/// return [shelf === row.folder ? row.folder : `${shelf}/${row.folder}`, undefined];
/// ```
fn standing_in(stands: &TargetStands, row: &PlacementRow) -> Option<(String, Option<String>)> {
    if row.folder.is_empty() {
        return Some((String::new(), None));
    }
    let key: String = format!("{}/{}", row.crate_name, row.folder);
    let shelf: &str = match stands.shelf_of.get(&key) {
        Some(found) => found.as_str(),
        None => return Some((String::new(), Some(key))),
    };
    if stands.lifted_crates.contains(&row.crate_name) {
        return Some((row.folder.clone(), None));
    }
    let above: &str = if shelf == row.folder { "" } else { shelf };
    let folder: String = if above.is_empty() {
        row.folder.clone()
    } else {
        format!("{above}/{}", row.folder)
    };
    return Some((folder, None));
}

/// What:
///  answer the path under a crate's source folder where one row's target folder stands:
///  the spelled folder of the crate holding the standing folder,
///  or nothing when its shelf is missing.
/// Why:
///  the placement reader compares that path against a source path
///  to recognise a folder whose files all move into one target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [standing, missing] = standingIn(stands, row);
/// if (missing) return undefined;
/// return spelled ? (standing ? `${spelled}/${standing}` : spelled) : standing;
/// ```
fn target_folder_under_source(stands: &TargetStands, row: &PlacementRow) -> Option<String> {
    let (standing, missing) = standing_in(stands, row)?;
    if missing.is_some() {
        return None;
    }
    for (spelled, crate_name) in &stands.crate_of_spelled_folder {
        if *crate_name == row.crate_name {
            if standing.is_empty() {
                return Some(spelled.clone());
            }
            return Some(format!("{spelled}/{standing}"));
        }
    }
    return Some(standing);
}

/// The whole source folders that one target covers,
/// keyed by the target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wholeFolderAtOf({ data });
/// ```
pub fn whole_folder_at_of(data: &PlacementData) -> BTreeMap<String, PlacementRow> {
    let mut found: BTreeMap<String, PlacementRow> = BTreeMap::new();
    let stands: &TargetStands = match &data.stands {
        Some(value) => value,
        None => return found,
    };
    for targets in data.folder_targets.values() {
        if targets.len() != 1 {
            continue;
        }
        let target: &String = &targets[0];
        let slash: usize = match target.find('/') {
            Some(index) if index > 0 => index,
            _ => continue,
        };
        let row: PlacementRow = PlacementRow {
            crate_name: target[..slash].to_string(),
            folder: target[slash + 1..].to_string(),
            file: String::new(),
        };
        let path: String = match target_folder_under_source(stands, &row) {
            Some(value) if !value.is_empty() => value,
            _ => continue,
        };
        let _ = found.entry(path).or_insert(row);
    }
    return found;
}

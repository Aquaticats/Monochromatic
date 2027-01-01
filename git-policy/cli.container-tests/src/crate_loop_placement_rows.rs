//! What:
//!  One file's placement in the plan's order:
//!  a planning row of its module,
//!  a row whose file stands where it stands,
//!  the split rule,
//!  the one target of its source folder,
//!  and a decided row.
//! Why:
//!  Old folder indexes and sidecars are no row's own:
//!  an index follows its folder's files and a sidecar follows its subject.
//!  The reading only needs the target folder and crate,
//!  while every other rule keeps the same order as the mover.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements-one-files-place.ts
//! ```

/// Import the placement data and its path-key helper.
use crate::crate_loop_placement_data::{
    PlacementData,
    key_of_standing_path,
};
/// Import the placement row helpers.
///
/// What:
///     `module_of`,
///     `folder_of` and `folder_name_of` read a path's module and folders,
///     `is_old_index` and `is_sidecar` recognise index and sidecar files,
///     `standing_key` builds a row's destination key,
///     `hold_row` keeps the first row of a destination,
///     `test_targets_of` reads the manifest's test roots,
///     and `whole_folder_at_of` reads whole-folder targets;
///     their sibling `crate_loop_placement_data` reads the plan files.
/// Why:
///     `Placements::new` and `row_of` build their indexes and place one file through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderOf, holdRow, moduleOf, standingKey, ... } from './the-crate-split-rounds-left-source-paths.ts';
/// ```
use crate::crate_loop_placement_rows_helpers::{
    folder_name_of,
    folder_of,
    hold_row,
    is_old_index,
    is_sidecar,
    module_of,
    place_file_of,
    standing_key,
    test_targets_of,
    whole_folder_at_of,
};
/// Import the placement row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import ordered collections.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// The placements built once for every file of one reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placements = { rowOf: (pathUnderSource: string) => { row?: PlacementRow } };
/// ```
pub struct Placements {
    /// The plan's data (placements,
    /// target lists,
    /// decided rows,
    /// stands and level) the indexes are built from.
    data: PlacementData,
    /// Planning rows by their destination standing key,
    /// kept to one row per destination.
    planned_at: BTreeMap<String, PlacementRow>,
    /// Planning row keys grouped by the target folder's own name.
    planned_in_folder: BTreeMap<String, Vec<String>>,
    /// Decided rows by their destination standing key.
    decided_at: BTreeMap<String, PlacementRow>,
    /// Whole source folders keyed by the target folder's path under the crate's `src`.
    whole_folder_at: BTreeMap<String, PlacementRow>,
    /// The modules standing in each source folder,
    /// excluding old indexes and sidecars.
    standing_by_folder: BTreeMap<String, Vec<String>>,
    /// Every source path under the crate's `src` that the tree holds.
    paths: BTreeSet<String>,
    /// The test-target roots under the crate's `src`,
    /// read from the crate manifest.
    test_targets: BTreeSet<String>,
}

/// What:
///  `impl Placements` builds the placement indexes once for a whole reading
///  and answers where one file goes in the plan's order.
/// Why:
///  many files are placed against the same plan,
///  so the maps are built once instead of for each file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placements: Placements = { rowOf: (path) => ... };
/// ```
impl Placements {
    /// Build the placement reader over one tree's files and texts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placementsIn({ data, tree });
    /// ```
    pub fn new(
        data: PlacementData,
        files: &[String],
        texts: &BTreeMap<String, String>,
        manifest_text: &str,
    ) -> Placements {
        let mut planned_at: BTreeMap<String, PlacementRow> = BTreeMap::new();
        let mut doubled: BTreeSet<String> = BTreeSet::new();
        let mut planned_in_folder: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (key, row) in &data.placements {
            let at: String = standing_key(&row.folder, &row.file);
            hold_row(&mut planned_at, &mut doubled, at, row);
            let folder_name: String = folder_name_of(&row.folder);
            let list = planned_in_folder.entry(folder_name).or_default();
            list.push(key.clone());
        }
        let mut decided_at: BTreeMap<String, PlacementRow> = BTreeMap::new();
        let mut decided_doubled: BTreeSet<String> = BTreeSet::new();
        for row in data.decided.values() {
            let at: String = standing_key(&row.folder, &row.file);
            hold_row(&mut decided_at, &mut decided_doubled, at, row);
        }
        let mut standing_by_folder: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut paths: BTreeSet<String> = BTreeSet::new();
        for path in files {
            let _ = paths.insert(path.clone());
            if is_old_index(path) || is_sidecar(path) {
                continue;
            }
            let folder: String = folder_of(path);
            let list = standing_by_folder.entry(folder).or_default();
            let module: String = module_of(path);
            if !list.contains(&module) {
                list.push(module);
            }
        }
        let whole_folder_at: BTreeMap<String, PlacementRow> = whole_folder_at_of(&data);
        let test_targets: BTreeSet<String> = test_targets_of(manifest_text);
        let _ = texts;
        return Placements {
            data,
            planned_at,
            planned_in_folder,
            decided_at,
            whole_folder_at,
            standing_by_folder,
            paths,
            test_targets,
        };
    }

    /// What:
    ///  answer the modules standing in one source folder,
    ///  or an empty list when none stands there.
    /// Why:
    ///  `placement_in` and `index_target_folders` read a folder's modules through this lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standingByFolder.get(folder) ?? [];
    /// ```
    fn standing_of(
        &self,
        folder: &str,
    ) -> Vec<String> {
        return match self.standing_by_folder.get(folder) {
            Some(found) => found.clone(),
            None => Vec::new(),
        };
    }

    /// One file's placement by the plan's order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placementIn({ data, index, pathUnderSource, standing });
    /// ```
    pub fn placement_in(
        &self,
        path_under_source: &str,
        standing: &[String],
    ) -> Option<PlacementRow> {
        let module: String = module_of(path_under_source);
        let folder: String = folder_of(path_under_source);
        let file: String = place_file_of(path_under_source);
        if let Some(row) = self.data.placements.get(&module) {
            return Some(row.clone());
        }
        if let Some(row) = self.planned_at.get(&standing_key(&folder, &file)) {
            return Some(row.clone());
        }
        let mut longest: String = String::new();
        let names: Vec<String> = if standing.is_empty() {
            self.data.placements.keys().cloned().collect()
        } else {
            let mut all: Vec<String> = standing.to_vec();
            if let Some(placed) = self.planned_in_folder.get(&folder_name_of(&folder)) {
                all.extend(placed.iter().cloned());
            }
            all
        };
        for placed in names {
            if !self.data.placements.contains_key(&placed) {
                continue;
            }
            if placed.len() >= module.len() || placed.len() <= longest.len() {
                continue;
            }
            if module.starts_with(&format!("{placed}_")) {
                longest = placed;
            }
        }
        if !longest.is_empty()
            && let Some(row) = self.data.placements.get(&longest)
        {
            return Some(PlacementRow {
                crate_name: row.crate_name.clone(),
                folder: row.folder.clone(),
                file: module,
            });
        }
        if let Some(row) = self.one_target_of(&folder, &module) {
            return Some(row);
        }
        let key: String = key_of_standing_path(path_under_source, &self.data.level);
        if let Some(row) = self.data.decided.get(&key) {
            return Some(row.clone());
        }
        if let Some(row) = self.decided_at.get(&standing_key(&folder, &file)) {
            return Some(row.clone());
        }
        if let Some(whole) = self.whole_folder_at.get(&folder) {
            return Some(PlacementRow {
                crate_name: whole.crate_name.clone(),
                folder: whole.folder.clone(),
                file: module,
            });
        }
        return None;
    }

    /// What:
    ///  answer the one target row of a source folder when its target list names a single crate and single folder,
    ///  and nothing when the list is empty or names several targets.
    /// Why:
    ///  a folder whose files share one target can be placed as a whole without reading every file's own row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const targets = folderTargets.get(key); if (!targets?.length) return undefined;
    /// const [crate, folder] = targets[0].split('/'); if (!targets.every((t) => t === targets[0])) return undefined;
    /// return { crate, folder, file: module };
    /// ```
    fn one_target_of(
        &self,
        folder: &str,
        module: &str,
    ) -> Option<PlacementRow> {
        let key: String = key_of_standing_path(folder, &self.data.level);
        let targets: &Vec<String> = self.data.folder_targets.get(&key)?;
        if targets.is_empty() {
            return None;
        }
        let mut crates: BTreeSet<String> = BTreeSet::new();
        let mut folders: BTreeSet<String> = BTreeSet::new();
        for target in targets {
            let mut pieces = target.splitn(2, '/');
            let crate_name: &str = pieces.next()?;
            let into: &str = pieces.next().unwrap_or("");
            let _ = crates.insert(crate_name.to_string());
            let _ = folders.insert(into.to_string());
        }
        if crates.len() != 1 || folders.len() != 1 {
            return None;
        }
        return Some(PlacementRow {
            crate_name: crates.into_iter().next()?,
            folder: folders.into_iter().next()?,
            file: module.to_string(),
        });
    }

    /// What:
    ///  answer the distinct crate and target folder pairs that the files of an old index's folder place into,
    ///  skipping indexes and sidecars.
    /// Why:
    ///  an index follows the files of its own folder,
    ///  and the index itself has no row of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const found = new Set(); for (const path of paths) if (inFolder && !index && !sidecar) found.add(rowOf(path));
    /// ```
    fn index_target_folders(
        &self,
        folder: &str,
    ) -> Vec<(String, String)> {
        let mut found: BTreeSet<(String, String)> = BTreeSet::new();
        let prefix: String = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        for path in &self.paths {
            if path == &format!("{folder}/mod.rs") {
                continue;
            }
            if !prefix.is_empty() && !path.starts_with(&prefix) {
                continue;
            }
            if path.ends_with("/mod.rs") || is_sidecar(path) {
                continue;
            }
            let child_folder: String = folder_of(path);
            let standing: Vec<String> = self.standing_of(&child_folder);
            if let Some(row) = self.placement_in(path, &standing) {
                let _ = found.insert((row.crate_name, row.folder));
            }
        }
        return found.into_iter().collect();
    }

    /// Where one file goes,
    /// in the plan's order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placements.rowOf(pathUnderSource);
    /// ```
    pub fn row_of(
        &self,
        path_under_source: &str,
    ) -> Option<PlacementRow> {
        if is_old_index(path_under_source) && !self.paths.contains(path_under_source) {
            return None;
        }
        let named_by_manifest: bool = self.test_targets.contains(path_under_source);
        let placed_by_own_row: bool = (!is_old_index(path_under_source)
            && !is_sidecar(path_under_source))
            || named_by_manifest;
        let folder: String = folder_of(path_under_source);
        if !placed_by_own_row {
            if is_old_index(path_under_source) {
                let targets: Vec<(String, String)> = self.index_target_folders(&folder);
                if targets.len() == 1 {
                    let (crate_name, target): (String, String) = targets[0].clone();
                    return Some(PlacementRow {
                        crate_name,
                        folder: target,
                        file: "mod".to_string(),
                    });
                }
                if targets.len() > 1 {
                    return self.whole_folder_at.get(&folder).cloned();
                }
            }
            let standing: Vec<String> = self.standing_of(&folder);
            let row: Option<PlacementRow> = self.placement_in(path_under_source, &standing);
            if is_old_index(path_under_source) && row.is_none() {
                return self.whole_folder_at.get(&folder).cloned();
            }
            return row;
        }
        let standing: Vec<String> = self.standing_of(&folder);
        return self.placement_in(path_under_source, &standing);
    }
}

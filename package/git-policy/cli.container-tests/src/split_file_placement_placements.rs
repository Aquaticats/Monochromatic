//! What:
//!  The placing of every file of one crate,
//!  read in the placement guide's order over the plan's rows and the tree's facts,
//!  with the old index and sidecar rules delegated to the mover's one rule.
//! Why:
//!  One reading serves one file's placement and the mover's rule so the two cannot name two folders for one file,
//!  and the pending tree and folder file readers feed prepared typed records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements-one-files-place.ts
//! ```

/// Import the current placement data and row records.
use crate::crate_loop_placement_data::PlacementData as LoopPlacementData;
/// Import the row shape the current loop's decided map holds.
///
/// What:
///     `PlacementRow` is one placement row:
///     crate,
///     target folder and new file name;
///     its sibling `source_placement::PlacementRow` is the same shape under the mover's own type.
/// Why:
///     the reading converts the mover's row into this row for the shared answer record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacementRow } from './crate-loop-reading-steps.ts';
/// ```
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the mover records and the one file answer.
use crate::source_placement::{
    OneFilesPlacement,
    PlacementRow as SourcePlacementRow,
};
/// Import the mover's one rule and split check.
use crate::split_file_placement_mover_rule::{
    is_split_into_other_folders,
    placement_of_one_file,
};
/// Import the reader of the module name a file's path gives it.
///
/// What:
///     `module_of_file` is the module name of a Rust file,
///     its file name without `.rs`;
///     its sibling a full path would keep the folders the module does not name.
/// Why:
///     the placement rule looks a file up by the module name its path under `src` spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { moduleOfFile } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::module_of_file;
/// Import the level and target folder helpers.
use crate::split_file_placement_level::{
    level_of_data_paths,
    standing_twice_under,
};
/// Import the target folder record and the reader that lists them.
///
/// What:
///     `PlacementTargetFolder` is one target folder the plan's data names,
///     written as the `crate/folder` row that names it,
///     and `target_folders_of` lists the folders the plan names as target folders;
///     their sibling the raw folder names would lose the crate each path stands under.
/// Why:
///     the reading is handed the prepared record of every target folder once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { targetFoldersOf, type PlacementTargetFolder } from './split-file-placement-target-folders.ts';
/// ```
use crate::split_file_placement_target_folders::{
    PlacementTargetFolder,
    target_folders_of,
};
/// Import the answer records and refusal of this placement reading.
///
/// What:
///     `PlacementOfFile` is one file's placed row and rule,
///     `PlacementRule` is the rule the placement came from,
///     `PlacementError` is the typed refusal,
///     and `PlacementFolderFiles` is the prepared file list of each folder;
///     their sibling loose strings would let the answer and its rule drift apart.
/// Why:
///     the reading answers one typed record per file and refuses with this error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlacementError, PlacementOfFile, PlacementRule, type PlacementFolderFiles } from './split-file-placement-types.ts';
/// ```
use crate::split_file_placement_types::{
    PlacementError,
    PlacementFolderFiles,
    PlacementOfFile,
    PlacementRule,
};
/// Import the placement order,
/// row rule and index.
use crate::split_placement_destinations::{
    PlacementIndex,
    RowRule,
    placement_in,
    placement_index_in,
};
/// Import the shared crate-split placement facts.
use crate::split_rust_source_paths::{
    PlacementDataWithTheFacts,
    PlacementTree,
    TheMoversReading,
    WhereEachTargetFolderStands,
};
/// Import the source path predicates and folder helper.
use crate::split_rust_source_paths_paths::{
    folder_of,
    is_old_index_file,
    is_placed_by_its_own_row,
};
/// Import ordered maps and a path separator.
use std::collections::BTreeMap;
/// Import the separator this platform writes between path segments.
///
/// What:
///     `MAIN_SEPARATOR` is the character this platform uses in a filesystem path,
///     `/` on this machine's systems;
///     its sibling `'/'` would leave a Windows backslash in the data's keys.
/// Why:
///     a path the platform spells with its own separator is written with `/` to match the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sep } from 'node:path';
/// ```
use std::path::MAIN_SEPARATOR;

/// The prepared facts one placement reading is handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { data: PlacementDataWithTheFacts; tree?: PlacementTree };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct PlacementsInput<'a> {
    /// The plan's data with the facts its own reader built.
    pub data: &'a PlacementDataWithTheFacts,
    /// The tree's prepared facts,
    /// and none to fall back on the data's tree.
    pub tree: Option<&'a PlacementTree>,
}

/// The placing of every file of one crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placements = { rowOf; rowOfTheFileStandingHere; stands? };
/// ```
#[derive(Debug, Clone)]
pub struct Placements<'a> {
    /// The caller's data,
    /// kept for the standings accessor.
    data: &'a PlacementDataWithTheFacts,
    /// The data in the destination module's placement data shape.
    loop_data: LoopPlacementData,
    /// The rows of the data read once for every file.
    index: PlacementIndex,
    /// The caller's tree,
    /// and none when the caller handed none.
    tree: Option<&'a PlacementTree>,
    /// The tree's facts,
    /// the caller's or the data's own.
    facts: Option<&'a PlacementTree>,
    /// The mover's own reading of the data,
    /// when the data holds it.
    mover: Option<&'a TheMoversReading>,
    /// Files of the chosen tree,
    /// including sidecars that have to follow the files they test.
    files: Option<PlacementFolderFiles>,
    /// The folders the plan names as target folders.
    target_folders: BTreeMap<String, PlacementTargetFolder>,
}

/// Read the placing of every file of one crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementsIn({ data, tree });
/// ```
pub fn placements_in<'a>(
    input: PlacementsInput<'a>
) -> Result<Placements<'a>, PlacementError> {
    let data: &'a PlacementDataWithTheFacts = input.data;
    // The data in the destination module's shape, with its level read from
    // the path keys.
    let loop_data = LoopPlacementData {
        placements: data.placements.clone(),
        folder_targets: data.folder_targets.clone(),
        decided: data.decided.clone(),
        stands: data
            .stands
            .as_ref()
            .map(|found| return found.stands.clone()),
        level: level_of_data_paths(data),
    };
    // The rows read once for every file.
    let index: PlacementIndex = placement_index_in(&loop_data);
    // The tree's facts: the caller's own walk, otherwise the data's own.
    let facts: Option<&'a PlacementTree> = input.tree.or(data.tree.as_ref());
    // The mover needs the same walk that supplied the placement rules.
    // Compute the lists here so a caller cannot omit the module indexes and test files.
    let files = facts.map(|tree| {
        let targets = data.test_targets.clone().unwrap_or_default();
        return crate::split_placement_tree::files_of_each_folder_of(tree, &targets);
    });
    // The folders the plan names as target folders.
    let target_folders: BTreeMap<String, PlacementTargetFolder> =
        target_folders_of(data);
    return Ok(Placements {
        data,
        loop_data,
        index,
        tree: input.tree,
        facts,
        mover: data.mover.as_ref(),
        files,
        target_folders,
    });
}

/// The inherent methods that read the standing folders,
/// one file's place and the tree's readings.
impl<'a> Placements<'a> {
    /// Where each target folder of the data stands,
    /// and none when the file that names it could not be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placements.stands;
    /// ```
    pub fn stands(&self) -> Option<&WhereEachTargetFolderStands> {
        return self.data.stands.as_ref();
    }

    /// Where one file goes,
    /// and the rule that placed it,
    /// from its path under the crate's `src` folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placements.rowOf(pathUnderSource);
    /// ```
    pub fn row_of(
        &self,
        path_under_source: &str
    ) -> Result<PlacementOfFile, PlacementError> {
        let asked: String = as_the_data_writes_it(path_under_source);
        return self.file_in(asked.as_str());
    }

    /// The row that places one file standing where it stands,
    /// whatever its name ends in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placements.rowOfTheFileStandingHere(pathUnderSource);
    /// ```
    pub fn row_of_the_file_standing_here(
        &self,
        path_under_source: &str
    ) -> PlacementOfFile {
        let asked: String = as_the_data_writes_it(path_under_source);
        // The modules standing in the file's folder, and none when the caller
        // handed no tree; a tree's folder with no module answers an empty list.
        let standing: Option<Vec<String>> = self.tree.map(|tree| {
            return tree
                .standing
                .get(&folder_of(asked.as_str()))
                .cloned()
                .unwrap_or_default();
        });
        let standing_slice: Option<&[String]> = standing.as_deref();
        return match placement_in(
            &self.loop_data,
            &self.index,
            asked.as_str(),
            standing_slice,
        ) {
            Some(found) => PlacementOfFile::placed(
                found.row,
                PlacementRule::Row(found.rule),
            ),
            None => PlacementOfFile::none(),
        };
    }

    /// Where one file goes in the placement guide's order,
    /// with the sidecar and old index rules delegated to the mover.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fileIn(pathUnderSource);
    /// ```
    fn file_in(
        &self,
        path_under_source: &str
    ) -> Result<PlacementOfFile, PlacementError> {
        if let Some(tree) = self.tree
            && let Some(under_the_level) = standing_twice_under(
                path_under_source,
                &self.index.level,
                &tree.paths,
            )
        {
            return Err(PlacementError::StandingTwice {
                under_the_level,
                path_under_source: path_under_source.to_string(),
            });
        }
        // Whether the crate's manifest names this file as a test target root.
        let named_by_manifest: bool = match &self.data.test_targets {
            Some(targets) => targets.contains(path_under_source),
            None => false,
        };
        // An old index file the tree does not hold is no file of one folder.
        if let Some(tree) = self.tree
            && is_old_index_file(path_under_source)
            && !tree.paths.contains(path_under_source)
        {
            return Ok(PlacementOfFile::none());
        }
        // Every file but an old index and a sidecar is placed by its own row;
        // a manifest test target root is no sidecar.
        let placed_by_its_own_row: bool = is_placed_by_its_own_row(
            path_under_source,
        ) || named_by_manifest;
        if !placed_by_its_own_row {
            let folder: String = folder_of(path_under_source);
            // The mover's answer for a file that is no row's own.
            let answer: OneFilesPlacement = match (
                self.facts,
                self.mover,
                self.files.as_ref(),
            ) {
                (Some(facts), Some(mover), Some(files)) => {
                    placement_of_one_file(
                        &self.loop_data,
                        &self.index,
                        path_under_source,
                        folder.as_str(),
                        named_by_manifest,
                        facts,
                        mover,
                        files,
                    )?
                }
                _ => OneFilesPlacement::ByItsOwnRules,
            };
            match answer {
                OneFilesPlacement::Row(row_answer) => {
                    if is_split_into_other_folders(
                        path_under_source,
                        self.mover,
                        self.facts,
                        self.files.as_ref(),
                    ) {
                        return Ok(PlacementOfFile::none());
                    }
                    let rule: PlacementRule = if is_old_index_file(
                        path_under_source,
                    ) {
                        PlacementRule::Row(RowRule::OneTargetOfItsSourceFolder)
                    } else {
                        PlacementRule::SidecarFollowingSubject
                    };
                    return Ok(PlacementOfFile::placed(
                        placement_row_of(row_answer.row),
                        rule,
                    ));
                }
                OneFilesPlacement::Refusal(_) => {
                    if let Some(here) = self.target_folders.get(&folder) {
                        return Ok(PlacementOfFile::placed(
                            PlacementRow {
                                crate_name: here.crate_name.clone(),
                                folder: here.folder.clone(),
                                file: module_of_file(path_under_source),
                            },
                            PlacementRule::FolderTheMoveAlreadyWrote,
                        ));
                    }
                    return Ok(self.whole_folder_of(path_under_source));
                }
                OneFilesPlacement::SplitsInto(_) => {
                    return Ok(self.whole_folder_of(path_under_source));
                }
                OneFilesPlacement::ByItsOwnRules => {}
            }
        }
        // The modules standing in the file's folder, and none when the reading
        // is told no tree.
        let standing: Option<&[String]> = match self.facts {
            Some(facts) => facts
                .standing
                .get(&folder_of(path_under_source))
                .map(Vec::as_slice),
            None => None,
        };
        return match placement_in(
            &self.loop_data,
            &self.index,
            path_under_source,
            standing,
        ) {
            Some(found) => Ok(PlacementOfFile::placed(
                found.row,
                PlacementRule::Row(found.rule),
            )),
            None => Ok(PlacementOfFile::none()),
        };
    }

    /// The one target folder of the folder the move already wrote,
    /// when the file stands in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wholeFolderOf(pathUnderSource);
    /// ```
    fn whole_folder_of(&self, path_under_source: &str) -> PlacementOfFile {
        let whole = match self
            .index
            .whole_folder_at
            .get(&folder_of(path_under_source))
        {
            Some(found) => found,
            None => return PlacementOfFile::none(),
        };
        return PlacementOfFile::placed(
            PlacementRow {
                crate_name: whole.crate_name.clone(),
                folder: whole.folder.clone(),
                file: module_of_file(path_under_source),
            },
            PlacementRule::Row(RowRule::OneTargetOfTheFolderTheMoveAlreadyWrote),
        );
    }
}

/// The path a reading asks about,
/// written with forward slashes whatever this machine's separator is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathUnderSource.split(sep).join('/');
/// ```
fn as_the_data_writes_it(path_under_source: &str) -> String {
    return path_under_source
        .split(MAIN_SEPARATOR)
        .collect::<Vec<&str>>()
        .join("/");
}

/// Convert the mover's placement row into the shared crate-split row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row;
/// ```
fn placement_row_of(row: SourcePlacementRow) -> PlacementRow {
    return PlacementRow {
        crate_name: row.crate_name,
        folder: row.folder,
        file: row.file,
    };
}

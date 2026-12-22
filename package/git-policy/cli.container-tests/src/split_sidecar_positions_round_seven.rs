//! What:
//!  Round 7 of the crate split:
//!  every release file stands at the whole path
//!  its placement names,
//!  every target folder has its shelf,
//!  every sidecar follows a subject and no old index file is left behind.
//! Why:
//!  The whole path is read from the group file,
//!  and the placement tree and placement reading are wired from real input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-seven.ts
//! ```

/// Import the shared reading records and source walk.
use crate::split_placement_inputs::{
    CrateSources as InputSources,
    PACKAGE_FOLDER,
    ReadReading,
    ReadingContext,
    RoundReading,
    SOURCE_FOLDER,
    source_root_of,
};
/// Import the placement data and tree readers.
use crate::split_placement_tree::{
    PlacementDataWithTheFacts,
    PlacementTree,
    files_of_each_folder_of,
    placement_data_of,
    placement_tree_of,
};
/// Import one file's placement reading.
use crate::split_file_placement::{
    PlacementFolderFiles,
    PlacementRow,
    Placements,
    PlacementsInput,
    WhereEachTargetFolderStands,
    crate_of_row,
    level_of_data_paths,
    placements_in,
    standing_twice_under,
    target_path_of,
};
/// Import the source path helpers and source walk record.
use crate::split_rust_source_paths::{
    CrateSources as TreeSources,
    crate_and_path_of,
    folder_of,
    is_old_index_file,
    is_sidecar,
    name_in_tree,
};
/// Import the group decision file constant.
use crate::split_rust_source_paths::THE_GROUP_OF_EACH_TARGET_FOLDER;
/// Import the sidecar and old-index reading.
use crate::split_sidecar_positions_leftovers::{
    LeftoversInput,
    leftovers_read,
};
/// Import the round refusal type.
use crate::split_sidecar_positions_round_seven_error::RoundSevenError;
/// Import the tree source conversion.
use crate::split_sidecar_positions_tree_sources::tree_sources_of_input;
/// Import the first-few names formatter.
use crate::split_syntax_in_code_lines::first_few;
/// Import ordered collections for the reading.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the owned path type.
use std::path::PathBuf;

/// Round 7,
/// `refactor/git-policy-cli-split-group-into-folders`:
/// step 7's move into the target folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// roundSeven({ root, sources });
/// ```
pub fn round_seven(
    context: &ReadingContext,
    sources: &InputSources,
) -> Result<RoundReading, RoundSevenError> {
    // The plan's placement data and its tree facts.
    let data: PlacementDataWithTheFacts = placement_data_of(context)?;
    // The passed source walk in the tree facts record.
    let tree_sources: TreeSources = tree_sources_of_input(sources);
    // The folder the crate's sources sit in.
    let source_root: PathBuf = source_root_of(context);
    // Each source's path under the crate's `src` folder.
    let mut under_of: BTreeMap<String, String> = BTreeMap::new();
    for file in &tree_sources.sources {
        let _ = under_of.insert(
            file.clone(),
            name_in_tree(source_root.as_path(), file.as_str()),
        );
    }
    // Every source's path under the crate's `src` folder.
    let under_source: BTreeSet<String> = under_of.values().cloned().collect();
    // The level the plan's data spells every path with.
    let level: String = level_of_data_paths(&data);
    // The paths that stand both under that level and one level up.
    let mut standing_twice: Vec<String> = Vec::new();
    for under in &under_source {
        if standing_twice_under(under.as_str(), level.as_str(), &under_source).is_some() {
            standing_twice.push(under.clone());
        }
    }
    // The tree the caller handed, built from the passed source walk.
    let passed_tree: PlacementTree =
        placement_tree_of(&tree_sources, source_root.as_path());
    // The placement tree argument and the facts the folder files are built from.
    let (tree_argument, facts_for_files): (Option<&PlacementTree>, Option<&PlacementTree>) =
        if standing_twice.is_empty() {
            (Some(&passed_tree), Some(&passed_tree))
        } else {
            (None, data.tree.as_ref())
        };
    // The manifest test target roots.
    let test_targets: BTreeSet<String> =
        data.test_targets.clone().unwrap_or_default();
    // Each source folder's own files and its files below it.
    let folder_files: Option<PlacementFolderFiles> = facts_for_files.map(|facts| {
        let files = files_of_each_folder_of(facts, &test_targets);
        return PlacementFolderFiles {
            own: files.own,
            below: files.below,
        };
    });
    // The placing of one file in the placement guide's order.
    let placements: Placements<'_> = placements_in(PlacementsInput {
        data: &data,
        tree: tree_argument,
        files: folder_files.as_ref(),
    })?;
    // The crate names the plan folds into the program.
    let folded: BTreeSet<String> = data.folded.iter().cloned().collect();
    // Every release file's path under the crate's `src` folder.
    let release_under: Vec<String> = under_source
        .iter()
        .filter(|under| {
            return !is_old_index_file(under.as_str()) && !is_sidecar(under.as_str());
        })
        .cloned()
        .collect();
    // The release files that stand under the data's level.
    let under_the_level: Vec<String> = if level.is_empty() {
        Vec::new()
    } else {
        let prefix: String = format!("{level}/");
        release_under
            .iter()
            .filter(|under| return under.starts_with(prefix.as_str()))
            .cloned()
            .collect()
    };
    // What the line says about a path that stands twice.
    let twice: String = if standing_twice.is_empty() {
        String::new()
    } else {
        format!(
            "; {} source files stand both under the level the plan's data spells a path with and one level up, so a row keyed by that path names two files and the placing cannot say which it places: {}",
            standing_twice.len(),
            first_few(&standing_twice)
        )
    };
    // Where each target folder stands, or the refusal when none could be read.
    let stands: &WhereEachTargetFolderStands = match placements.stands() {
        Some(found) => found,
        None => {
            let problem: String = match &data.stands_problem {
                Some(text) => text.clone(),
                None => "undefined".to_string(),
            };
            return Ok(RoundReading {
                number: 7,
                round: "split-group-into-folders".to_string(),
                done: false,
                read: ReadReading {
                    count: release_under.len(),
                    noun: "files".to_string(),
                },
                reason: format!(
                    "no target folder's shelf could be read, so no file's whole path after the move is known: {problem}{twice}"
                ),
                tool_failure: None,
            });
        }
    };
    // The release files that stand at the whole path their placement names.
    let mut in_place: BTreeSet<String> = BTreeSet::new();
    // The release files that stand elsewhere.
    let mut found_everywhere: Vec<String> = Vec::new();
    // The release files no placement names.
    let mut found_unplaced: Vec<String> = Vec::new();
    // The target folder keys the group file holds no row for.
    let mut missing_target_folders: Vec<String> = Vec::new();
    // How many release files stand in a folder with no shelf row.
    let mut missing_target_files: usize = 0;
    for under in &release_under {
        let placed = placements.row_of(under.as_str())?;
        let row: PlacementRow = match placed.row {
            Some(found) => found,
            None => {
                found_unplaced.push(under.clone());
                continue;
            }
        };
        let target = target_path_of(&row, &stands.stands);
        if let Some(missing) = &target.missing {
            if !missing_target_folders.contains(missing) {
                missing_target_folders.push(missing.clone());
            }
            missing_target_files += 1;
            continue;
        }
        let own = crate_and_path_of(
            under.as_str(),
            stands.crate_of_spelled_folder(),
        );
        let last_name: &str = own.path.split('/').next_back().unwrap_or("");
        let at_row: bool = own.crate_name == crate_of_row(&row, &folded)
            && folder_of(own.path.as_str()) == target.folder
            && (target.file.is_empty() || last_name == target.file);
        if !at_row {
            found_everywhere.push(under.clone());
            continue;
        }
        let _ = in_place.insert(under.clone());
    }
    // The sidecars and old index files the move leaves outside a row.
    let leftovers = leftovers_read(&LeftoversInput {
        root: context.root.as_path(),
        sources: &tree_sources,
        data: &data,
        placements: &placements,
        stands,
        folded: &folded,
        under_of: &under_of,
        in_place: &in_place,
    })?;
    // What the line says about the old index files.
    let index_files: String = if leftovers.old_index_files == 0 {
        "no old index file stands under the crate".to_string()
    } else if leftovers.old_index_files_left_behind.is_empty() {
        format!(
            "{} old index files were read, and none stands in a folder the move has emptied",
            leftovers.old_index_files
        )
    } else {
        format!(
            "{} of the {} old index files stand in a folder the move has emptied: {}",
            leftovers.old_index_files_left_behind.len(),
            leftovers.old_index_files,
            first_few(&leftovers.old_index_files_left_behind)
        )
    };
    // What the line says about the sidecars.
    let sidecars: String = if leftovers.sidecars == 0 {
        "no sidecar stands under the crate".to_string()
    } else {
        format!(
            "{} sidecars were read: {} name no subject a file of their folder names, {} follow a subject whose own place the reading cannot follow, {} stand at another folder than the one their placement names, and {} have no row that places them and stand where the program manifest names them",
            leftovers.sidecars,
            leftovers.sidecars_without_subject.len(),
            leftovers.sidecars_unfollowed.len(),
            leftovers.sidecars_elsewhere.len(),
            leftovers.test_targets
        )
    };
    // What the line says about the target folders' shelves.
    let groups: String = if missing_target_folders.is_empty() {
        format!(
            "every target folder a row names has its shelf in {THE_GROUP_OF_EACH_TARGET_FOLDER}, which holds {} of them",
            stands.rows
        )
    } else {
        format!(
            "{} target folders a row names have no row in {THE_GROUP_OF_EACH_TARGET_FOLDER}: {}",
            missing_target_folders.len(),
            first_few(&missing_target_folders)
        )
    };
    // What the line says about the level the data's keys spell.
    let at_the_level: String = if level.is_empty() {
        "the plan's data spells no level above a file's own folder, so every path was compared as the tree spells it".to_string()
    } else if under_the_level.is_empty() {
        format!(
            "no release file stands under the level {level}/ the plan's data spells its paths with"
        )
    } else {
        format!(
            "{} of them stand under the level {level}/ the plan's data spells its paths with, and were compared with the path one level up",
            under_the_level.len()
        )
    };
    // What the line says about the release files.
    let release_files: String = if !found_unplaced.is_empty() {
        format!(
            "{} of {} release files have no placement: {}; {} stand at another path than the one they do have",
            found_unplaced.len(),
            release_under.len(),
            first_few(&found_unplaced),
            found_everywhere.len()
        )
    } else if !found_everywhere.is_empty() {
        format!(
            "{} of {} release files stand at another path than the whole path their placement names: {}",
            found_everywhere.len(),
            release_under.len(),
            first_few(&found_everywhere)
        )
    } else if missing_target_files > 0 {
        format!(
            "{} of {} release files have a target folder the file that names each shelf holds no row for, and every one of the others stands at the whole path its placement names",
            missing_target_files,
            release_under.len()
        )
    } else {
        format!(
            "every one of the {} release files stands at the whole path its placement names",
            release_under.len()
        )
    };
    // Whether every check of the round holds.
    let done: bool = !release_under.is_empty()
        && found_unplaced.is_empty()
        && found_everywhere.is_empty()
        && missing_target_folders.is_empty()
        && leftovers.sidecars_without_subject.is_empty()
        && leftovers.sidecars_unfollowed.is_empty()
        && leftovers.sidecars_elsewhere.is_empty()
        && leftovers.old_index_files_left_behind.is_empty()
        && standing_twice.is_empty();
    // The whole sentence the line prints.
    let reason: String = if release_under.is_empty() {
        format!("no release file stands under {PACKAGE_FOLDER}/{SOURCE_FOLDER}")
    } else {
        format!(
            "{release_files}; {sidecars}; {index_files}; {groups}; {at_the_level}{twice}"
        )
    };
    return Ok(RoundReading {
        number: 7,
        round: "split-group-into-folders".to_string(),
        done,
        read: ReadReading {
            count: release_under.len(),
            noun: "files".to_string(),
        },
        reason,
        tool_failure: None,
    });
}

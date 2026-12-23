//! What:
//!  The reusable planMove composition over the existing path,
//!  text,
//!  link,
//!  allow-list and index groups.
//! Why:
//!  One call works out every path,
//!  rewrite,
//!  list and index a move writes before disk changes.
//!  The capture from the TypeScript `planMove` is the oracle for this order and every refusal.

/// Import sorted maps for source text lookups.
use std::collections::BTreeMap;
/// Import the ordered folder path map.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import path types for absolute paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the model moved path record.
use crate::source_move_model_records::MovedPath;
/// Import the paths-of-a-move planner and its options.
use crate::source_move_model_paths_a_move_writes::{
    PlanMoveOptions,
    TheMovePaths,
    the_paths_of_a_move,
};
/// Import the new-text pass and its records.
/// What:
///  `the_new_text_of_every_file` runs the new-text pass over every rewritten file,
///  and `NewTextOptions`,
///  `TheMovePathsInput` and `TheMoveTexts` are its options,
///  its record input and its answer.
///  Their sibling the folder planner's inputs hold placements rather than path records.
/// Why:
///  `plan_paths` asks the new-text pass for every file's text once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts: TheMoveTexts = await theNewTextOfEveryFile({ ... });
/// ```
use crate::source_move_path_new_text::the_new_text_of_every_file;
/// What:
///  `NewTextOptions` carries the crate root,
///  source folder and folders beside the crate one new-text pass runs with.
///  Its sibling `TheMovePathsInput` is the wider record the pass reads the move from.
/// Why:
///  the planner builds these options for the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options: NewTextOptions = { crateRoot, sourceFolder, besideTheCrate };
/// ```
use crate::source_move_path_new_text_types::{
    NewTextOptions,
    TheMovePathsInput,
    TheMoveTexts,
};
/// Import the visibility link planner and its input records.
use crate::source_move_visibility_link_moves::link_moves;
/// What:
///  `LeavingFilesInput` is what the leaving-files planner is given,
///  `LinkMovesInput` is what the link-move planner is given,
///  and `MadeLink` and `MovedPath` are the two record shapes those planners answer with.
///  Their sibling the model's records hold the same facts after conversion.
/// Why:
///  the planner converts the visibility planners' answers into the model's records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved = modelMovedFromVisibility(movedPath);
/// ```
use crate::source_move_visibility_types::{
    LeavingFilesInput,
    LinkMovesInput,
    MadeLink as VisibilityMadeLink,
    MovedPath as VisibilityMovedPath,
};
/// What:
///  `links_already_aimed` lists the link paths that already point at their target,
///  and `refuse_taken_link_names` refuses a new link name another file already holds.
///  Their sibling `link_moves` plans the links both guards read.
/// Why:
///  the planner skips links already aimed and refuses a taken target before planning a move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refuseTakenLinkNames({ crateRoot, moved }); const aimed = await linksAlreadyAimed({ ... });
/// ```
use crate::source_move_visibility_link_targets::{
    links_already_aimed,
    refuse_taken_link_names,
};
/// Import the level-move path reader.
use crate::source_move_path_files_to_rewrite::level_moves;
/// Import the concrete boundary implementations.
use crate::source_move_composition_boundaries::ConcreteMovePathBoundaries;
/// What:
///  `ConcreteTextCollaborators` connects the new-text pass to widening,
///  parent dropping and crate-root text.
///  Its sibling `ConcreteMovePathBoundaries` answers the path questions instead.
/// Why:
///  the planner passes the concrete text boundary into the model path planner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boundaries = { paths: concreteMovePathBoundaries, texts: concreteTextCollaborators };
/// ```
use crate::source_move_composition_text::ConcreteTextCollaborators;
/// Import the shared conversions.
use crate::source_move_composition_conversions::{
    model_moved_from_visibility,
    path_carried_from_model,
    path_rewrite_from_model,
    text_map,
    visibility_placements,
};
/// Import the shared error mapping.
use crate::source_move_composition_errors::{
    from_io,
    from_model,
    from_path,
    from_visibility,
};
/// Import the sweep failure type.
use crate::source_move_sweep_failure::SweepFailure;

/// Convert one path-family moved path into the shared model moved path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { from: moved.from, to: moved.to }
/// ```
fn model_moved_from_path(moved: crate::source_move_path_types::MovedPath) -> MovedPath {
    return MovedPath {
        from: moved.from,
        to: moved.to,
    };
}

/// Set one key in an ordered pair list,
/// keeping its first position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// map.set(key, value);
/// ```
pub(crate) fn ordered_set(
    pairs: &mut Vec<(String, String)>,
    key: String,
    value: String,
) {
    for pair in pairs.iter_mut() {
        if pair.0 == key {
            pair.1 = value;
            return;
        }
    }
    pairs.push((key, value));
}

/// Build the target folder path and module path maps in placement order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(placements.map((p) => [p.targetFolder, dirname(p.target)]));
/// ```
pub(crate) fn ordered_folder_maps(
    placements: &[crate::source_placement::FilePlacement],
) -> (OrderedStringMap<String>, OrderedStringMap<String>) {
    // The target folder path map.
    let mut folder_paths: OrderedStringMap<String> = OrderedStringMap::new();
    // The target folder module path map.
    let mut module_paths: OrderedStringMap<String> = OrderedStringMap::new();
    for placement in placements {
        let folder_path: String = crate::source_placement_reading_where_a_file_stands::dirname_of(
            placement.target.as_str(),
        );
        folder_paths.insert(placement.target_folder.clone(), folder_path);
        module_paths.insert(
            placement.target_folder.clone(),
            placement.module_path.clone(),
        );
    }
    return (folder_paths, module_paths);
}

/// What:
///  The path,
///  text and link stage of one composition plan.
/// Why:
///  The list and index stage reads these owned records without rereading the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { movePaths, moveTexts, orderedTexts, linkLinks, linkMade, linkRemoved, moved }
/// ```
pub struct PlannedPaths {
    /// Every path and rewrite the move reads.
    pub move_paths: TheMovePaths,
    /// Every rewritten text and report record.
    pub move_texts: TheMoveTexts,
    /// Every text write in insertion order.
    pub ordered_texts: Vec<(String, String)>,
    /// Every link this move renames.
    pub link_links: Vec<VisibilityMovedPath>,
    /// Every link this move writes where none stood.
    pub link_made: Vec<VisibilityMadeLink>,
    /// Every link this move removes.
    pub link_removed: Vec<String>,
    /// Every path this move renames.
    pub moved: Vec<MovedPath>,
}

/// What:
///  Works out every text a move writes before anything on disk changes.
/// Why:
///  Placements,
///  rewrites,
///  links,
///  lists,
///  indexes and top docs all read one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await planMove({ options, answer, blocks, layout, group, data, levelTake, leaving });
/// ```
pub fn plan_paths(
    input: &PlanMoveOptions<'_>,
) -> Result<PlannedPaths, SweepFailure> {
    // The move's own words.
    let options = input.options;
    // The concrete sibling boundary object.
    let boundaries = ConcreteMovePathBoundaries;
    // Every path the move renames, rewrites and removes.
    let move_paths = the_paths_of_a_move(input, &boundaries).map_err(from_model)?;
    // Folders beside the crate, converted to paths.
    let beside_paths: Vec<PathBuf> = options
        .beside_the_crate
        .as_ref()
        .map(|paths| return paths.iter().map(PathBuf::from).collect())
        .unwrap_or_default();
    // The folder names standing inside the moved folder.
    let child_folders: Vec<String> = move_paths.child_folders.iter().cloned().collect();
    // The folder of each placed file as one pair list.
    let folder_of: Vec<(String, String)> = move_paths
        .folder_of
        .iter()
        .map(|(key, value)| return (key.clone(), value.clone()))
        .collect();
    // The new path of each moved file as one pair list.
    let new_path_of: Vec<(String, String)> = move_paths
        .new_path_of
        .iter()
        .map(|(key, value)| return (key.clone(), value.clone()))
        .collect();
    // The sources that leave a standing folder.
    let leaving_sources: Option<&[String]> = move_paths
        .leaving_files
        .as_ref()
        .map(|files| return files.sources.as_slice());
    // The new-text pass input.
    let new_options = NewTextOptions {
        crate_root: Path::new(options.crate_root.as_str()),
        source_folder: options.source_folder.as_str(),
        beside_the_crate: beside_paths.as_slice(),
    };
    // The moved paths in the path family's shape.
    let path_placement_moved: Vec<crate::source_move_path_types::MovedPath> = move_paths
        .placement_moved
        .iter()
        .map(|moved| {
            return crate::source_move_path_types::MovedPath {
                from: moved.from.clone(),
                to: moved.to.clone(),
            };
        })
        .collect();
    // The path rewrites in the path family's shape.
    let path_paths: Vec<crate::source_move_path_types::PathRewrite> = move_paths
        .paths
        .iter()
        .map(path_rewrite_from_model)
        .collect();
    // The re-export rewrites in the path family's shape.
    let path_reexports: Vec<crate::source_move_path_types::PathRewrite> = move_paths
        .reexports
        .iter()
        .map(path_rewrite_from_model)
        .collect();
    // The carried folders in the path family's shape.
    let path_carried: Vec<crate::source_move_path_types::CarriedFolder> = move_paths
        .carried
        .iter()
        .map(path_carried_from_model)
        .collect();
    // The declared pairs in the path family's shape.
    let path_declared: Vec<crate::source_move_path_types::PathRewrite> = move_paths
        .declared_pairs
        .iter()
        .map(path_rewrite_from_model)
        .collect();
    // The narrow move paths the new-text pass reads.
    let paths_input = TheMovePathsInput {
        source_root: move_paths.source_root.as_str(),
        level_take: move_paths.level_take,
        group: &move_paths.group,
        old_folder: move_paths.old_folder.as_str(),
        leaving_sources,
        the_folder_goes: move_paths.the_folder_goes,
        placements: move_paths.placements.as_slice(),
        placement_moved: path_placement_moved.as_slice(),
        paths: path_paths.as_slice(),
        reexports: path_reexports.as_slice(),
        removed: move_paths.removed.as_slice(),
        carried: path_carried.as_slice(),
        child_folders: child_folders.as_slice(),
        declared_pairs: path_declared.as_slice(),
        folder_of: folder_of.as_slice(),
        new_path_of: new_path_of.as_slice(),
    };
    // Every file's new text and what each rewrite reports.
    let move_texts = the_new_text_of_every_file(
        &new_options,
        &paths_input,
        &ConcreteTextCollaborators,
    )
    .map_err(from_path)?;
    // Every text write in insertion order.
    let ordered_texts: Vec<(String, String)> = move_texts.texts.clone();
    // Every source file's text after the move.
    let new_source_text: BTreeMap<String, String> = text_map(&move_texts.new_source_text);
    // The visibility placement records of this move.
    let visibility_placements_value = visibility_placements(move_paths.placements.as_slice());
    // The leaving records in visibility shape, when some files stay.
    let leaving_input: Option<LeavingFilesInput> = move_paths.leaving_files.as_ref().map(
        |files| {
            return LeavingFilesInput {
                sources: files.sources.clone(),
                the_folder_goes: files.the_folder_goes,
            };
        },
    );
    // The link moves input.
    let link_input = LinkMovesInput {
        crate_root: Path::new(options.crate_root.as_str()),
        source_folder: options.source_folder.as_str(),
        old_folder: move_paths.old_folder.as_str(),
        placements: visibility_placements_value.as_slice(),
        new_source_text: &new_source_text,
        source_root: move_paths.source_root.as_str(),
        folder_paths: &move_paths.folder_paths,
        module_paths: &move_paths.module_paths,
        level_take: input.level_take,
        leaving: leaving_input.as_ref(),
    };
    // The links the move renames, writes and removes.
    let link_answer = link_moves(link_input).map_err(from_io)?;
    // Links this move renames.
    let link_links: Vec<VisibilityMovedPath> = link_answer.links;
    // Links this move writes where none stood.
    let link_made = link_answer.made;
    // Links this move removes.
    let link_removed: Vec<String> = link_answer.removed;
    // Every link whose target already points where this move would point it.
    let already_aimed = links_already_aimed(
        Path::new(options.crate_root.as_str()),
        link_links.as_slice(),
        options.source_folder.as_str(),
        move_paths.source_root.as_str(),
        input.level_take,
        &move_paths.folder_paths,
    )
    .map_err(from_io)?;
    // Every path a placement or link of this move already carries.
    let mut carried_by_move: Vec<String> = Vec::new();
    for moved in &move_paths.placement_moved {
        carried_by_move.push(moved.from.clone());
    }
    for link in &link_links {
        carried_by_move.push(link.from.clone());
    }
    // Every path this move renames, before already-aimed links are dropped.
    let mut moved: Vec<MovedPath> = move_paths.placement_moved.clone();
    if input.level_take {
        // Every path the level take already carries or removes.
        let mut taken: Vec<String> = carried_by_move;
        taken.extend(move_paths.removed.iter().cloned());
        let level = level_moves(
            Path::new(options.crate_root.as_str()),
            move_paths.source_root.as_str(),
            taken.as_slice(),
        )
        .map_err(from_io)?;
        for one in level {
            moved.push(model_moved_from_path(one));
        }
    }
    for link in &link_links {
        moved.push(model_moved_from_visibility(VisibilityMovedPath {
            from: link.from.clone(),
            to: link.to.clone(),
        }));
    }
    moved.retain(|path| return !already_aimed.contains(&path.from));
    // The moved paths in the visibility shape for the taken-link refusal.
    let moved_visibility: Vec<VisibilityMovedPath> = moved
        .iter()
        .map(|path| {
            return VisibilityMovedPath {
                from: path.from.clone(),
                to: path.to.clone(),
            };
        })
        .collect();
    refuse_taken_link_names(Path::new(options.crate_root.as_str()), moved_visibility.as_slice())
        .map_err(from_visibility)?;
    return Ok(PlannedPaths {
        move_paths,
        move_texts,
        ordered_texts,
        link_links,
        link_made,
        link_removed,
        moved,
    });
}

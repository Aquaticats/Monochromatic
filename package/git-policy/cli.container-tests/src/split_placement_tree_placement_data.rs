//! What:
//!  Read the plan's placement data and the crate's tree facts through one call.
//! Why:
//!  The rounds need the planning rows,
//!  each source folder's targets,
//!  the target folder standings,
//!  the decided rows,
//!  the test target roots,
//!  the lifted and folded libraries,
//!  the tree facts and the mover's own reading from one repository root.
//!  Each part reuses the sibling reader that already owns it.
//!  Captured from `the-crate-split-rounds-left-placement-data.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const data = await placementDataOf({ root });
//! ```

/// Import the order-preserving JSON tree.
use crate::crate_loop_json_order::{
    OrderedJson,
    ordered_json_from_str,
};
/// Import the placement row record the shared data record carries.
use crate::crate_loop_reading_steps::PlacementRow as SplitPlacementRow;
/// Import the mover's placement row record.
use crate::source_placement::PlacementRow as MoverRow;
/// Import the lifted libraries reader.
use crate::split_lifted_crate_names_lifted_libraries::lifted_libraries_in;
/// Import the one-line folder.
use crate::split_lifted_crate_names_one_line::one_line;
/// Import the decided row reader.
use crate::split_placement_inputs_decided_rows::decided_rows_of;
/// Import the shared object guard and member lookup.
use crate::split_placement_inputs_data_shapes::{
    is_an_object,
    member_of,
};
/// Import the source reader refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the reading context and planning paths.
use crate::split_placement_inputs_reading::{
    CrateSources as InputCrateSources,
    PACKAGE_FOLDER,
    PLACEMENT_DATA,
    PROGRAM_MANIFEST,
    ReadingContext,
};
/// Import the shared source reads.
use crate::split_placement_inputs_sources::{
    exists,
    read_crate_sources,
    read_text,
    source_root_of,
};
/// Import the placement tree reading refusal.
use crate::split_placement_tree_error::SplitPlacementTreeError;
/// Import the planning row and folder target readers.
use crate::split_placement_tree_placement_data_rows::{
    folder_targets_in,
    placement_rows_in,
};
/// Import the tree facts builder.
use crate::split_placement_tree_tree_facts::placement_tree_of;
/// Import the mover reading and its record.
use crate::split_rust_source_paths_placement_facts::{
    MoversReadingError,
    PlacementDataWithTheFacts,
    TheMoversReading,
    the_movers_reading_of,
};
/// Import the manifest test target reader.
use crate::split_rust_source_paths_sidecar_subjects::test_targets_of;
/// Import the source walk record and shared constant.
use crate::split_rust_source_paths_sources::CrateSources as TreeSources;
/// Import the target folder standing reader and records.
use crate::split_rust_source_paths_target_folders::{
    WhereEachTargetFolderStands,
    WhereEachTargetFolderStandsReading,
    where_each_target_folder_stands_of,
};
/// Import ordered collections for the readings.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the I/O error kind for the decided folder check.
use std::io;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Convert the shared source walk into the tree facts source record.
fn tree_sources_of(sources: &InputCrateSources) -> TreeSources {
    let files: Vec<String> = sources
        .files
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    let source_paths: Vec<String> = sources
        .sources
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // Each source's text keyed by its absolute path text.
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in &sources.texts {
        let _ = texts.insert(
            path.to_string_lossy().into_owned(),
            text.clone(),
        );
    }
    return TreeSources {
        files,
        sources: source_paths,
        texts,
    };
}

/// Convert the shared decided rows into the row type the data record carries.
fn decided_rows_for_facts(
    rows: BTreeMap<String, MoverRow>
) -> BTreeMap<String, SplitPlacementRow> {
    // Each decided row, by the path its file names.
    let mut converted: BTreeMap<String, SplitPlacementRow> = BTreeMap::new();
    for (key, row) in rows {
        let _ = converted.insert(
            key,
            SplitPlacementRow {
                crate_name: row.crate_name,
                folder: row.folder,
                file: row.file,
            },
        );
    }
    return converted;
}

/// Read the manifest test targets,
/// or an empty set when no manifest stands.
fn test_targets_in(
    context: &ReadingContext
) -> Result<BTreeSet<String>, SplitPlacementTreeError> {
    // The program manifest's path under the repository root.
    let manifest_path: PathBuf = context.root.join(PROGRAM_MANIFEST);
    if !exists(manifest_path.as_path()) {
        return Ok(BTreeSet::new());
    }
    return test_targets_of(context.root.as_path()).map_err(SplitPlacementTreeError::from);
}

/// The decided folder path the mover reader reads,
/// matching the TypeScript reader's treatment of a path that is not a folder as no decided rows.
fn decided_path_for_mover(
    root: &Path,
    decided_path: &Path,
) -> PathBuf {
    match std::fs::metadata(decided_path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                return PathBuf::from(decided_path);
            }
        }
        Err(error) => {
            if error.kind() != io::ErrorKind::NotADirectory {
                return PathBuf::from(decided_path);
            }
        }
    }
    // A path under the repository root that names no file, read as no rows.
    let mut index: usize = 0;
    loop {
        let candidate: PathBuf = root.join(format!(
            "split-placement-tree-missing-decided-{index}"
        ));
        match std::fs::metadata(candidate.as_path()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return candidate,
            _ => index += 1,
        }
    }
}

/// Read the mover's facts and turn any refusal into the problem sentence.
fn mover_reading_or_problem(
    root: &Path,
    crate_root: &Path,
    data_path: &Path,
    decided_path: &Path,
    group_path: &Path,
) -> (Option<TheMoversReading>, Option<String>) {
    let mover_decided: PathBuf = decided_path_for_mover(root, decided_path);
    match the_movers_reading_of(
        crate_root,
        data_path,
        mover_decided.as_path(),
        group_path,
    ) {
        Ok(reading) => return (Some(reading), None),
        Err(error) => {
            let problem: String = match &error {
                MoversReadingError::PlacementData {
                    error: inner,
                } => inner.message().to_string(),
                _ => one_line(error.message().as_str()),
            };
            return (None, Some(problem));
        }
    }
}

/// What:
///  Read the plan's placement data and the crate's tree facts.
/// Why:
///  One call answers every map and fact a placement reading is handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data = await placementDataOf({ root });
/// ```
pub fn placement_data_of(
    context: &ReadingContext
) -> Result<PlacementDataWithTheFacts, SplitPlacementTreeError> {
    // The planning data file's path.
    let data_path: PathBuf = context.root.join(PLACEMENT_DATA);
    // The file's whole text.
    let text: String = read_text(data_path.as_path())?;
    // What the planning file's text parsed to.
    let parsed: OrderedJson = match ordered_json_from_str(text.as_str()) {
        Ok(value) => value,
        Err(error) => {
            return Err(
                SplitPlacementInputsError::parse(data_path.as_path(), error.to_string()).into(),
            );
        }
    };
    if !is_an_object(&parsed) {
        return Err(SplitPlacementTreeError::shape(format!(
            "{PLACEMENT_DATA} holds no object"
        )));
    }
    // The after_the_reformat map the plan writes its rows under.
    let after: &OrderedJson = match member_of(&parsed, "after_the_reformat") {
        Some(found) => found,
        None => {
            return Err(SplitPlacementTreeError::shape(format!(
                "{PLACEMENT_DATA} holds no after_the_reformat object"
            )));
        }
    };
    // Where each target folder stands, and the refusal when it could not be read.
    let (stands, stands_problem): (Option<WhereEachTargetFolderStands>, Option<String>) =
        match where_each_target_folder_stands_of(context.root.as_path()) {
            WhereEachTargetFolderStandsReading::Stands {
                stands: found,
            } => (Some(found), None),
            WhereEachTargetFolderStandsReading::Problem {
                problem,
            } => (None, Some(problem)),
        };
    // The crate root every file a placing is handed stands under.
    let crate_root: PathBuf = context.root.join(PACKAGE_FOLDER);
    // The decided rows folder and group file the mover reads.
    let decided_path: PathBuf = crate_root.join("layout-placement").join("decided");
    let group_path: PathBuf = crate_root
        .join("layout-placement")
        .join("the-group-of-each-target-folder.json");
    // The mover's own reading and the reason it could not be made, if any.
    let (mover, mover_problem): (Option<TheMoversReading>, Option<String>) =
        mover_reading_or_problem(
            context.root.as_path(),
            crate_root.as_path(),
            data_path.as_path(),
            decided_path.as_path(),
            group_path.as_path(),
        );
    // Each planning row, keyed by its module name.
    let placements: BTreeMap<String, SplitPlacementRow> =
        placement_rows_in(after, "placements")?;
    // Each source folder's target strings.
    let folder_targets: BTreeMap<String, Vec<String>> = folder_targets_in(after)?;
    // Each decided row, keyed by the path its file names.
    let decided_inputs: BTreeMap<String, MoverRow> = decided_rows_of(context)?;
    let decided: BTreeMap<String, SplitPlacementRow> =
        decided_rows_for_facts(decided_inputs);
    // The manifest test target roots, empty when no manifest stands.
    let test_targets: BTreeSet<String> = test_targets_in(context)?;
    // The lifted and folded library lists and their refusal, if any.
    let lifted_reading = lifted_libraries_in(context.root.as_path());
    // The crate's walked sources and their tree facts.
    let crate_sources: InputCrateSources = read_crate_sources(context)?;
    let tree_sources: TreeSources = tree_sources_of(&crate_sources);
    let source_root: PathBuf = source_root_of(context);
    let tree = placement_tree_of(&tree_sources, source_root.as_path());
    return Ok(PlacementDataWithTheFacts {
        placements,
        folder_targets,
        stands,
        stands_problem,
        decided,
        test_targets: Some(test_targets),
        lifted: lifted_reading.lifted,
        folded: lifted_reading.folded,
        lifted_libraries_problem: lifted_reading.lifted_libraries_problem,
        tree: Some(tree),
        mover,
        mover_problem,
    });
}

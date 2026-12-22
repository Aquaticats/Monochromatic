//! The Rust readings the placement report controls compare against the checkout or a fixture.

use super::decided_row_suggestion::{
    TargetFolderRow,
    decided_row_suggestion_of,
};
use git_policy_cli_container_tests::crate_loop_placement_data::TargetStands;
use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow as SplitPlacementRow;
use git_policy_cli_container_tests::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use git_policy_cli_container_tests::source_move_composition_layout::ConcreteLayoutReader;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::{
    ReadPlacementInput,
    read_layout,
    read_placement,
};
use git_policy_cli_container_tests::source_move_sweep_folders_placed::named_folders;
use git_policy_cli_container_tests::source_move_sweep_folders_standing::{
    folders_holding_placed_rust,
    folders_standing,
    resolved_source_folders,
};
use git_policy_cli_container_tests::source_move_sweep_folders_visits::{
    folders_named,
    folders_placed,
    unnamed_folders,
};
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use git_policy_cli_container_tests::source_placement_placing_a_folders_files::{
    PlaceSourceFilesInput,
    place_source_files,
};
use git_policy_cli_container_tests::source_placement_reading_the_decided_rows::read_every_decided_row;
use git_policy_cli_container_tests::source_placement_reading_the_group_record::read_group_record;
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
use git_policy_cli_container_tests::source_placement_reading_the_source_tree::read_source_files;
use git_policy_cli_container_tests::source_placement_reading_where_a_file_stands::dirname_of;
use git_policy_cli_container_tests::source_placement_the_path_a_placed_file_takes::target_folder_path;
use git_policy_cli_container_tests::split_file_placement::{
    PlacementOfFile,
    Placements,
    PlacementsInput,
    placements_in,
};
use git_policy_cli_container_tests::split_file_placement_level::{
    key_of_standing_path,
    level_of_data_paths,
};
use git_policy_cli_container_tests::split_placement_destinations::target_folder_under_source;
use git_policy_cli_container_tests::split_placement_inputs_reading::{
    CrateSources as InputCrateSources,
    PACKAGE_FOLDER,
    PLACEMENT_DATA,
    ReadingContext,
};
use git_policy_cli_container_tests::split_placement_inputs_sources::{
    read_crate_sources,
    source_root_of,
};
use git_policy_cli_container_tests::split_placement_tree::{
    PlacementDataWithTheFacts,
    PlacementTree,
    placement_data_of,
    placement_tree_of,
};
use git_policy_cli_container_tests::split_rust_source_paths::{
    CrateSources as TreeCrateSources,
    name_in_tree,
};
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::{
    Path,
    PathBuf,
};

/// The word printed when a reading names no folder for a file.
const NOWHERE: &str = "(no placement)";

/// The folder a file of the crate's root stands in.
const CRATE_ROOT: &str = "(the crate root)";

/// Convert the shared source walk into the tree facts source record.
fn tree_sources_from_input(sources: &InputCrateSources) -> TreeCrateSources {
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
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in &sources.texts {
        let _ = texts.insert(path.to_string_lossy().into_owned(), text.clone());
    }
    return TreeCrateSources {
        files,
        sources: source_paths,
        texts,
    };
}

/// One path below the source root with the root's own level taken off.
fn below_the_level(
    folder: &str,
    source_folder: &str,
) -> String {
    let prefix: String = if source_folder.is_empty() {
        String::new()
    } else {
        format!("{source_folder}/")
    };
    if !prefix.is_empty() && folder.starts_with(prefix.as_str()) {
        return folder[prefix.len()..].to_string();
    }
    return folder.to_string();
}

/// The folder under `src/` a row names,
/// or the words saying it names none.
fn folder_under_source_of(
    row: &SplitPlacementRow,
    stands: &TargetStands,
) -> String {
    return match target_folder_under_source(row, stands) {
        None => format!("(no shelf row for {}/{})", row.crate_name, row.folder),
        Some(folder) => {
            if folder.is_empty() {
                CRATE_ROOT.to_string()
            } else {
                folder
            }
        }
    };
}

/// What one reading of the README and decided-first orders answered.
pub struct DisagreementReading {
    /// Each file the two orders place differently.
    pub where_lines: Vec<String>,
    /// How many source files the reading walked.
    pub files: usize,
    /// How many decided rows the reading held.
    pub decided_rows: usize,
}

/// Compare the README order with the decided-first order over one repository root.
pub fn disagreements_on_root(
    root: &Path,
    shown_tree: bool,
) -> Result<DisagreementReading, String> {
    let context = ReadingContext::new(root);
    let data = placement_data_of(&context).map_err(|error| return error.message())?;
    let level: String = level_of_data_paths(&data);
    let sources = read_crate_sources(&context).map_err(|error| return error.message())?;
    let source_root: PathBuf = source_root_of(&context);
    let tree_sources = tree_sources_from_input(&sources);
    let tree: Option<PlacementTree> = if shown_tree {
        Some(placement_tree_of(&tree_sources, source_root.as_path()))
    } else {
        None
    };
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: tree.as_ref(),
    })
    .map_err(|error| return error.message())?;
    let mut where_lines: Vec<String> = Vec::new();
    for source in &sources.sources {
        let source_text: String = source.to_string_lossy().into_owned();
        let under: String = name_in_tree(source_root.as_path(), source_text.as_str());
        let key: String = key_of_standing_path(under.as_str(), level.as_str());
        let decided = match data.decided.get(key.as_str()) {
            Some(found) => found,
            None => continue,
        };
        let found: PlacementOfFile = placements
            .row_of(under.as_str())
            .map_err(|error| return error.message())?;
        match found.row {
            None => where_lines.push(format!(
                "`{under}`: the README's order says {NOWHERE}, and the decided-first order says {}/{}",
                decided.crate_name, decided.folder
            )),
            Some(row) => {
                if row.crate_name == decided.crate_name && row.folder == decided.folder {
                    continue;
                }
                where_lines.push(format!(
                    "`{under}`: the README's order says {}/{}, and the decided-first order says {}/{}",
                    row.crate_name, row.folder, decided.crate_name, decided.folder
                ));
            }
        }
    }
    return Ok(DisagreementReading {
        where_lines,
        files: sources.sources.len(),
        decided_rows: data.decided.len(),
    });
}

/// What the mover's own placing named for one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoverAnswer {
    /// The folder the mover places the file in.
    Folder(String),
    /// The sentence refusing the file.
    Refused(String),
}

/// Everything one every-folder mover reading answered.
pub struct MoverPlacings {
    /// Each file's answer by its path under the source root.
    pub answers: BTreeMap<String, MoverAnswer>,
    /// Each target folder row by its path under the source root.
    pub target_rows: BTreeMap<String, TargetFolderRow>,
    /// The folders the every-folder order visits.
    pub queued: Vec<String>,
    /// The target folders of the data,
    /// group record and decided rows.
    pub target_folders: BTreeSet<String>,
    /// How many item rows the planning data holds.
    pub item_rows: usize,
    /// How many decided rows the tree holds.
    pub decided_rows: usize,
    /// The standing folders the order names nowhere.
    pub unnamed: Vec<String>,
    /// The folders the order names.
    pub named: Vec<String>,
    /// The folders standing under the source root.
    pub standing: Vec<String>,
}

/// Read the mover's own placing of every source file as its every-folder dry run does.
pub fn movers_placing_of_root(root: &Path) -> Result<MoverPlacings, String> {
    let context = ReadingContext::new(root);
    let crate_root_path: PathBuf = root.join(PACKAGE_FOLDER);
    let data_path: PathBuf = root.join(PLACEMENT_DATA);
    let decided_path: PathBuf = crate_root_path.join("layout-placement").join("decided");
    let group_path: PathBuf = crate_root_path
        .join("layout-placement")
        .join("the-group-of-each-target-folder.json");
    let crate_root: String = crate_root_path.to_string_lossy().into_owned();
    let data_text: String = data_path.to_string_lossy().into_owned();
    let decided_text: String = decided_path.to_string_lossy().into_owned();
    let group_text: String = group_path.to_string_lossy().into_owned();
    let layout = read_layout(
        crate_root.as_str(),
        data_text.as_str(),
        None,
        &ConcreteLayoutReader,
    )
    .map_err(|error| return error.message)?;
    let data = read_placement_data(Path::new(data_text.as_str()))
        .map_err(|error| return error.message().to_string())?;
    let group = read_group_record(Path::new(group_text.as_str()))
        .map_err(|error| return error.to_string())?;
    let decided = read_every_decided_row(Path::new(decided_text.as_str()))
        .map_err(|error| return error.message().to_string())?;
    let mut raw_target_rows: BTreeMap<String, TargetFolderRow> = BTreeMap::new();
    for row in group.rows.values() {
        let at = target_folder_path(
            &group,
            row.crate_name.as_str(),
            row.folder.as_str(),
            layout.source_folder.as_str(),
        );
        if at.missing.is_some() {
            continue;
        }
        let sentence: String = match &row.what_it_holds {
            Some(found) => found.clone(),
            None => row.why.clone(),
        };
        let _ = raw_target_rows.insert(
            at.path,
            TargetFolderRow {
                crate_name: row.crate_name.clone(),
                folder: row.folder.clone(),
                sentence,
            },
        );
    }
    let mut target_rows: BTreeMap<String, TargetFolderRow> = BTreeMap::new();
    for (folder, row) in raw_target_rows {
        let _ = target_rows.insert(
            below_the_level(folder.as_str(), layout.source_folder.as_str()),
            row,
        );
    }
    let named: Vec<String> = named_folders(
        &data,
        Some(&group),
        layout.source_folder.as_str(),
        Some(&decided),
    );
    let standing: Vec<String> =
        folders_standing(crate_root_path.as_path(), layout.source_folder.as_str())
            .map_err(|error| return error.to_string())?;
    let keys: Vec<String> = data.folder_placement.keys().cloned().collect();
    let resolved = resolved_source_folders(keys.as_slice(), standing.as_slice());
    let decided_key_set: BTreeSet<String> = decided
        .keys()
        .map(|key| return dirname_of(key.as_str()))
        .collect();
    let decided_keys: Vec<String> = decided_key_set.into_iter().collect();
    let decided_folders: Vec<String> =
        resolved_source_folders(decided_keys.as_slice(), standing.as_slice()).folders;
    let mut source_folders: Vec<String> = folders_holding_placed_rust(
        crate_root_path.as_path(),
        layout.source_folder.as_str(),
        &data.placements,
    )
    .map_err(|error| return error.to_string())?;
    source_folders.extend(decided_folders);
    let queued: Vec<String> = folders_placed(
        resolved.folders.as_slice(),
        source_folders.as_slice(),
        named.as_slice(),
    );
    let named_order: Vec<String> = folders_named(queued.as_slice(), named.as_slice(), &[]);
    let unnamed: Vec<String> = unnamed_folders(standing.as_slice(), named_order.as_slice());
    let mut target_folders: BTreeSet<String> = BTreeSet::new();
    for row in data.placements.values() {
        if row.folder.is_empty() {
            continue;
        }
        let at = target_folder_path(
            &group,
            row.crate_name.as_str(),
            row.folder.as_str(),
            layout.source_folder.as_str(),
        );
        if at.missing.is_some() {
            continue;
        }
        let _ = target_folders.insert(below_the_level(
            at.path.as_str(),
            layout.source_folder.as_str(),
        ));
    }
    for list in data.folder_placement.values() {
        for target in list {
            let slash: Option<usize> = target.target.find('/');
            let Some(at_index) = slash else {
                continue;
            };
            if at_index == 0 {
                continue;
            }
            let crate_name: &str = &target.target[..at_index];
            let folder_name: &str = &target.target[at_index + 1..];
            let at = target_folder_path(
                &group,
                crate_name,
                folder_name,
                layout.source_folder.as_str(),
            );
            if at.missing.is_some() {
                continue;
            }
            let _ = target_folders.insert(below_the_level(
                at.path.as_str(),
                layout.source_folder.as_str(),
            ));
        }
    }
    for row in decided.values() {
        if row.folder.is_empty() {
            continue;
        }
        let at = target_folder_path(
            &group,
            row.crate_name.as_str(),
            row.folder.as_str(),
            layout.source_folder.as_str(),
        );
        if at.missing.is_some() {
            continue;
        }
        let _ = target_folders.insert(below_the_level(
            at.path.as_str(),
            layout.source_folder.as_str(),
        ));
    }
    let mut answers: BTreeMap<String, MoverAnswer> = BTreeMap::new();
    for folder in &queued {
        let read = match read_source_files(crate_root_path.as_path(), folder.as_str()) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        let answer = match place_source_files(&PlaceSourceFilesInput {
            program_crate: layout.program_crate.as_str(),
            source_folder: layout.source_folder.as_str(),
            data: &data,
            decided: &decided,
            folder: folder.as_str(),
            files: read.files.as_slice(),
            declarations: &read.declarations,
            group: &group,
        }) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        for placement in &answer.placements {
            let folder_answer: String = match placement.target.rfind('/') {
                Some(at) => placement.target[..at].to_string(),
                None => CRATE_ROOT.to_string(),
            };
            let _ = answers.insert(placement.source.clone(), MoverAnswer::Folder(folder_answer));
        }
        for refused in &answer.refused {
            let _ = answers.insert(
                refused.source.clone(),
                MoverAnswer::Refused(refused.message.clone()),
            );
        }
    }
    let sources = read_crate_sources(&context).map_err(|error| return error.message())?;
    let source_root: PathBuf = source_root_of(&context);
    for source in &sources.sources {
        let source_text: String = source.to_string_lossy().into_owned();
        let under: String = name_in_tree(source_root.as_path(), source_text.as_str());
        if answers.contains_key(under.as_str()) {
            continue;
        }
        let own_folder: String = dirname_of(under.as_str());
        let folder: String = if own_folder == "." {
            String::new()
        } else {
            own_folder
        };
        if folder.is_empty() {
            let _ = answers.insert(under, MoverAnswer::Folder(CRATE_ROOT.to_string()));
            continue;
        }
        if target_folders.contains(folder.as_str()) {
            let _ = answers.insert(under, MoverAnswer::Folder(folder));
        }
    }
    let mut answers_below: BTreeMap<String, MoverAnswer> = BTreeMap::new();
    for (under, answer) in answers {
        let _ = answers_below.insert(
            below_the_level(under.as_str(), layout.source_folder.as_str()),
            answer,
        );
    }
    return Ok(MoverPlacings {
        answers: answers_below,
        target_rows,
        queued,
        target_folders,
        item_rows: data.item_placements.len(),
        decided_rows: decided.len(),
        unnamed,
        named,
        standing,
    });
}

/// What one every-folder pre-reading reached before its first move.
pub struct MoversReading {
    /// The folders the every-folder order visits.
    pub queued: Vec<String>,
    /// How many files the queued folders placed.
    pub placements: usize,
    /// The standing folders the order names nowhere.
    pub unnamed: Vec<String>,
    /// The folders the order names.
    pub named: Vec<String>,
    /// The folders standing under the source root.
    pub standing: Vec<String>,
    /// How many item rows the planning data holds.
    pub item_rows: usize,
    /// How many decided rows the tree holds.
    pub decided_rows: usize,
}

/// Run the every-folder pre-reading and one placement reading per queued folder.
pub fn movers_reading_on_root(root: &Path) -> Result<MoversReading, String> {
    let placings: MoverPlacings = movers_placing_of_root(root)?;
    let crate_root_path: PathBuf = root.join(PACKAGE_FOLDER);
    let crate_root: String = crate_root_path.to_string_lossy().into_owned();
    let data_text: String = root.join(PLACEMENT_DATA).to_string_lossy().into_owned();
    let decided_text: String = crate_root_path
        .join("layout-placement")
        .join("decided")
        .to_string_lossy()
        .into_owned();
    let mut placements_count: usize = 0;
    for folder in &placings.queued {
        let answer: PlacementAnswer = read_placement(
            &ReadPlacementInput {
                crate_root: crate_root.as_str(),
                source_folder: folder.as_str(),
                data_path: data_text.as_str(),
                decided_path: decided_text.as_str(),
                lifts_path: None,
                group_path: None,
            },
            &ConcreteLayoutReader,
            &ConcreteMoveTargetChecks,
        )
        .map_err(|error| return error.message())?;
        placements_count += answer.placements.len();
    }
    return Ok(MoversReading {
        queued: placings.queued,
        placements: placements_count,
        unnamed: placings.unnamed,
        named: placings.named,
        standing: placings.standing,
        item_rows: placings.item_rows,
        decided_rows: placings.decided_rows,
    });
}

/// What the three placings of every source file answered.
pub struct ThreePlacingsReading {
    /// Each file the no-tree and tree readings answer differently.
    pub between_the_readings: Vec<String>,
    /// Each file the tree reading and the mover answer differently.
    pub the_tree_and_the_mover: Vec<String>,
    /// Each file the no-tree reading and the mover answer differently.
    pub the_no_tree_and_the_mover: Vec<String>,
    /// How many source files the walk read.
    pub files: usize,
    /// How many folders the mover's order visits.
    pub queued_folders: usize,
    /// How many target folders the reading reached.
    pub target_folders: usize,
    /// How many decided rows the data holds.
    pub decided_rows: usize,
    /// How many files the mover placed in a folder.
    pub placed_by_the_mover: usize,
}

/// One placement reading's answer for one file,
/// as a folder line.
fn folder_answer_of(
    placements: &Placements<'_>,
    data: &PlacementDataWithTheFacts,
    under: &str,
) -> String {
    let placement: PlacementOfFile = match placements.row_of(under) {
        Err(error) => return format!("THREW {}", error.message()),
        Ok(value) => value,
    };
    let row = match placement.row {
        Some(found_row) => found_row,
        None => return NOWHERE.to_string(),
    };
    let stands = match data.stands.as_ref() {
        Some(found) => found,
        None => {
            let problem: String = match &data.stands_problem {
                Some(text) => text.clone(),
                None => "undefined".to_string(),
            };
            return format!("(no group file: {problem})");
        }
    };
    return folder_under_source_of(&row, &stands.stands);
}

/// The printed folder for one mover answer,
/// keeping a refusal as the mover's words.
fn mover_answer_text(answer: Option<&MoverAnswer>) -> String {
    return match answer {
        None => NOWHERE.to_string(),
        Some(MoverAnswer::Folder(folder)) => folder.clone(),
        Some(MoverAnswer::Refused(message)) => {
            format!("the mover refuses it: {message}")
        }
    };
}

/// The folder comparison value for one mover answer.
fn mover_answer_folder(answer: Option<&MoverAnswer>) -> String {
    return match answer {
        Some(MoverAnswer::Folder(folder)) => folder.clone(),
        Some(MoverAnswer::Refused(_message)) => NOWHERE.to_string(),
        None => NOWHERE.to_string(),
    };
}

/// Compare the no-tree,
/// tree and mover placings over every source file of one root.
pub fn three_placings_on_root(root: &Path) -> Result<ThreePlacingsReading, String> {
    let context = ReadingContext::new(root);
    let data = placement_data_of(&context).map_err(|error| return error.message())?;
    let level: String = level_of_data_paths(&data);
    let sources = read_crate_sources(&context).map_err(|error| return error.message())?;
    let source_root: PathBuf = source_root_of(&context);
    let tree_sources = tree_sources_from_input(&sources);
    let tree: PlacementTree = placement_tree_of(&tree_sources, source_root.as_path());
    let no_tree = placements_in(PlacementsInput {
        data: &data,
        tree: None,
    })
    .map_err(|error| return error.message())?;
    let with_tree = placements_in(PlacementsInput {
        data: &data,
        tree: Some(&tree),
    })
    .map_err(|error| return error.message())?;
    let mover: MoverPlacings = movers_placing_of_root(root)?;
    let mut between: Vec<String> = Vec::new();
    let mut tree_and_mover: Vec<String> = Vec::new();
    let mut no_tree_and_mover: Vec<String> = Vec::new();
    let mut placed_count: usize = 0;
    for source in &sources.sources {
        let source_text: String = source.to_string_lossy().into_owned();
        let under: String = name_in_tree(source_root.as_path(), source_text.as_str());
        let no_tree_folder: String = folder_answer_of(&no_tree, &data, under.as_str());
        let tree_folder: String = folder_answer_of(&with_tree, &data, under.as_str());
        let arm = mover.answers.get(under.as_str());
        let mover_folder: String = mover_answer_folder(arm);
        let arm_text: String = mover_answer_text(arm);
        if mover_folder != NOWHERE {
            placed_count += 1;
        }
        if no_tree_folder == tree_folder && tree_folder == mover_folder {
            continue;
        }
        let suggestion: String = match decided_row_suggestion_of(
            under.as_str(),
            mover_folder.as_str(),
            &mover.target_rows,
            level.as_str(),
        ) {
            Some(text) => format!("; {text}"),
            None => String::new(),
        };
        let line: String = format!(
            "`{under}`: no tree {no_tree_folder}; tree {tree_folder}; mover {arm_text}{suggestion}"
        );
        if no_tree_folder != tree_folder {
            between.push(line.clone());
        }
        if tree_folder != mover_folder {
            tree_and_mover.push(line.clone());
        }
        if no_tree_folder != mover_folder {
            no_tree_and_mover.push(line);
        }
    }
    return Ok(ThreePlacingsReading {
        between_the_readings: between,
        the_tree_and_the_mover: tree_and_mover,
        the_no_tree_and_the_mover: no_tree_and_mover,
        files: sources.sources.len(),
        queued_folders: mover.queued.len(),
        target_folders: mover.target_folders.len(),
        decided_rows: data.decided.len(),
        placed_by_the_mover: placed_count,
    });
}

/// What the tree reader,
/// no-tree reader and mover's placement reader answered for an index.
pub struct OuterIndexReading {
    /// The tree reader's row for each asked index path.
    pub tree_rows: BTreeMap<String, Option<SplitPlacementRow>>,
    /// The no-tree reader's row for each asked index path.
    pub no_tree_rows: BTreeMap<String, Option<SplitPlacementRow>>,
    /// The mover's placement reader answer for the index's folder.
    pub mover_answer: PlacementAnswer,
}

/// Read the index's folder with both placements readers and the mover's placement reader.
pub fn outer_index_reading_on_root(
    root: &Path,
    index_paths: &[&str],
    folder: &str,
) -> Result<OuterIndexReading, String> {
    let context = ReadingContext::new(root);
    let data = placement_data_of(&context).map_err(|error| return error.message())?;
    let sources = read_crate_sources(&context).map_err(|error| return error.message())?;
    let source_root: PathBuf = source_root_of(&context);
    let tree_sources = tree_sources_from_input(&sources);
    let tree: PlacementTree = placement_tree_of(&tree_sources, source_root.as_path());
    let with_tree = placements_in(PlacementsInput {
        data: &data,
        tree: Some(&tree),
    })
    .map_err(|error| return error.message())?;
    let no_tree = placements_in(PlacementsInput {
        data: &data,
        tree: None,
    })
    .map_err(|error| return error.message())?;
    let mut tree_rows: BTreeMap<String, Option<SplitPlacementRow>> = BTreeMap::new();
    let mut no_tree_rows: BTreeMap<String, Option<SplitPlacementRow>> = BTreeMap::new();
    for index_path in index_paths {
        let tree_found: PlacementOfFile = with_tree
            .row_of(index_path)
            .map_err(|error| return error.message())?;
        let no_tree_found: PlacementOfFile = no_tree
            .row_of(index_path)
            .map_err(|error| return error.message())?;
        let _ = tree_rows.insert((*index_path).to_string(), tree_found.row);
        let _ = no_tree_rows.insert((*index_path).to_string(), no_tree_found.row);
    }
    let crate_root_path: PathBuf = root.join(PACKAGE_FOLDER);
    let crate_root: String = crate_root_path.to_string_lossy().into_owned();
    let data_text: String = root.join(PLACEMENT_DATA).to_string_lossy().into_owned();
    let decided_text: String = crate_root_path
        .join("layout-placement")
        .join("decided")
        .to_string_lossy()
        .into_owned();
    let mover_answer: PlacementAnswer = read_placement(
        &ReadPlacementInput {
            crate_root: crate_root.as_str(),
            source_folder: folder,
            data_path: data_text.as_str(),
            decided_path: decided_text.as_str(),
            lifts_path: None,
            group_path: None,
        },
        &ConcreteLayoutReader,
        &ConcreteMoveTargetChecks,
    )
    .map_err(|error| return error.message())?;
    return Ok(OuterIndexReading {
        tree_rows,
        no_tree_rows,
        mover_answer,
    });
}

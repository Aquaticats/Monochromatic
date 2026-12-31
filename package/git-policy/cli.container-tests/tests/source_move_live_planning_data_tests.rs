//! What:
//!  Live-repository checks of the source mover's planning data readings.
//! Why:
//!  The TypeScript unit suite held cases that read this checkout's own placement data,
//!  decided rows and source tree rather than a fixture of their own,
//!  so a fault in the data or in the reader would only show on the real tree.
//!  Each test here makes the same kind of reading through the Rust reader.

use monochromatic_empty_home as _;

/// Import the repository root helper.
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import the concrete layout reader and collision checks.
use git_policy_cli_container_tests::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use git_policy_cli_container_tests::source_move_composition_layout::{
    ConcreteLayoutReader,
    read_layout_callback,
};
/// Import the placement reading function and its input record.
use git_policy_cli_container_tests::source_move_model_reading_the_placement::{
    ReadPlacementInput,
    read_placement,
};
/// Import the sweep boundary records.
use git_policy_cli_container_tests::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
};
/// Import the sweep failure type.
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
/// Import the sweep option words and reader.
use git_policy_cli_container_tests::source_move_sweep_options::SweepWords;
use git_policy_cli_container_tests::source_move_sweep_reading::{
    SweepReading,
    read_the_sweep,
};
/// Import the placement answer record.
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
/// Import the placement input record and function.
use git_policy_cli_container_tests::source_placement_placing_a_folders_files::{
    PlaceSourceFilesInput,
    place_source_files,
};
/// Import the live layout,
/// placement data and decided row readers.
use git_policy_cli_container_tests::source_placement_reading_the_decided_rows::read_every_decided_row;
/// Import the planning data reader.
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
/// Import the source folder file reader.
use git_policy_cli_container_tests::source_placement_reading_the_source_tree::read_source_files;
/// Import the target folder path helper.
use git_policy_cli_container_tests::source_placement_the_path_a_placed_file_takes::target_folder_path;
/// Import the split placement reader records and functions.
use git_policy_cli_container_tests::split_file_placement::{
    Placements,
    PlacementsInput,
    key_of_standing_path,
    level_of_data_paths,
    placements_in,
};
/// Import the target folder lookup for a placement row.
use git_policy_cli_container_tests::split_placement_destinations::target_folder_under_source;
/// Import the reading context and planning paths.
use git_policy_cli_container_tests::split_placement_inputs_reading::{
    PACKAGE_FOLDER,
    PLACEMENT_DATA,
    ReadingContext,
};
/// Import the source root helper.
use git_policy_cli_container_tests::split_placement_inputs_sources::source_root_of;
/// Import the placement data reader with its tree facts.
use git_policy_cli_container_tests::split_placement_tree::placement_data_of;
/// Import the placement data and mover reading records.
use git_policy_cli_container_tests::split_rust_source_paths::{
    PlacementDataWithTheFacts,
    name_in_tree,
};
/// Import ordered maps and sets for the placing comparison.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import owned path types for live inputs.
use std::path::{
    Path,
    PathBuf,
};

/// The label a placing answer carries when no rule places the file.
const NOWHERE: &str = "(no placement)";
/// The label a placing answer carries for a file at the crate root.
const CRATE_ROOT: &str = "(the crate root)";
/// The word a refusal answer begins with.
const MOVER_REFUSAL_PREFIX: &str = "the mover refuses it:";

/// Build the sweep words that read the live repository.
fn live_sweep_words() -> SweepWords {
    // The repository root holding the crate, data and planning page.
    let repository: PathBuf = repository_root();
    // The crate root under the repository.
    let crate_root: PathBuf = repository.join(PACKAGE_FOLDER);
    // The layout placement folder of the crate.
    let layout_placement: PathBuf = crate_root.join("layout-placement");
    // The path texts the sweep words hold.
    let crate_text: String = crate_root.to_string_lossy().into_owned();
    // The repository root as text.
    let repository_text: String = repository.to_string_lossy().into_owned();
    // The planning data path as text.
    let data_text: String = repository
        .join(PLACEMENT_DATA)
        .to_string_lossy()
        .into_owned();
    // The decided rows path as text.
    let decided_text: String = layout_placement
        .join("decided")
        .to_string_lossy()
        .into_owned();
    // The target tree page path as text.
    let target_tree_text: String = repository
        .join("doc")
        .join("planning")
        .join("cli-git-source-layout-target-tree-files.md")
        .to_string_lossy()
        .into_owned();
    // The lifts file path as text.
    let lifts_text: String = layout_placement
        .join("the-libraries-the-split-lifts.json")
        .to_string_lossy()
        .into_owned();
    // The group file path as text.
    let group_text: String = layout_placement
        .join("the-group-of-each-target-folder.json")
        .to_string_lossy()
        .into_owned();
    return SweepWords {
        crate_root: crate_text,
        repository_root: repository_text,
        data: data_text,
        decided: decided_text,
        target_tree_files: target_tree_text,
        lifts: Some(lifts_text),
        group: Some(group_text),
        beside_the_crate: Vec::new(),
        dry_run: true,
        check_command: None,
        message_prefix: "refactor".to_string(),
    };
}

/// Read one sweep of the live repository and answer its words and reading.
fn read_live_sweep() -> (SweepWords, SweepReading) {
    // The words one live sweep reads.
    let words: SweepWords = live_sweep_words();
    // The layout callback the sweep reader calls.
    let mut read_layout = |request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
        return read_layout_callback(request);
    };
    // The standard error bytes the reader may write.
    let mut stderr: Vec<u8> = Vec::new();
    // The live sweep reading, or the refusal sentence.
    let reading: SweepReading = read_the_sweep(&words, &mut read_layout, &mut stderr)
        .unwrap_or_else(|error| panic!("live sweep reading failed: {}", error.message()));
    return (words, reading);
}

/// Read one live source folder's placement answer.
fn read_live_placement_for_folder(folder: &str) -> PlacementAnswer {
    // The repository root holding the crate and planning data.
    let repository: PathBuf = repository_root();
    // The crate root under the repository.
    let crate_root: PathBuf = repository.join(PACKAGE_FOLDER);
    // The planning data file path.
    let data_path: PathBuf = repository.join(PLACEMENT_DATA);
    // The decided rows folder path.
    let decided_path: PathBuf = crate_root.join("layout-placement").join("decided");
    // The crate root as text.
    let crate_text: String = crate_root.to_string_lossy().into_owned();
    // The data file path as text.
    let data_text: String = data_path.to_string_lossy().into_owned();
    // The decided rows path as text.
    let decided_text: String = decided_path.to_string_lossy().into_owned();
    // The placement reader input for this folder.
    let input = ReadPlacementInput {
        crate_root: crate_text.as_str(),
        source_folder: folder,
        data_path: data_text.as_str(),
        decided_path: decided_text.as_str(),
        lifts_path: None,
        group_path: None,
    };
    return read_placement(&input, &ConcreteLayoutReader, &ConcreteMoveTargetChecks)
        .unwrap_or_else(|error| {
            panic!(
                "readPlacement refused folder '{folder}': {}",
                error.message()
            );
        });
}

/// Strip the source root's own level from one path under it.
fn below_the_level(
    folder: &str,
    source_folder: &str,
) -> String {
    // The prefix the source root writes before a path below it.
    let prefix: String = if source_folder.is_empty() {
        String::new()
    } else {
        format!("{source_folder}/")
    };
    if folder.starts_with(prefix.as_str()) {
        return folder[prefix.len()..].to_string();
    }
    return folder.to_string();
}

/// The folder segment of one path under the source root,
/// empty at the root.
fn folder_of_under(under: &str) -> String {
    return match under.rsplit_once('/') {
        Some((folder, _name)) => folder.to_string(),
        None => String::new(),
    };
}

/// What the mover's own walk of the live tree placed,
/// and the counts it read.
struct MoverPlacings {
    /// Each source path under the source root,
    /// with the folder it was placed in.
    answers: BTreeMap<String, String>,
    /// How many folders the sweep queues.
    queued_folders: usize,
    /// How many target folders the data names.
    target_folders: usize,
}

/// Read the mover's own placing of every file of the live repository.
fn read_live_mover_placings(data: &PlacementDataWithTheFacts) -> MoverPlacings {
    // The repository root holding the crate.
    let repository: PathBuf = repository_root();
    // The crate root under the repository.
    let crate_root: PathBuf = repository.join(PACKAGE_FOLDER);
    // The crate root as text.
    let crate_text: String = crate_root.to_string_lossy().into_owned();
    // The live sweep reading that names the queued folders.
    let (_words, reading): (SweepWords, SweepReading) = read_live_sweep();
    // The mover's own reading of the planning data.
    let mover_reading = data.mover.as_ref().expect("the live mover reading is made");
    // The live group record.
    let group = mover_reading
        .group
        .as_ref()
        .expect("the live group record stands");
    // The folder of the program crate's sources.
    let source_folder: &str = mover_reading.source_folder.as_str();
    // Each file's placing answer, keyed by its path under the source root.
    let mut answers: BTreeMap<String, String> = BTreeMap::new();
    for folder in &reading.ordered {
        // The files of one queued folder.
        let read = match read_source_files(Path::new(crate_text.as_str()), folder) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        // The placement answer of this folder.
        let placed = match place_source_files(&PlaceSourceFilesInput {
            program_crate: mover_reading.program_crate.as_str(),
            source_folder,
            data: &mover_reading.data,
            decided: &mover_reading.decided,
            folder: folder.as_str(),
            files: read.files.as_slice(),
            declarations: &read.declarations,
            group,
        }) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        for placement in placed.placements {
            // The folder the placed target stands in.
            let target_folder: String = match placement.target.rfind('/') {
                Some(at) => placement.target[..at].to_string(),
                None => CRATE_ROOT.to_string(),
            };
            let _old = answers.insert(placement.source, target_folder);
        }
        for refused in placed.refused {
            let _old = answers.insert(
                refused.source,
                format!("{MOVER_REFUSAL_PREFIX} {}", refused.message),
            );
        }
    }
    // Each target folder the data names, as a folder under the source root.
    let mut target_folders: BTreeSet<String> = BTreeSet::new();
    for row in mover_reading.data.placements.values() {
        if row.folder.is_empty() {
            continue;
        }
        // The target folder's path under `src`.
        let at = target_folder_path(
            group,
            row.crate_name.as_str(),
            row.folder.as_str(),
            source_folder,
        );
        if at.missing.is_some() {
            continue;
        }
        let _inserted = target_folders.insert(below_the_level(at.path.as_str(), source_folder));
    }
    for list in mover_reading.data.folder_placement.values() {
        for target in list {
            // The crate and folder a `crate/folder` target names.
            let target_text: &str = target.target.as_str();
            // Where the crate's name ends and the folder begins.
            let slash: Option<usize> = target_text.find('/');
            let at_slash: usize = match slash {
                Some(found) if found > 0 => found,
                _ => continue,
            };
            // The crate's name in the target.
            let crate_name: &str = &target_text[..at_slash];
            // The folder's path in the target.
            let folder_name: &str = &target_text[at_slash + 1..];
            // The target folder's path under `src`.
            let at = target_folder_path(group, crate_name, folder_name, source_folder);
            if at.missing.is_some() {
                continue;
            }
            let _inserted = target_folders.insert(below_the_level(at.path.as_str(), source_folder));
        }
    }
    for row in mover_reading.decided.values() {
        if row.folder.is_empty() {
            continue;
        }
        // The target folder's path under `src`.
        let at = target_folder_path(
            group,
            row.crate_name.as_str(),
            row.folder.as_str(),
            source_folder,
        );
        if at.missing.is_some() {
            continue;
        }
        let _inserted = target_folders.insert(below_the_level(at.path.as_str(), source_folder));
    }
    // The live tree facts, which name every source file.
    let tree = data.tree.as_ref().expect("the live tree facts are read");
    // The absolute source root of the package crate.
    let source_root: PathBuf = source_root_of(&ReadingContext::new(repository_root()));
    for source in &tree.sources.sources {
        // The source path under the crate's `src` folder.
        let under: String = name_in_tree(source_root.as_path(), source.as_str());
        if answers.contains_key(&under) {
            continue;
        }
        // The folder the unvisited source stands in.
        let folder: String = folder_of_under(under.as_str());
        if folder.is_empty() {
            let _old = answers.insert(under, CRATE_ROOT.to_string());
            continue;
        }
        if target_folders.contains(&folder) {
            let _old = answers.insert(under, folder);
        }
    }
    // The answers keyed by the path below the source root's own level.
    let mut mapped_answers: BTreeMap<String, String> = BTreeMap::new();
    for (under, answer) in answers {
        let _old = mapped_answers.insert(below_the_level(under.as_str(), source_folder), answer);
    }
    return MoverPlacings {
        answers: mapped_answers,
        queued_folders: reading.ordered.len(),
        target_folders: target_folders.len(),
    };
}

/// One reading's answer for one file,
/// as a folder path or a labelled word.
fn reading_folder_of(
    placements: &Placements<'_>,
    under: &str,
    data: &PlacementDataWithTheFacts,
) -> String {
    // The file's placement answer or the refusal sentence.
    let found = match placements.row_of(under) {
        Ok(answer) => answer,
        Err(error) => return format!("THREW {}", error.message()),
    };
    // The row that placed the file, when one did.
    let row = match found.row {
        Some(found_row) => found_row,
        None => return NOWHERE.to_string(),
    };
    // The target folder standings, when the group file was read.
    let stands = match &data.stands {
        Some(found_stands) => found_stands,
        None => {
            return format!(
                "(no group file: {})",
                data.stands_problem.clone().unwrap_or_default()
            );
        }
    };
    // The crate and folder key the group file would hold for the row.
    let missing_key: String = format!("{}/{}", row.crate_name, row.folder);
    return match target_folder_under_source(&row, &stands.stands) {
        Some(folder) if folder.is_empty() => CRATE_ROOT.to_string(),
        Some(folder) => folder,
        None => format!("(no shelf row for {missing_key})"),
    };
}

/// One disagreement line for one file,
/// or none when the placings agree.
fn disagreement_line(
    under: &str,
    no_tree_answer: &str,
    tree_answer: &str,
    mover_answer: &str,
) -> Option<String> {
    if no_tree_answer == tree_answer && tree_answer == mover_answer {
        return None;
    }
    return Some(format!(
        "`{under}`: no tree {no_tree_answer}; tree {tree_answer}; mover {mover_answer}"
    ));
}

/// Cap the disagreement lines at a length a failure message can hold.
fn capped_lines(lines: &[String]) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }
    // The count line followed by the first lines of the list.
    let mut capped: Vec<String> = vec![format!("{} files answer differently:", lines.len())];
    for line in lines.iter().take(120) {
        capped.push(line.clone());
    }
    return capped;
}

/// The live planning data,
/// decided rows and sweep order all read as shapes a move needs.
#[test]
fn live_planning_data_decided_rows_and_sweep_order_read_as_a_move_needs() {
    // The live sweep words and reading, which read the data, group and decided rows.
    let (words, reading): (SweepWords, SweepReading) = read_live_sweep();
    // The planning data's single-item rows.
    let data =
        read_placement_data(Path::new(words.data.as_str())).expect("the live planning data reads");
    // The decided rows under `layout-placement/decided`.
    let decided = read_every_decided_row(Path::new(words.decided.as_str()))
        .expect("the live decided rows read");
    assert!(
        !data.item_placements.is_empty(),
        "the live planning data holds single-item rows"
    );
    assert!(!decided.is_empty(), "the live decided folder holds rows");
    assert!(
        !reading.ordered.is_empty(),
        "the live sweep queues source folders"
    );
}

/// The live placement reader refuses no queued folder of the order.
#[test]
fn live_read_placement_refuses_no_folder_of_the_sweep_order() {
    // The live sweep reading whose ordered folders are the ones a move visits.
    let (_words, reading): (SweepWords, SweepReading) = read_live_sweep();
    assert!(
        !reading.ordered.is_empty(),
        "the live sweep queues source folders"
    );
    // How many files the queued folders place.
    let mut placed: usize = 0;
    for folder in &reading.ordered {
        // The placement answer of one live folder.
        let answer: PlacementAnswer = read_live_placement_for_folder(folder.as_str());
        placed += answer.placements.len();
    }
    assert!(
        placed > 0,
        "the live folders place files rather than reading nothing"
    );
}

/// The live sweep order names every folder standing under the source root.
#[test]
fn live_sweep_order_leaves_no_standing_folder_unnamed() {
    // The live sweep reading with its unnamed folders.
    let (_words, reading): (SweepWords, SweepReading) = read_live_sweep();
    assert!(
        !reading.ordered.is_empty(),
        "the live sweep queues source folders"
    );
    assert!(
        reading.unnamed.is_empty(),
        "the live sweep leaves no folder unnamed: {:?}",
        reading.unnamed
    );
}

/// The live split folders place every file of theirs and refuse none.
#[test]
fn live_split_carried_folders_place_every_file_and_refuse_none() {
    // The two folders the split carried the refused folders into.
    let folders: [&str; 2] = [
        "the_real_git_and_the_stand_ins_a_control_starts",
        "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage",
    ];
    for folder in folders {
        // The placement answer of one carried folder.
        let answer: PlacementAnswer = read_live_placement_for_folder(folder);
        assert!(
            !answer.placements.is_empty(),
            "the live folder '{folder}' places files"
        );
        // Each refusal of that folder, named with its folder.
        let mut refusals: Vec<String> = Vec::new();
        for refused in &answer.refused {
            refusals.push(format!("{folder}: {}", refused.message));
        }
        assert_eq!(
            refusals,
            Vec::<String>::new(),
            "the live folder '{folder}' refuses none"
        );
    }
}

/// The live reader agrees with each decided row,
/// with the tree handed over.
#[test]
fn live_reader_with_the_tree_agrees_with_each_decided_row() {
    // The repository root the live reading walks.
    let context: ReadingContext = ReadingContext::new(repository_root());
    // The planning data with the live tree's facts.
    let data = placement_data_of(&context).expect("the live placement data reads");
    // The level the data's path keys carry.
    let level: String = level_of_data_paths(&data);
    // The absolute source root of the package crate.
    let source_root: PathBuf = source_root_of(&context);
    // The live tree facts, which carry every source file.
    let tree = data.tree.as_ref().expect("the live tree facts are read");
    // The README-order placing handed the tree's facts.
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .expect("the live placements read");
    // How many source files with decided rows were compared.
    let mut compared: usize = 0;
    for source in &tree.sources.sources {
        // The source path under the crate's `src` folder.
        let under: String = name_in_tree(source_root.as_path(), source.as_str());
        // The key a decided row is written under for this file.
        let key: String = key_of_standing_path(under.as_str(), level.as_str());
        // The decided row at this file's path, when one stands there.
        let decided = match data.decided.get(key.as_str()) {
            Some(found) => found,
            None => continue,
        };
        compared += 1;
        // The row the reader gives this file.
        let answer = placements
            .row_of(under.as_str())
            .unwrap_or_else(|error| panic!("rowOf({under}) failed: {}", error.message()));
        // The row the reader answered, when it answered one.
        let row = match answer.row {
            Some(found) => found,
            None => panic!("`{under}` has a decided row, and the tree reader names no row for it"),
        };
        assert_eq!(
            (row.crate_name.as_str(), row.folder.as_str()),
            (decided.crate_name.as_str(), decided.folder.as_str()),
            "the tree reader places `{under}` where its decided row does"
        );
    }
    assert!(
        compared > 0,
        "the live tree holds source files with decided rows"
    );
}

/// The live reader agrees with each decided row with no tree handed over.
#[test]
fn live_reader_without_a_tree_agrees_with_each_decided_row() {
    // The repository root the live reading walks.
    let context: ReadingContext = ReadingContext::new(repository_root());
    // The planning data with the live tree's facts.
    let data = placement_data_of(&context).expect("the live placement data reads");
    // The level the data's path keys carry.
    let level: String = level_of_data_paths(&data);
    // The absolute source root of the package crate.
    let source_root: PathBuf = source_root_of(&context);
    // The live tree facts, which carry every source file.
    let tree = data.tree.as_ref().expect("the live tree facts are read");
    // The README-order placing handed no tree.
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: None,
    })
    .expect("the live placements read");
    // How many source files with decided rows were compared.
    let mut compared: usize = 0;
    for source in &tree.sources.sources {
        // The source path under the crate's `src` folder.
        let under: String = name_in_tree(source_root.as_path(), source.as_str());
        // The key a decided row is written under for this file.
        let key: String = key_of_standing_path(under.as_str(), level.as_str());
        // The decided row at this file's path, when one stands there.
        let decided = match data.decided.get(key.as_str()) {
            Some(found) => found,
            None => continue,
        };
        compared += 1;
        // The row the reader gives this file.
        let answer = placements
            .row_of(under.as_str())
            .unwrap_or_else(|error| panic!("rowOf({under}) failed: {}", error.message()));
        // The row the reader answered, when it answered one.
        let row = match answer.row {
            Some(found) => found,
            None => {
                panic!("`{under}` has a decided row, and the no-tree reader names no row for it")
            }
        };
        assert_eq!(
            (row.crate_name.as_str(), row.folder.as_str()),
            (decided.crate_name.as_str(), decided.folder.as_str()),
            "the no-tree reader places `{under}` where its decided row does"
        );
    }
    assert!(
        compared > 0,
        "the live tree holds source files with decided rows"
    );
}

/// The live tree reader,
/// the no-tree reader and the mover name one folder for each file.
#[test]
fn live_tree_reader_no_tree_reader_and_mover_agree_for_every_source_file() {
    // The repository root the live reading walks.
    let context: ReadingContext = ReadingContext::new(repository_root());
    // The planning data with the live tree's facts and mover reading.
    let data = placement_data_of(&context).expect("the live placement data reads");
    // The absolute source root of the package crate.
    let source_root: PathBuf = source_root_of(&context);
    // The live tree facts, which carry every source file.
    let tree = data.tree.as_ref().expect("the live tree facts are read");
    // The reader handed no tree.
    let no_tree = placements_in(PlacementsInput {
        data: &data,
        tree: None,
    })
    .expect("the no-tree placement reading reads");
    // The reader handed the tree's facts.
    let with_tree = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .expect("the tree placement reading reads");
    // The mover's own placing of every file.
    let mover: MoverPlacings = read_live_mover_placings(&data);
    assert!(mover.queued_folders > 0, "the mover queues live folders");
    assert!(
        mover.target_folders > 0,
        "the live data names target folders"
    );
    // Files whose two readings disagree.
    let mut between_the_readings: Vec<String> = Vec::new();
    // Files where the tree reader and the mover disagree.
    let mut the_tree_and_the_mover: Vec<String> = Vec::new();
    // Files where the no-tree reader and the mover disagree.
    let mut the_no_tree_and_the_mover: Vec<String> = Vec::new();
    // How many files the mover placed in a folder.
    let mut placed_by_the_mover: usize = 0;
    for source in &tree.sources.sources {
        // The source path under the crate's `src` folder.
        let under: String = name_in_tree(source_root.as_path(), source.as_str());
        // The no-tree reader's answer for this file.
        let no_tree_answer: String = reading_folder_of(&no_tree, under.as_str(), &data);
        // The tree reader's answer for this file.
        let tree_answer: String = reading_folder_of(&with_tree, under.as_str(), &data);
        // The mover's answer record, when it has one.
        let mover_answer_record: String = mover
            .answers
            .get(under.as_str())
            .cloned()
            .unwrap_or_else(|| return NOWHERE.to_string());
        // The mover's folder, with a refusal counted as no placement.
        let mover_folder: String = if mover_answer_record.starts_with(MOVER_REFUSAL_PREFIX) {
            NOWHERE.to_string()
        } else {
            mover_answer_record.clone()
        };
        if mover_folder != NOWHERE {
            placed_by_the_mover += 1;
        }
        // The disagreement line for this file, when any two placings differ.
        let line: Option<String> = disagreement_line(
            under.as_str(),
            no_tree_answer.as_str(),
            tree_answer.as_str(),
            mover_folder.as_str(),
        );
        if let Some(text) = line {
            if no_tree_answer != tree_answer {
                between_the_readings.push(text.clone());
            }
            if tree_answer != mover_folder {
                the_tree_and_the_mover.push(text.clone());
            }
            if no_tree_answer != mover_folder {
                the_no_tree_and_the_mover.push(text);
            }
        }
    }
    assert!(
        placed_by_the_mover > 0,
        "the mover placed some live files rather than reaching nothing"
    );
    assert_eq!(
        capped_lines(&between_the_readings),
        Vec::<String>::new(),
        "the two readings name one folder for every source file"
    );
    assert_eq!(
        capped_lines(&the_tree_and_the_mover),
        Vec::<String>::new(),
        "the tree reader and the mover name one folder for every source file"
    );
    assert_eq!(
        capped_lines(&the_no_tree_and_the_mover),
        Vec::<String>::new(),
        "the no-tree reader and the mover name one folder for every source file"
    );
}

/// The live outer index whose files land elsewhere gets no placement from either reader.
#[test]
fn live_emptied_outer_index_has_no_placement_from_tree_reader_or_mover() {
    // The repository root the live reading walks.
    let context: ReadingContext = ReadingContext::new(repository_root());
    // The planning data with the live tree's facts and mover reading.
    let data = placement_data_of(&context).expect("the live placement data reads");
    // The live tree facts, which carry every source file.
    let tree = data.tree.as_ref().expect("the live tree facts are read");
    // The reader handed the tree's facts.
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .expect("the tree placement reading reads");
    // The emptied outer index the TypeScript case names.
    let emptied_outer_index: &str = "safe_file_saving/mod.rs";
    // The tree reader's answer for that file.
    let answer = placements
        .row_of(emptied_outer_index)
        .expect("the tree reader answers for the outer index");
    assert!(
        answer.row.is_none(),
        "the tree reader gives the emptied outer index no row: {:?}",
        answer.row
    );
    // The mover's placing of every live file.
    let mover: MoverPlacings = read_live_mover_placings(&data);
    // The mover's answer record for that file, when it has one.
    let answered: String = mover
        .answers
        .get(emptied_outer_index)
        .cloned()
        .unwrap_or_else(|| return NOWHERE.to_string());
    // The mover's folder, with a refusal counted as no placement.
    let mover_folder: String = if answered.starts_with(MOVER_REFUSAL_PREFIX) {
        NOWHERE.to_string()
    } else {
        answered
    };
    assert_eq!(
        mover_folder, NOWHERE,
        "the mover gives the emptied outer index no folder"
    );
}

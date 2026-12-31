//! Integration seam and branch cases for the source move model port.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_move_model::DeclaredPairsInput;
use git_policy_cli_container_tests::source_move_model::FolderModulePaths;
use git_policy_cli_container_tests::source_move_model::MoveOptions;
use git_policy_cli_container_tests::source_move_model::MoveTargetChecks;
use git_policy_cli_container_tests::source_move_model::PathRewrite;
use git_policy_cli_container_tests::source_move_model::PlanMoveOptions;
use git_policy_cli_container_tests::source_move_model::ReexportsInput;
use git_policy_cli_container_tests::source_move_model::RewritePathsInput;
use git_policy_cli_container_tests::source_move_model::SourceFolderMoveRefusalError;
use git_policy_cli_container_tests::source_move_model::SourceLayoutRecord;
use git_policy_cli_container_tests::source_move_model::SourceMoveError;
use git_policy_cli_container_tests::source_move_model::SourceMoveFailure;
use git_policy_cli_container_tests::source_move_model::TheFolderMaps;
use git_policy_cli_container_tests::source_move_model::TheMovePathBoundaries;
use git_policy_cli_container_tests::source_move_model::UndoAnswer;
use git_policy_cli_container_tests::source_move_model::UndoAnswerIndex;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::FilesLeavingWithInput;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::files_leaving_with;
use git_policy_cli_container_tests::source_move_model_folder_paths_of_a_move::NestedFolderRewritesInput;
use git_policy_cli_container_tests::source_move_model_folder_paths_of_a_move::nested_folder_rewrites_of;
use git_policy_cli_container_tests::source_move_model_paths_a_move_writes::the_paths_of_a_move;
use git_policy_cli_container_tests::source_placement::FilePlacement;
use git_policy_cli_container_tests::source_placement::FolderTarget;
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use git_policy_cli_container_tests::source_placement::PlacementData;
use git_policy_cli_container_tests::source_placement_group_record::Shelf;
use git_policy_cli_container_tests::source_placement_group_record::ShelfKind;
use git_policy_cli_container_tests::source_placement_group_record::TargetRow;
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

/// The layout facts every seam test uses.
fn layout_record() -> SourceLayoutRecord {
    return SourceLayoutRecord {
        program_crate: "cli".to_string(),
        source_folder: "native".to_string(),
        edition: "2024".to_string(),
    };
}

/// The empty placement answer.
fn empty_answer() -> PlacementAnswer {
    return PlacementAnswer {
        placements: Vec::new(),
        refused: Vec::new(),
        target_folders: Vec::new(),
        split_indexes: Vec::new(),
        removed_indexes: Vec::new(),
        retired_index_top_docs: Vec::new(),
        reported_target_folders: Vec::new(),
    };
}

/// The empty planning data.
fn empty_data() -> PlacementData {
    return PlacementData {
        placements: BTreeMap::new(),
        folder_placement: BTreeMap::new(),
        new_target_folders: BTreeMap::new(),
        rows_whose_file_is_gone: Vec::new(),
        item_placements: BTreeMap::new(),
    };
}

/// The minimal options of the path planner tests.
fn minimal_options() -> MoveOptions {
    return MoveOptions {
        crate_root: "crate".to_string(),
        repository_root: "crate".to_string(),
        source_folder: "native/folder".to_string(),
        files: None,
        data_path: "data.json".to_string(),
        decided_path: "decided".to_string(),
        target_tree_files_path: "doc/tree.md".to_string(),
        dry_run: false,
        check_command: None,
        message: None,
        lifts_path: None,
        group_path: None,
        beside_the_crate: None,
        git_environment: None,
    };
}

/// A sibling seam whose child-folder walk fails.
struct FailingBoundaries;

/// Answer no path pairs and fail the child-folder walk.
impl FolderModulePaths for FailingBoundaries {
    /// Strip the source root's level from a folder path.
    fn module_path_of_folder(
        &self,
        path: &str,
        _source_root: &str,
    ) -> String {
        return path.to_string();
    }
}

/// Answer the sibling seams,
/// failing the child-folder walk.
impl TheMovePathBoundaries for FailingBoundaries {
    /// Answer no rewrite pairs.
    fn rewrite_paths(
        &self,
        _input: &RewritePathsInput<'_>,
    ) -> Vec<PathRewrite> {
        return Vec::new();
    }

    /// Answer no re-export pairs.
    fn reexports_for_the_moved_indexes(
        &self,
        _input: &ReexportsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError> {
        return Ok(Vec::new());
    }

    /// Answer no carried folders.
    fn carried_folders_of(
        &self,
        _paths: &[PathRewrite],
    ) -> Vec<git_policy_cli_container_tests::source_move_model::CarriedFolder> {
        return Vec::new();
    }

    /// Fail the child-folder walk with the seam's named failure.
    fn source_folders_inside(
        &self,
        _crate_root: &str,
        _folder: &str,
    ) -> Result<std::collections::BTreeSet<String>, SourceMoveError> {
        return Err(SourceMoveError::Failure(SourceMoveFailure::new(
            "NativeGateError",
            "the child-folder seam refused",
        )));
    }

    /// Answer no declared path pairs.
    fn declared_pairs_of_the_placed_files(
        &self,
        _input: &DeclaredPairsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError> {
        return Ok(Vec::new());
    }
}

/// A seam the path planner fails through its child-folder walk.
#[test]
fn the_paths_of_a_move_reports_a_seam_failure() {
    let options: MoveOptions = minimal_options();
    let answer: PlacementAnswer = empty_answer();
    let blocks: BTreeMap<String, git_policy_cli_container_tests::source_move_model::TargetBlock> =
        BTreeMap::new();
    let layout: SourceLayoutRecord = layout_record();
    let group: TheGroupOfEachTargetFolder = TheGroupOfEachTargetFolder::default();
    let data: PlacementData = empty_data();
    let result = the_paths_of_a_move(
        &PlanMoveOptions {
            options: &options,
            answer: &answer,
            blocks: &blocks,
            layout: &layout,
            group: &group,
            data: &data,
            level_take: false,
            leaving: None,
        },
        &FailingBoundaries,
    );
    let error: SourceMoveError = match result {
        Ok(_paths) => panic!("the seam failure must be reported"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "NativeGateError");
    assert_eq!(error.message(), "the child-folder seam refused");
}

/// The target checks that fail the retired-index seam.
struct RetiredFailingChecks;

/// Refuse a retired index whose child stands.
impl MoveTargetChecks for RetiredFailingChecks {
    /// Accept the collision check.
    fn refuse_collisions(
        &self,
        _crate_root: &Path,
        _answer: &PlacementAnswer,
    ) -> Result<(), SourceMoveError> {
        return Ok(());
    }

    /// Fail with the retired-index refusal sentence.
    fn retired_index_whose_child_still_stands(
        &self,
        _crate_root: &Path,
        _answer: &PlacementAnswer,
    ) -> Result<String, SourceMoveError> {
        return Ok("the retired child stands".to_string());
    }
}

/// The target checks that fail the collision seam.
struct CollisionFailingChecks;

/// Refuse the collision check.
impl MoveTargetChecks for CollisionFailingChecks {
    /// Fail with the collision refusal sentence.
    fn refuse_collisions(
        &self,
        _crate_root: &Path,
        _answer: &PlacementAnswer,
    ) -> Result<(), SourceMoveError> {
        return Err(SourceMoveError::Refusal(SourceFolderMoveRefusalError::new(
            "two files collide",
        )));
    }

    /// Accept the retired-index check.
    fn retired_index_whose_child_still_stands(
        &self,
        _crate_root: &Path,
        _answer: &PlacementAnswer,
    ) -> Result<String, SourceMoveError> {
        return Ok(String::new());
    }
}

/// The one target-folder group record of the leaving seam tests.
fn target_group() -> TheGroupOfEachTargetFolder {
    let mut shelves: BTreeMap<String, Shelf> = BTreeMap::new();
    shelves.insert(
        "target".to_string(),
        Shelf {
            kind: ShelfKind::Entry,
            purpose: "The fixture target entry.".to_string(),
            children: vec!["target".to_string()],
        },
    );
    let mut rows: BTreeMap<String, TargetRow> = BTreeMap::new();
    rows.insert(
        "cli/target".to_string(),
        TargetRow {
            crate_name: "cli".to_string(),
            folder: "target".to_string(),
            stands_under: "target".to_string(),
            why: "The fixture keeps it as an entry.".to_string(),
            what_it_holds: None,
        },
    );
    return TheGroupOfEachTargetFolder {
        shelves,
        libraries: BTreeMap::new(),
        rows,
    };
}

/// The one-folder planning data of the leaving seam tests.
fn one_folder_data() -> PlacementData {
    let mut folder_placement: BTreeMap<String, Vec<FolderTarget>> = BTreeMap::new();
    folder_placement.insert(
        "native/folder".to_string(),
        vec![FolderTarget {
            target: "cli/target".to_string(),
            files: 1,
        }],
    );
    return PlacementData {
        placements: BTreeMap::new(),
        folder_placement,
        new_target_folders: BTreeMap::new(),
        rows_whose_file_is_gone: Vec::new(),
        item_placements: BTreeMap::new(),
    };
}

/// Write the one source file the leaving seam test reads.
fn write_one_folder_crate(temp: &Path) {
    let folder: PathBuf = temp.join("src/native/folder");
    std::fs::create_dir_all(folder.as_path()).expect("fixture folder is created");
    std::fs::write(folder.join("alpha.rs"), "//! Alpha.\npub fn alpha() {}\n")
        .expect("fixture source is written");
}

/// Run one leaving seam test against a disposable crate.
fn run_leaving_with(
    checks: &dyn MoveTargetChecks
) -> Result<git_policy_cli_container_tests::source_move_model::FilesLeavingAnswer, SourceMoveError>
{
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(parent.as_path()).expect("target directory is created");
    let temp = tempfile::tempdir_in(parent).expect("disposable folder is created");
    write_one_folder_crate(temp.path());
    let crate_root: String = temp.path().to_string_lossy().into_owned();
    let layout: SourceLayoutRecord = layout_record();
    let group: TheGroupOfEachTargetFolder = target_group();
    let data: PlacementData = one_folder_data();
    let decided: BTreeMap<String, git_policy_cli_container_tests::source_placement::PlacementRow> =
        BTreeMap::new();
    return files_leaving_with(
        &FilesLeavingWithInput {
            crate_root: crate_root.as_str(),
            folder: "native/folder",
            files: None,
            layout: &layout,
            group: &group,
            data: &data,
            decided: &decided,
        },
        checks,
    );
}

/// A retired-index refusal reaches the caller as a mover refusal.
#[test]
fn files_leaving_with_propagates_a_retired_index_refusal() {
    let error: SourceMoveError = match run_leaving_with(&RetiredFailingChecks) {
        Ok(_answer) => panic!("the retired-index sentence must refuse the move"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "SourceFolderMoveRefusalError");
    assert_eq!(error.message(), "the retired child stands");
}

/// A collision refusal reaches the caller as a mover refusal.
#[test]
fn files_leaving_with_propagates_a_collision_refusal() {
    let error: SourceMoveError = match run_leaving_with(&CollisionFailingChecks) {
        Ok(_answer) => panic!("the collision sentence must refuse the move"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "SourceFolderMoveRefusalError");
    assert_eq!(error.message(), "two files collide");
}

/// A local folder module path seam for the nested rewrite branch test.
struct LocalFolderNames;

/// Strip the source root's level from a folder path.
impl FolderModulePaths for LocalFolderNames {
    /// The folder path without the source root's own level.
    fn module_path_of_folder(
        &self,
        path: &str,
        source_root: &str,
    ) -> String {
        let prefix: String = format!("{source_root}/");
        return match path.strip_prefix(prefix.as_str()) {
            Some(rest) => rest.to_string(),
            None => path.to_string(),
        };
    }
}

/// One placement for the nested rewrite branch test.
fn placement_at(
    source: &str,
    target: &str,
) -> FilePlacement {
    return FilePlacement {
        source: source.to_string(),
        module: "module".to_string(),
        target: target.to_string(),
        target_module: "module".to_string(),
        target_folder: "target".to_string(),
        module_path: "target".to_string(),
        shelf: None,
        crate_name: "cli".to_string(),
        rule: "the fixture rule".to_string(),
    };
}

/// A nested folder landing in one target folder carries no page-list flag.
#[test]
fn nested_folder_rewrite_one_target_has_no_list_flag() {
    let placements: Vec<FilePlacement> = vec![placement_at(
        "native/parent/child/x.rs",
        "native/target_one/x.rs",
    )];
    let rewrites: Vec<PathRewrite> = nested_folder_rewrites_of(
        &NestedFolderRewritesInput {
            placements: placements.as_slice(),
            source_folder: "native/parent",
            source_root: "native",
            standing: &[],
        },
        &LocalFolderNames,
    );
    assert_eq!(rewrites.len(), 2);
    assert_eq!(rewrites[1].a_list_of_every_target_folder, None);
}

/// A path rewrite record serializes its optional flags only when set.
#[test]
fn path_rewrite_wire_fields_omit_unset_flags() {
    let rewrite: PathRewrite = PathRewrite {
        from: "src/a".to_string(),
        to: "src/b".to_string(),
        a_whole_path: Some(true),
        a_list_of_every_target_folder: None,
    };
    let value: Value = serde_json::to_value(&rewrite).expect("rewrite serializes");
    assert_eq!(value["aWholePath"], Value::Bool(true));
    assert_eq!(value.get("aListOfEveryTargetFolder"), None);
}

/// An undo answer serializes a string index directly.
#[test]
fn undo_answer_string_index_serializes_as_text() {
    let answer: UndoAnswer = UndoAnswer {
        paths: vec!["src/a.rs".to_string()],
        index: UndoAnswerIndex::Answer("staged".to_string()),
    };
    let value: Value = serde_json::to_value(&answer).expect("undo answer serializes");
    assert_eq!(value["index"], Value::String("staged".to_string()));
}

/// The folder maps record keeps its four map fields public and serializable.
#[test]
fn folder_maps_record_keeps_camel_case_wire_names() {
    let maps: TheFolderMaps = TheFolderMaps {
        folder_paths: BTreeMap::new(),
        module_paths: BTreeMap::new(),
        folder_of: BTreeMap::new(),
        new_path_of: BTreeMap::new(),
    };
    let value: Value = serde_json::to_value(&maps).expect("folder maps serialize");
    assert!(value.get("folderPaths").is_some());
    assert!(value.get("newPathOf").is_some());
}

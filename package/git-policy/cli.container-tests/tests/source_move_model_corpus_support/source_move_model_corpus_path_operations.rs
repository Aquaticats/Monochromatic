//! Move path planning operation replayed from a captured request and its seam answers.

use super::source_move_model_corpus_values::boundary_answers;
use super::source_move_model_corpus_values::move_options;
use super::source_move_model_corpus_values::BoundaryAnswers;
use super::OutcomeError;
use git_policy_cli_container_tests::source_move_model_boundaries::DeclaredPairsInput;
use git_policy_cli_container_tests::source_move_model_boundaries::FolderModulePaths;
use git_policy_cli_container_tests::source_move_model_boundaries::MoveTargetChecks;
use git_policy_cli_container_tests::source_move_model_boundaries::ReadsTheSourceLayout;
use git_policy_cli_container_tests::source_move_model_boundaries::ReexportsInput;
use git_policy_cli_container_tests::source_move_model_boundaries::RewritePathsInput;
use git_policy_cli_container_tests::source_move_model_boundaries::SourceLayoutRecord;
use git_policy_cli_container_tests::source_move_model_boundaries::TheMovePathBoundaries;
use git_policy_cli_container_tests::source_move_model_error::SourceMoveError;
use git_policy_cli_container_tests::source_move_model_error::SourceMoveFailure;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::read_files_leaving;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::ReadFilesLeavingInput;
use git_policy_cli_container_tests::source_move_model_files_a_folder_keeps::TheFilesLeaving;
use git_policy_cli_container_tests::source_move_model_node_paths::node_join;
use git_policy_cli_container_tests::source_move_model_paths_a_move_writes::the_paths_of_a_move;
use git_policy_cli_container_tests::source_move_model_paths_a_move_writes::PlanMoveOptions;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_group;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_placement;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::ReadPlacementInput;
use git_policy_cli_container_tests::source_move_model_records::CarriedFolder;
use git_policy_cli_container_tests::source_move_model_records::MoveOptions;
use git_policy_cli_container_tests::source_move_model_records::PathRewrite;
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

/// Replace the crate-root placeholder with the disposable fixture root.
fn with_crate(
    text: &str,
    temp: &Path,
) -> String {
    let temp_text: String = temp.to_string_lossy().into_owned();
    if text == "<crate>" {
        return temp_text;
    }
    if let Some(rest) = text.strip_prefix("<crate>/") {
        return node_join(&[temp_text.as_str(), rest]);
    }
    return text.to_string();
}

/// Resolve one fixture-relative path against the disposable fixture root.
fn resolve_path(
    text: &str,
    temp: &Path,
) -> String {
    let temp_text: String = temp.to_string_lossy().into_owned();
    if text == "<crate>" || text.starts_with("<crate>/") {
        return with_crate(text, temp);
    }
    if text.starts_with('/') {
        return text.to_string();
    }
    return node_join(&[temp_text.as_str(), text]);
}

/// Build the move options from the request with its paths resolved.
fn options_of(
    request: &Value,
    temp: &Path,
) -> MoveOptions {
    let mut options: MoveOptions = move_options(&request["options"]);
    options.crate_root = with_crate(options.crate_root.as_str(), temp);
    options.repository_root = with_crate(options.repository_root.as_str(), temp);
    options.data_path = resolve_path(options.data_path.as_str(), temp);
    options.decided_path = resolve_path(options.decided_path.as_str(), temp);
    options.target_tree_files_path = resolve_path(options.target_tree_files_path.as_str(), temp);
    options.lifts_path = options
        .lifts_path
        .map(|path| return resolve_path(path.as_str(), temp));
    options.group_path = options
        .group_path
        .map(|path| return resolve_path(path.as_str(), temp));
    return options;
}

/// Read the layout facts the request states.
fn request_layout(request: &Value) -> SourceLayoutRecord {
    return SourceLayoutRecord {
        program_crate: request["layout"]["programCrate"]
            .as_str()
            .expect("layout programCrate")
            .to_string(),
        source_folder: request["layout"]["sourceFolder"]
            .as_str()
            .expect("layout sourceFolder")
            .to_string(),
        edition: request["layout"]["edition"]
            .as_str()
            .expect("layout edition")
            .to_string(),
    };
}

/// The layout seam answering the request's stated layout facts.
struct PathLayoutReader {
    /// The expected crate root path text.
    expected_crate_root: String,
    /// The expected data path text.
    expected_data_path: String,
    /// The expected libraries path text.
    expected_lifts_path: String,
    /// The three layout facts.
    layout: SourceLayoutRecord,
}

/// Assert the reader got the paths the path planner computed.
impl ReadsTheSourceLayout for PathLayoutReader {
    /// Answer the stated layout facts when the paths match.
    fn read_source_layout(
        &self,
        crate_root: &Path,
        data_path: &Path,
        lifts_path: &Path,
    ) -> Result<SourceLayoutRecord, SourceMoveFailure> {
        assert_eq!(crate_root.to_string_lossy(), self.expected_crate_root);
        assert_eq!(data_path.to_string_lossy(), self.expected_data_path);
        assert_eq!(lifts_path.to_string_lossy(), self.expected_lifts_path);
        return Ok(self.layout.clone());
    }
}

/// The successful target checks for the fixture placement.
struct PathTargetChecks;

/// Accept collision-free fixture placements and retired-index checks.
impl MoveTargetChecks for PathTargetChecks {
    /// Accept the answer as collision-free.
    fn refuse_collisions(
        &self,
        _crate_root: &Path,
        _answer: &PlacementAnswer,
    ) -> Result<(), SourceMoveError> {
        return Ok(());
    }

    /// Answer the empty refusal sentence for retired-index checks.
    fn retired_index_whose_child_still_stands(
        &self,
        _crate_root: &Path,
        _answer: &PlacementAnswer,
    ) -> Result<String, SourceMoveError> {
        return Ok(String::new());
    }
}

/// The recorded TypeScript answers of sibling seams.
struct RecordedBoundaries {
    /// The recorded seam answers.
    answers: BoundaryAnswers,
    /// The recorded nesting answers matched by standing pairs.
    folder_names: LocalFolderNames,
}

/// The folder module path rule for nested rewrites.
struct LocalFolderNames;

/// Strip the source root's level from a folder path.
impl FolderModulePaths for LocalFolderNames {
    /// The folder path without the source root's own level.
    fn module_path_of_folder(
        &self,
        path: &str,
        source_root: &str,
    ) -> String {
        if source_root.is_empty() {
            return path.to_string();
        }
        let prefix: String = format!("{source_root}/");
        return match path.strip_prefix(prefix.as_str()) {
            Some(rest) => rest.to_string(),
            None => path.to_string(),
        };
    }
}

/// The folder module path rule of the recorded boundary object.
impl FolderModulePaths for RecordedBoundaries {
    /// The folder path without the source root's own level.
    fn module_path_of_folder(
        &self,
        path: &str,
        source_root: &str,
    ) -> String {
        return self.folder_names.module_path_of_folder(path, source_root);
    }
}

/// Answer the sibling seams with their recorded TypeScript answers.
impl TheMovePathBoundaries for RecordedBoundaries {
    /// The recorded rewrite pairs.
    fn rewrite_paths(&self, _input: &RewritePathsInput<'_>) -> Vec<PathRewrite> {
        return self.answers.rewrite_paths.clone();
    }

    /// The recorded re-export rewrite pairs.
    fn reexports_for_the_moved_indexes(
        &self,
        _input: &ReexportsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError> {
        return Ok(self.answers.reexports.clone());
    }

    /// The recorded carried folders.
    fn carried_folders_of(&self, _paths: &[PathRewrite]) -> Vec<CarriedFolder> {
        return self.answers.carried.clone();
    }

    /// The recorded child folder names.
    fn source_folders_inside(
        &self,
        _crate_root: &str,
        _folder: &str,
    ) -> Result<BTreeSet<String>, SourceMoveError> {
        return Ok(self.answers.child_folders.clone());
    }

    /// The recorded declared path pairs.
    fn declared_pairs_of_the_placed_files(
        &self,
        _input: &DeclaredPairsInput<'_>,
    ) -> Result<Vec<PathRewrite>, SourceMoveError> {
        return Ok(self.answers.declared_pairs.clone());
    }
}

/// Run the move path planning case.
pub fn run_move_paths(
    request: &Value,
    temp: &Path,
) -> Result<Value, OutcomeError> {
    let temp_text: String = temp.to_string_lossy().into_owned();
    let options: MoveOptions = options_of(request, temp);
    let layout: SourceLayoutRecord = request_layout(request);
    let layout_reader: PathLayoutReader = PathLayoutReader {
        expected_crate_root: options.crate_root.clone(),
        expected_data_path: options.data_path.clone(),
        expected_lifts_path: options
            .lifts_path
            .clone()
            .unwrap_or_else(|| {
                return node_join(&[
                    options.crate_root.as_str(),
                    "layout-placement",
                    "the-libraries-the-split-lifts.json",
                ]);
            }),
        layout: layout.clone(),
    };
    let group = read_group(options.crate_root.as_str(), options.group_path.as_deref())?;
    let data = match read_placement_data(Path::new(options.data_path.as_str())) {
        Ok(found) => found,
        Err(error) => return Err(super::outcome_error(error.name(), error.message())),
    };
    let checks: PathTargetChecks = PathTargetChecks;
    let source_folder: &str = request["sourceFolder"].as_str().expect("sourceFolder");
    let mode: &str = request["mode"].as_str().expect("mode");
    let (answer, leaving): (PlacementAnswer, Option<TheFilesLeaving>) = if mode == "whole" {
        let found = read_placement(
            &ReadPlacementInput {
                crate_root: temp_text.as_str(),
                source_folder,
                data_path: options.data_path.as_str(),
                decided_path: options.decided_path.as_str(),
                lifts_path: options.lifts_path.as_deref(),
                group_path: options.group_path.as_deref(),
            },
            &layout_reader,
            &checks,
        )?;
        (found, None)
    } else {
        let files: Option<Vec<String>> = request["files"]
            .as_array()
            .map(|items| {
                return items
                    .iter()
                    .map(|item| return item.as_str().expect("file path").to_string())
                    .collect();
            });
        let found = read_files_leaving(
            &ReadFilesLeavingInput {
                crate_root: temp_text.as_str(),
                folder: source_folder,
                files: files.as_ref().map(|items| return items.as_slice()),
                data_path: options.data_path.as_str(),
                decided_path: options.decided_path.as_str(),
                lifts_path: options.lifts_path.as_deref(),
                group_path: options.group_path.as_deref(),
            },
            &layout_reader,
            &checks,
        )?;
        (found.answer, Some(found.leaving))
    };
    let boundaries: RecordedBoundaries = RecordedBoundaries {
        answers: boundary_answers(request),
        folder_names: LocalFolderNames,
    };
    let blocks: BTreeMap<String, git_policy_cli_container_tests::source_move_model_records::TargetBlock> = BTreeMap::new();
    let paths = the_paths_of_a_move(
        &PlanMoveOptions {
            options: &options,
            answer: &answer,
            blocks: &blocks,
            layout: &layout,
            group: &group,
            data: &data,
            level_take: request["levelTake"].as_bool().expect("levelTake"),
            leaving: leaving.as_ref(),
        },
        &boundaries,
    )?;
    return Ok(serde_json::to_value(&paths).expect("move paths serialize"));
}

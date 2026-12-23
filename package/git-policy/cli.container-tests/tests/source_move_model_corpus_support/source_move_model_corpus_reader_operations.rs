//! Filesystem reader operations replayed from captured source move model requests.

use super::outcome_error;
use super::source_move_model_corpus_values::optional_strings;
use super::source_move_model_corpus_values::strings;
use super::OutcomeError;
use git_policy_cli_container_tests::source_move_model_boundaries::MoveTargetChecks;
use git_policy_cli_container_tests::source_move_model_boundaries::ReadsTextOrNothing;
use git_policy_cli_container_tests::source_move_model_boundaries::ReadsTheSourceLayout;
use git_policy_cli_container_tests::source_move_model_boundaries::SourceLayoutRecord;
use git_policy_cli_container_tests::source_move_model_error::SourceMoveError;
use git_policy_cli_container_tests::source_move_model_error::SourceMoveFailure;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::read_files_leaving;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::files_leaving_with;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::FilesLeavingWithInput;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::ReadFilesLeavingInput;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::files_standing_beside;
use git_policy_cli_container_tests::source_move_model_files_a_target_folder_holds::FilesStandingBesideInput;
use git_policy_cli_container_tests::source_move_model_node_paths::node_join;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_group;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_layout;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_placement;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_placement_with;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::refuse_rows_that_place_nothing;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::ReadPlacementInput;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::ReadPlacementWithInput;
use git_policy_cli_container_tests::source_move_model_reading_the_target_blocks::read_target_blocks;
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use git_policy_cli_container_tests::source_placement_reading_the_decided_rows::read_every_decided_row;
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use serde::Serialize;
use serde::Serializer;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// Read the layout facts the fixture request states.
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

/// The layout seam records the three paths and answers the request's layout facts.
struct StubLayoutReader {
    /// The expected crate root path text.
    expected_crate_root: String,
    /// The expected data path text.
    expected_data_path: String,
    /// The expected libraries path text.
    expected_lifts_path: String,
    /// The three layout facts the request states.
    layout: SourceLayoutRecord,
}

/// Assert the reader got the exact paths the mover computed.
impl ReadsTheSourceLayout for StubLayoutReader {
    /// Record the three paths and answer the stated layout facts.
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

/// Build the layout stub with expected paths for one request.
fn layout_reader_for(
    request: &Value,
    temp: &Path,
) -> StubLayoutReader {
    let temp_text: String = temp.to_string_lossy().into_owned();
    let data_path: String = resolve_path(
        request["dataPath"].as_str().expect("dataPath"),
        temp,
    );
    let lifts_path: String = match request["liftsPath"].as_str() {
        Some(named) => resolve_path(named, temp),
        None => node_join(&[
            temp_text.as_str(),
            "layout-placement",
            "the-libraries-the-split-lifts.json",
        ]),
    };
    return StubLayoutReader {
        expected_crate_root: temp_text,
        expected_data_path: data_path,
        expected_lifts_path: lifts_path,
        layout: request_layout(request),
    };
}

/// The target checks a successful fixture placement passes.
struct FixtureTargetChecks;

/// Answer no collision and no standing retired child.
impl MoveTargetChecks for FixtureTargetChecks {
    /// Accept the placement answer as collision-free.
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

/// The file reader the standing-file list uses.
struct FixtureTextReader;

/// Read files and answer nothing when the path is missing.
impl ReadsTextOrNothing for FixtureTextReader {
    /// Read one file's text,
    /// or nothing on a missing-path error.
    fn text_or_nothing(&self, path: &Path) -> Result<Option<String>, std::io::Error> {
        return match std::fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        };
    }
}

/// A group record serialized through the shared wire helper for comparison.
struct GroupJson<'a>(&'a TheGroupOfEachTargetFolder);

/// Serialize the group record with its snake_case fields.
impl Serialize for GroupJson<'_> {
    /// Write the group record's wire object.
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return git_policy_cli_container_tests::source_move_model_group_wire::serialize_group(self.0, serializer);
    }
}

/// Run one filesystem reader operation and serialize its answer.
pub fn run_reader(
    operation: &str,
    request: &Value,
    temp: &Path,
) -> Result<Value, OutcomeError> {
    let temp_text: String = temp.to_string_lossy().into_owned();
    let checks: FixtureTargetChecks = FixtureTargetChecks;
    return match operation {
        "read-target-blocks" => {
            let path_text: String = resolve_path(
                request["path"].as_str().expect("path"),
                temp,
            );
            match read_target_blocks(Path::new(path_text.as_str())) {
                Ok(blocks) => Ok(serde_json::to_value(&blocks).expect("blocks serialize")),
                Err(error) => Err(error.into()),
            }
        }
        "files-standing-beside" => {
            let crate_root: String = with_crate(
                request["crateRoot"].as_str().expect("crateRoot"),
                temp,
            );
            // The names this move writes.
            let writing: BTreeSet<String> = strings(&request["writing"]).into_iter().collect();
            // The names the standing index lists.
            let listed: Vec<String> = strings(&request["listed"]);
            let reader: FixtureTextReader = FixtureTextReader;
            match files_standing_beside(
                &FilesStandingBesideInput {
                    crate_root: crate_root.as_str(),
                    folder_path: request["folderPath"].as_str().expect("folderPath"),
                    listed: listed.as_slice(),
                    writing: &writing,
                },
                &reader,
            ) {
                Ok(files) => Ok(serde_json::to_value(&files).expect("files serialize")),
                Err(error) => Err(error.into()),
            }
        }
        "read-group" => {
            let crate_root: String = with_crate(
                request["crateRoot"].as_str().expect("crateRoot"),
                temp,
            );
            let group_path: Option<String> = request["groupPath"]
                .as_str()
                .map(|text| return resolve_path(text, temp));
            match read_group(crate_root.as_str(), group_path.as_deref()) {
                Ok(group) => Ok(serde_json::to_value(GroupJson(&group)).expect("group serializes")),
                Err(error) => Err(error.into()),
            }
        }
        "read-layout" => {
            let crate_root: String = with_crate(
                request["crateRoot"].as_str().expect("crateRoot"),
                temp,
            );
            let data_path: String = resolve_path(
                request["dataPath"].as_str().expect("dataPath"),
                temp,
            );
            let lifts_path: Option<String> = request["liftsPath"]
                .as_str()
                .map(|text| return resolve_path(text, temp));
            let layout_reader: StubLayoutReader = layout_reader_for(request, temp);
            match read_layout(
                crate_root.as_str(),
                data_path.as_str(),
                lifts_path.as_deref(),
                &layout_reader,
            ) {
                Ok(layout) => Ok(serde_json::to_value(&layout).expect("layout serializes")),
                Err(error) => Err(outcome_error(error.name, error.message)),
            }
        }
        "refuse-rows-that-place-nothing" => {
            let crate_root: String = with_crate(
                request["crateRoot"].as_str().expect("crateRoot"),
                temp,
            );
            let data_path: String = resolve_path(
                request["dataPath"].as_str().expect("dataPath"),
                temp,
            );
            let data = match read_placement_data(Path::new(data_path.as_str())) {
                Ok(found) => found,
                Err(error) => return Err(outcome_error(error.name(), error.message())),
            };
            match refuse_rows_that_place_nothing(
                crate_root.as_str(),
                &data,
                request["sourceRoot"].as_str().expect("sourceRoot"),
            ) {
                Ok(()) => Ok(Value::Null),
                Err(error) => Err(error.into()),
            }
        }
        "read-placement" => {
            let layout_reader: StubLayoutReader = layout_reader_for(request, temp);
            let data_path: String = resolve_path(
                request["dataPath"].as_str().expect("dataPath"),
                temp,
            );
            let decided_path: String = resolve_path(
                request["decidedPath"].as_str().expect("decidedPath"),
                temp,
            );
            let lifts_path: Option<String> = request["liftsPath"]
                .as_str()
                .map(|text| return resolve_path(text, temp));
            let group_path: Option<String> = request["groupPath"]
                .as_str()
                .map(|text| return resolve_path(text, temp));
            match read_placement(
                &ReadPlacementInput {
                    crate_root: temp_text.as_str(),
                    source_folder: request["sourceFolder"].as_str().expect("sourceFolder"),
                    data_path: data_path.as_str(),
                    decided_path: decided_path.as_str(),
                    lifts_path: lifts_path.as_deref(),
                    group_path: group_path.as_deref(),
                },
                &layout_reader,
                &checks,
            ) {
                Ok(answer) => Ok(serde_json::to_value(&answer).expect("answer serializes")),
                Err(error) => Err(error.into()),
            }
        }
        "read-placement-with" => {
            let layout: SourceLayoutRecord = request_layout(request);
            let group = read_group(temp_text.as_str(), None)?;
            let data_path: String = resolve_path(
                request["dataPath"].as_str().expect("dataPath"),
                temp,
            );
            let decided_path: String = resolve_path(
                request["decidedPath"].as_str().expect("decidedPath"),
                temp,
            );
            match read_placement_with(
                &ReadPlacementWithInput {
                    crate_root: temp_text.as_str(),
                    source_folder: request["sourceFolder"].as_str().expect("sourceFolder"),
                    data_path: data_path.as_str(),
                    decided_path: decided_path.as_str(),
                    layout: &layout,
                    group: &group,
                },
                &checks,
            ) {
                Ok(answer) => Ok(serde_json::to_value(&answer).expect("answer serializes")),
                Err(error) => Err(error.into()),
            }
        }
        "read-files-leaving" => {
            let layout_reader: StubLayoutReader = layout_reader_for(request, temp);
            let files: Option<Vec<String>> = optional_strings(&request["files"]);
            let data_path: String = resolve_path(
                request["dataPath"].as_str().expect("dataPath"),
                temp,
            );
            let decided_path: String = resolve_path(
                request["decidedPath"].as_str().expect("decidedPath"),
                temp,
            );
            let lifts_path: Option<String> = request["liftsPath"]
                .as_str()
                .map(|text| return resolve_path(text, temp));
            let group_path: Option<String> = request["groupPath"]
                .as_str()
                .map(|text| return resolve_path(text, temp));
            match read_files_leaving(
                &ReadFilesLeavingInput {
                    crate_root: temp_text.as_str(),
                    folder: request["folder"].as_str().expect("folder"),
                    files: files.as_ref().map(|items| return items.as_slice()),
                    data_path: data_path.as_str(),
                    decided_path: decided_path.as_str(),
                    lifts_path: lifts_path.as_deref(),
                    group_path: group_path.as_deref(),
                },
                &layout_reader,
                &checks,
            ) {
                Ok(answer) => Ok(serde_json::to_value(&answer).expect("leaving serializes")),
                Err(error) => Err(error.into()),
            }
        }
        "files-leaving-with" => {
            let layout: SourceLayoutRecord = request_layout(request);
            let group = read_group(temp_text.as_str(), None)?;
            let data_path: String = resolve_path(
                request["dataPath"].as_str().expect("dataPath"),
                temp,
            );
            let decided_path: String = resolve_path(
                request["decidedPath"].as_str().expect("decidedPath"),
                temp,
            );
            let data = match read_placement_data(Path::new(data_path.as_str())) {
                Ok(found) => found,
                Err(error) => return Err(outcome_error(error.name(), error.message())),
            };
            let decided = match read_every_decided_row(Path::new(decided_path.as_str())) {
                Ok(found) => found,
                Err(error) => return Err(outcome_error(error.name(), error.message())),
            };
            let files: Option<Vec<String>> = optional_strings(&request["files"]);
            match files_leaving_with(
                &FilesLeavingWithInput {
                    crate_root: temp_text.as_str(),
                    folder: request["folder"].as_str().expect("folder"),
                    files: files.as_ref().map(|items| return items.as_slice()),
                    layout: &layout,
                    group: &group,
                    data: &data,
                    decided: &decided,
                },
                &checks,
            ) {
                Ok(answer) => Ok(serde_json::to_value(&answer).expect("leaving serializes")),
                Err(error) => Err(error.into()),
            }
        }
        other => panic!("unknown reader operation {other}"),
    };
}

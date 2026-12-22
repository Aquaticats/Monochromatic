//! Deserializers from captured JSON requests into the mover's own request records.

use git_policy_cli_container_tests::source_placement::FilePlacement;
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use git_policy_cli_container_tests::source_placement::RefusedFile;
use git_policy_cli_container_tests::source_placement::SourceFile;
use git_policy_cli_container_tests::source_placement::SplitIndexPlacement;
use git_policy_cli_container_tests::source_move_model_records::CarriedFolder;
use git_policy_cli_container_tests::source_move_model_records::MoveOptions;
use git_policy_cli_container_tests::source_move_model_records::PathRewrite;
use git_policy_cli_container_tests::source_move_model_records::TargetBlock;
use git_policy_cli_container_tests::source_move_model_records::TargetBlockFile;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// Read one required string field.
fn text(value: &Value) -> String {
    return value
        .as_str()
        .expect("request string field")
        .to_string();
}

/// Read one optional string field.
pub fn optional_text(value: &Value) -> Option<String> {
    return value.as_str().map(str::to_string);
}

/// Read one string list field.
pub fn strings(value: &Value) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            found.push(text(item));
        }
    }
    return found;
}

/// Read one optional string list field.
pub fn optional_strings(value: &Value) -> Option<Vec<String>> {
    if value.is_array() {
        return Some(strings(value));
    }
    return None;
}

/// Read one object into a sorted map of strings.
pub fn string_map(value: &Value) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (key, entry) in object {
            if let Some(text_value) = entry.as_str() {
                map.insert(key.clone(), text_value.to_string());
            }
        }
    }
    return map;
}

/// Read one source placement record.
pub fn file_placement(value: &Value) -> FilePlacement {
    return FilePlacement {
        source: text(&value["source"]),
        module: text(&value["module"]),
        target: text(&value["target"]),
        target_module: text(&value["targetModule"]),
        target_folder: text(&value["targetFolder"]),
        module_path: text(&value["modulePath"]),
        shelf: optional_text(&value["shelf"]),
        crate_name: text(&value["crate"]),
        rule: text(&value["rule"]),
    };
}

/// Read one refused file record.
fn refused_file(value: &Value) -> RefusedFile {
    return RefusedFile {
        source: text(&value["source"]),
        message: text(&value["message"]),
    };
}

/// Read one split index record.
pub fn split_index(value: &Value) -> SplitIndexPlacement {
    return SplitIndexPlacement {
        source: text(&value["source"]),
        target_folder: text(&value["targetFolder"]),
        target: text(&value["target"]),
        module_path: text(&value["modulePath"]),
        text: text(&value["text"]),
        carried: strings(&value["carried"]),
        reexported_names: strings(&value["reexportedNames"]),
        old_paragraph: text(&value["oldParagraph"]),
        old_note_after_the_list: text(&value["oldNoteAfterTheList"]),
    };
}

/// Read one placement answer record.
pub fn placement_answer(value: &Value) -> PlacementAnswer {
    let mut placements: Vec<FilePlacement> = Vec::new();
    for entry in value["placements"].as_array().expect("placements list") {
        placements.push(file_placement(entry));
    }
    let mut refused: Vec<RefusedFile> = Vec::new();
    for entry in value["refused"].as_array().expect("refused list") {
        refused.push(refused_file(entry));
    }
    let mut split_indexes: Vec<SplitIndexPlacement> = Vec::new();
    for entry in value["splitIndexes"].as_array().expect("split list") {
        split_indexes.push(split_index(entry));
    }
    return PlacementAnswer {
        placements,
        refused,
        target_folders: strings(&value["targetFolders"]),
        split_indexes,
        removed_indexes: strings(&value["removedIndexes"]),
        retired_index_top_docs: Vec::new(),
        reported_target_folders: strings(&value["reportedTargetFolders"]),
    };
}

/// Read one source file record.
pub fn source_file(value: &Value) -> SourceFile {
    return SourceFile {
        path: text(&value["path"]),
        module: text(&value["module"]),
        text: text(&value["text"]),
        sidecar: value["sidecar"].as_bool().unwrap_or(false),
        test_target: value["testTarget"].as_bool().unwrap_or(false),
        declared_by: strings(&value["declaredBy"]),
    };
}

/// Read one path rewrite record.
pub fn path_rewrite(value: &Value) -> PathRewrite {
    return PathRewrite {
        from: text(&value["from"]),
        to: text(&value["to"]),
        a_whole_path: value["aWholePath"].as_bool(),
        a_list_of_every_target_folder: value["aListOfEveryTargetFolder"].as_bool(),
    };
}

/// Read one carried folder record.
pub fn carried_folder(value: &Value) -> CarriedFolder {
    return CarriedFolder {
        from: text(&value["from"]),
        path_under_src: text(&value["pathUnderSrc"]),
        to: strings(&value["to"]),
        under: strings(&value["under"]),
    };
}

/// Read one target block record.
fn target_block(value: &Value) -> TargetBlock {
    let mut files: Vec<TargetBlockFile> = Vec::new();
    for entry in value["files"].as_array().expect("block files") {
        files.push(TargetBlockFile {
            name: text(&entry["name"]),
            sentence: text(&entry["sentence"]),
        });
    }
    return TargetBlock {
        job_sentence: optional_text(&value["jobSentence"]),
        uses_row: optional_strings(&value["usesRow"]),
        files,
    };
}

/// Read one move options record from its JSON form.
pub fn move_options(value: &Value) -> MoveOptions {
    return MoveOptions {
        crate_root: text(&value["crateRoot"]),
        repository_root: text(&value["repositoryRoot"]),
        source_folder: text(&value["sourceFolder"]),
        files: optional_strings(&value["files"]),
        data_path: text(&value["dataPath"]),
        decided_path: text(&value["decidedPath"]),
        target_tree_files_path: text(&value["targetTreeFilesPath"]),
        dry_run: value["dryRun"].as_bool().unwrap_or(false),
        check_command: optional_text(&value["checkCommand"]),
        message: optional_text(&value["message"]),
        lifts_path: optional_text(&value["liftsPath"]),
        group_path: optional_text(&value["groupPath"]),
        beside_the_crate: optional_strings(&value["besideTheCrate"]),
        git_environment: if value["gitEnvironment"].is_object() {
            Some(string_map(&value["gitEnvironment"]))
        } else {
            None
        },
    };
}

/// The recorded answers of sibling seams for one move path case.
pub struct BoundaryAnswers {
    /// The rewrite pairs the sibling rewrite planner answered.
    pub rewrite_paths: Vec<PathRewrite>,
    /// The re-export rewrite pairs the sibling planner answered.
    pub reexports: Vec<PathRewrite>,
    /// The carried folders the sibling reader answered.
    pub carried: Vec<CarriedFolder>,
    /// The child folders the sibling walk answered.
    pub child_folders: BTreeSet<String>,
    /// The declared `#[path]` pairs the sibling reader answered.
    pub declared_pairs: Vec<PathRewrite>,
}

/// Read the recorded boundary answers from a move path request.
pub fn boundary_answers(request: &Value) -> BoundaryAnswers {
    let mut rewrite_paths: Vec<PathRewrite> = Vec::new();
    if let Some(items) = request["boundaryAnswers"]["rewritePaths"].as_array() {
        for entry in items {
            rewrite_paths.push(path_rewrite(entry));
        }
    }
    let mut reexports: Vec<PathRewrite> = Vec::new();
    if let Some(items) = request["boundaryAnswers"]["reexports"].as_array() {
        for entry in items {
            reexports.push(path_rewrite(entry));
        }
    }
    let mut carried: Vec<CarriedFolder> = Vec::new();
    if let Some(items) = request["boundaryAnswers"]["carried"].as_array() {
        for entry in items {
            carried.push(carried_folder(entry));
        }
    }
    let mut declared_pairs: Vec<PathRewrite> = Vec::new();
    if let Some(items) = request["boundaryAnswers"]["declaredPairs"].as_array() {
        for entry in items {
            declared_pairs.push(path_rewrite(entry));
        }
    }
    return BoundaryAnswers {
        rewrite_paths,
        reexports,
        carried,
        child_folders: strings(&request["boundaryAnswers"]["childFolders"])
            .into_iter()
            .collect(),
        declared_pairs,
    };
}

/// Read the fixture blocks the target-block helper case queries.
pub fn target_blocks(value: &Value) -> BTreeMap<String, TargetBlock> {
    let mut blocks: BTreeMap<String, TargetBlock> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (key, entry) in object {
            blocks.insert(key.clone(), target_block(entry));
        }
    }
    return blocks;
}

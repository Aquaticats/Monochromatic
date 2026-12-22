//! Filesystem and new-text fixture operations for the source-move path corpus.

use super::error_outcome;
use super::object_of;
use super::parse;
use super::success_outcome;
use git_policy_cli_container_tests::source_move_path_files_to_rewrite::FilesToRewriteInput;
use git_policy_cli_container_tests::source_move_path_files_to_rewrite::every_entry_under;
use git_policy_cli_container_tests::source_move_path_files_to_rewrite::files_to_rewrite;
use git_policy_cli_container_tests::source_move_path_files_to_rewrite::level_moves;
use git_policy_cli_container_tests::source_move_path_files_to_rewrite::source_texts_of;
use git_policy_cli_container_tests::source_move_path_new_text::the_new_text_of_every_file;
use git_policy_cli_container_tests::source_move_path_new_text_types::CrateRootTextRequest;
use git_policy_cli_container_tests::source_move_path_new_text_types::MoveTextCollaborators;
use git_policy_cli_container_tests::source_move_path_new_text_types::NewTextOptions;
use git_policy_cli_container_tests::source_move_path_new_text_types::TheMovePathsInput;
use git_policy_cli_container_tests::source_move_path_new_text_types::WidenRequest;
use git_policy_cli_container_tests::source_move_path_new_text_types::WideningAnswer;
use git_policy_cli_container_tests::source_move_path_production_text::is_a_test_file;
use git_policy_cli_container_tests::source_move_path_production_text::production_text_of;
use git_policy_cli_container_tests::source_move_path_types::SourceMovePathError;
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

// The identity collaborators for fixtures whose inputs hit no sibling transform.
struct IdentityCollaborators;

// Leave the placed file's text unchanged and report no widened records.
impl MoveTextCollaborators for IdentityCollaborators {
    fn widen(
        &self,
        request: WidenRequest<'_>,
    ) -> Result<WideningAnswer, SourceMovePathError> {
        return Ok(WideningAnswer {
            text: request.text.to_string(),
            widened: Vec::new(),
            fields: Vec::new(),
        });
    }

    // Leave a level-take text unchanged when it holds no parent climbs.
    fn drop_one_parent(
        &self,
        text: &str,
        _path: &str,
    ) -> String {
        return text.to_string();
    }

    // Leave the crate root unchanged when its declarations name no moved folder.
    fn crate_root_text(
        &self,
        request: CrateRootTextRequest<'_>,
    ) -> Result<String, SourceMovePathError> {
        return Ok(request.text.to_string());
    }
}

// Read one string field of a fixture object.
fn text<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value[key].as_str().expect("field is a string");
}

// Read one string list field of a fixture object.
fn strings(
    value: &Value,
    key: &str,
) -> Vec<String> {
    return value[key]
        .as_array()
        .expect("field is a list")
        .iter()
        .map(|item| return item.as_str().expect("list item is a string").to_string())
        .collect();
}

// Read one bool field of a fixture object.
fn flag(
    value: &Value,
    key: &str,
) -> bool {
    return value[key].as_bool().expect("field is a boolean");
}

// Convert any serializable value into JSON.
fn json<T: serde::Serialize>(value: T) -> Value {
    return serde_json::to_value(value).expect("result serializes");
}

// Run one operation of the filesystem or new-text group.
pub(super) fn outcome_of(
    operation: &str,
    request: &Value,
    dir: &Path,
) -> Value {
    return match operation {
        "source-file-predicates" => source_file_predicates(request),
        "files-to-rewrite" => files_to_rewrite_case(request, dir),
        "level-moves" => level_moves_case(request, dir),
        "every-entry-under" => every_entry_under_case(request, dir),
        "source-texts-of" => source_texts_of_case(dir),
        "new-text" => new_text_case(request, dir),
        other => panic!("unknown source-move path operation {other}"),
    };
}

// Compare the test-file predicate and production-text reader.
fn source_file_predicates(request: &Value) -> Value {
    let mut test_flags: Vec<Value> = Vec::new();
    for item in request["paths"].as_array().expect("paths is a list") {
        test_flags.push(Value::Bool(is_a_test_file(
            item.as_str().expect("path is a string"),
        )));
    }
    let mut production: Vec<Value> = Vec::new();
    for item in request["productions"]
        .as_array()
        .expect("productions is a list")
    {
        let text_value: String = production_text_of(text(item, "text"), text(item, "path"))
            .expect("production text reads its lines");
        production.push(Value::String(text_value));
    }
    return success_outcome(object_of(vec![
        ("isATestFile", Value::Array(test_flags)),
        ("productionTextOf", Value::Array(production)),
    ]));
}

// Run the file walk over the disposable crate root.
fn files_to_rewrite_case(
    request: &Value,
    dir: &Path,
) -> Value {
    let beside: Vec<PathBuf> = request
        .get("besideTheCrate")
        .and_then(Value::as_array)
        .map(|items| {
            return items
                .iter()
                .map(|item| return dir.join(item.as_str().expect("beside path is a string")))
                .collect();
        })
        .unwrap_or_default();
    let paths = files_to_rewrite(&FilesToRewriteInput {
        crate_root: dir,
        beside_the_crate: &beside,
    })
    .expect("files to rewrite read the tree");
    return success_outcome(json(paths));
}

// Run the level moves over the disposable crate root.
fn level_moves_case(
    request: &Value,
    dir: &Path,
) -> Value {
    let taken: Vec<String> = strings(request, "taken");
    let moved =
        level_moves(dir, text(request, "sourceRoot"), &taken).expect("level moves read the tree");
    return success_outcome(json(moved));
}

// Run one entry listing below a fixture folder.
fn every_entry_under_case(
    request: &Value,
    dir: &Path,
) -> Value {
    let entries = every_entry_under(&dir.join(text(request, "folder")), "")
        .expect("entry walk reads the tree");
    return success_outcome(json(entries));
}

// Read every Rust source text of the disposable crate root.
fn source_texts_of_case(dir: &Path) -> Value {
    let texts = source_texts_of(dir).expect("source texts read the tree");
    return success_outcome(json(texts));
}

// Run the new-text pass with the fixture's typed collaborator stand-ins.
fn new_text_case(
    request: &Value,
    dir: &Path,
) -> Value {
    let options = NewTextOptions {
        crate_root: dir,
        source_folder: text(request, "sourceFolder"),
        beside_the_crate: &[],
    };
    let group = TheGroupOfEachTargetFolder::default();
    let placement_list = parse::placements_of(&request["placements"]);
    let placement_moved = parse::moved_of(&request["placementMoved"]);
    let paths = parse::rewrites_of(&request["paths"]);
    let reexports = parse::rewrites_of(&request["reexports"]);
    let removed = strings(request, "removed");
    let carried = parse::carried_of(&request["carried"]);
    let child_folders = strings(request, "childFolders");
    let declared_pairs = parse::rewrites_of(&request["declaredPairs"]);
    let folder_of = parse::pairs_of(&request["folderOf"]);
    let new_path_of = parse::pairs_of(&request["newPathOf"]);
    let move_paths = TheMovePathsInput {
        source_root: text(request, "sourceRoot"),
        level_take: flag(request, "levelTake"),
        group: &group,
        old_folder: text(request, "oldFolder"),
        leaving_sources: None,
        the_folder_goes: flag(request, "theFolderGoes"),
        placements: &placement_list,
        placement_moved: &placement_moved,
        paths: &paths,
        reexports: &reexports,
        removed: &removed,
        carried: &carried,
        child_folders: &child_folders,
        declared_pairs: &declared_pairs,
        folder_of: &folder_of,
        new_path_of: &new_path_of,
    };
    return match the_new_text_of_every_file(&options, &move_paths, &IdentityCollaborators) {
        Ok(texts) => success_outcome(json(texts)),
        Err(SourceMovePathError::Refusal(refusal)) => {
            error_outcome(refusal.name(), &refusal.to_string())
        }
        Err(SourceMovePathError::Io(error)) => error_outcome("Error", &error.to_string()),
    };
}

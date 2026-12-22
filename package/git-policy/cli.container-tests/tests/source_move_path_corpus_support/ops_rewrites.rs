//! Rewrite and spelling fixture operations for the source-move path corpus.

use super::error_outcome;
use super::object_of;
use super::parse;
use super::success_outcome;
use git_policy_cli_container_tests::source_move_path_braced_uses::braced_use_rewrites_of;
use git_policy_cli_container_tests::source_move_path_folder_twice::SpellingsThatDisagreeInput;
use git_policy_cli_container_tests::source_move_path_folder_twice::replace_whole_path;
use git_policy_cli_container_tests::source_move_path_folder_twice::spellings_that_disagree;
use git_policy_cli_container_tests::source_move_path_folder_twice::use_names_kept;
use git_policy_cli_container_tests::source_move_path_includes::changed_lines;
use git_policy_cli_container_tests::source_move_path_includes::include_rewrites_of;
use git_policy_cli_container_tests::source_move_path_lexing::escape_for_reg_exp;
use git_policy_cli_container_tests::source_move_path_path_attributes_declared::declared_pairs_of_the_placed_files;
use git_policy_cli_container_tests::source_move_path_path_attributes_of_file::PathAttributeRewritesInput;
use git_policy_cli_container_tests::source_move_path_path_attributes_of_file::path_attribute_rewrites_of;
use git_policy_cli_container_tests::source_move_path_paths::folder_path_of_placement;
use git_policy_cli_container_tests::source_move_path_paths::module_path_of;
use git_policy_cli_container_tests::source_move_path_rewrite_text::RewriteTextInput;
use git_policy_cli_container_tests::source_move_path_rewrite_text::rewrite_text;
use git_policy_cli_container_tests::source_move_path_rewrites::RewritePathsInput;
use git_policy_cli_container_tests::source_move_path_rewrites::carried_folders_of;
use git_policy_cli_container_tests::source_move_path_rewrites::rewrite_paths;
use git_policy_cli_container_tests::source_move_path_spellings::crate_chains_of;
use git_policy_cli_container_tests::source_move_path_spellings::spellings_of_a_folder_in;
use git_policy_cli_container_tests::source_move_path_super_rewrites::super_rewrites_of;
use serde_json::Value;
use std::path::Path;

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

// Read one placement list from a fixture value.
fn placements(
    value: &Value
) -> Vec<git_policy_cli_container_tests::source_placement::FilePlacement> {
    return parse::placements_of(value);
}

// Run one sequence of rewrite inputs and serialize each answer.
fn each_rewrite(
    request: &Value,
    mut body: impl FnMut(&Value) -> Value,
) -> Value {
    let inputs: &Vec<Value> = request["inputs"].as_array().expect("inputs is a list");
    let mut results: Vec<Value> = Vec::new();
    for input in inputs {
        results.push(body(input));
    }
    return success_outcome(Value::Array(results));
}

// Run one operation of the pure rewrite group, or answer nothing when it is foreign.
pub(super) fn outcome_of(
    operation: &str,
    request: &Value,
    dir: &Path,
) -> Option<Value> {
    return match operation {
        "rewrite-paths" => Some(each_rewrite(request, |input| {
            let placement_list = placements(&input["placements"]);
            return json(rewrite_paths(&RewritePathsInput {
                placements: &placement_list,
                old_folder: text(input, "oldFolder"),
                source_folder: text(input, "sourceFolder"),
                source_root: text(input, "sourceRoot"),
                level_take: flag(input, "levelTake"),
                the_folder_goes: flag(input, "theFolderGoes"),
            }));
        })),
        "carried-folders" => Some(each_rewrite(request, |input| {
            let paths = parse::rewrites_of(&input["paths"]);
            return json(carried_folders_of(&paths));
        })),
        "path-spelling-helpers" => Some(path_spelling_helpers(request)),
        "rewrite-text" => Some(each_rewrite(request, |input| {
            return Value::String(rewrite_text_case(input));
        })),
        "includes" => Some(each_rewrite(request, |input| {
            let moved = parse::pairs_of(&input["movedPaths"]);
            return json(include_rewrites_of(
                text(input, "source"),
                text(input, "newSource"),
                text(input, "text"),
                &moved,
            ));
        })),
        "changed-lines" => Some(each_rewrite(request, |input| {
            return json(changed_lines(text(input, "before"), text(input, "after")));
        })),
        "super-rewrites" => Some(each_rewrite(request, |input| {
            let placement_list = placements(&input["placements"]);
            return json(super_rewrites_of(text(input, "source"), &placement_list));
        })),
        "braced-uses" => Some(braced_uses(request)),
        "path-attribute-rewrites" => Some(path_attribute_rewrites(request, dir)),
        "declared-pairs" => Some(declared_pairs(request, dir)),
        "spellings-of-folder" => Some(each_rewrite(request, |input| {
            let chains = strings(input, "crateChains");
            let children = strings(input, "childFolders");
            return json(spellings_of_a_folder_in(
                text(input, "text"),
                text(input, "name"),
                &chains,
                text(input, "sourceRoot"),
                &children,
            ));
        })),
        "crate-chains" => Some(each_rewrite(request, |input| {
            return json(crate_chains_of(
                text(input, "path"),
                text(input, "sourceRoot"),
            ));
        })),
        "spellings-that-disagree" => Some(each_rewrite(request, |input| {
            let carried = parse::carried_of(&input["carried"]);
            let rewrites = parse::rewrites_of(&input["rewrites"]);
            let children = strings(input, "childFolders");
            return json(spellings_that_disagree(&SpellingsThatDisagreeInput {
                path: text(input, "path"),
                before: text(input, "before"),
                after: text(input, "after"),
                carried: &carried,
                rewrites: &rewrites,
                source_root: text(input, "sourceRoot"),
                child_folders: &children,
            }));
        })),
        "use-names-kept" => Some(each_rewrite(request, |input| {
            let placement_list = placements(&input["placements"]);
            return json(use_names_kept(
                text(input, "text"),
                text(input, "folder"),
                &placement_list,
            ));
        })),
        "replace-whole-path" => Some(each_rewrite(request, |input| {
            return json(replace_whole_path(
                text(input, "text"),
                text(input, "from"),
                text(input, "to"),
            ));
        })),
        _ => None,
    };
}

// Read one optional rewrite list from a fixture input.
fn optional_rewrites(
    input: &Value,
    key: &str,
) -> Option<Vec<git_policy_cli_container_tests::source_move_path_types::PathRewrite>> {
    return input.get(key).map(|value| return parse::rewrites_of(value));
}

// Run one rewrite-text fixture input.
fn rewrite_text_case(input: &Value) -> String {
    let placement_list = placements(&input["placements"]);
    let paths = parse::rewrites_of(&input["paths"]);
    let reexports = optional_rewrites(input, "reexports");
    let super_rewrites = optional_rewrites(input, "superRewrites");
    let path_attributes = optional_rewrites(input, "pathAttributes");
    let braced_uses = optional_rewrites(input, "bracedUses");
    let declared_pairs = optional_rewrites(input, "declaredPairs");
    let includes: Option<Vec<(String, String)>> = input
        .get("includes")
        .map(|value| return parse::pairs_of(value));
    return rewrite_text(&RewriteTextInput {
        text: text(input, "text"),
        folder: text(input, "folder"),
        source_folder: input.get("sourceFolder").and_then(Value::as_str),
        placements: &placement_list,
        paths: &paths,
        reexports: reexports.as_deref(),
        super_rewrites: super_rewrites.as_deref(),
        path_attributes: path_attributes.as_deref(),
        includes: includes.as_deref(),
        braced_uses: braced_uses.as_deref(),
        declared_pairs: declared_pairs.as_deref(),
        bare_folder: flag(input, "bareFolder"),
        the_folder_goes: input.get("theFolderGoes").and_then(Value::as_bool),
        names_every_target_folder: input.get("namesEveryTargetFolder").and_then(Value::as_bool),
    });
}

// Run the pure path helper comparison.
fn path_spelling_helpers(request: &Value) -> Value {
    let mut escapes: Vec<Value> = Vec::new();
    for item in request["escapes"].as_array().expect("escapes is a list") {
        escapes.push(Value::String(escape_for_reg_exp(
            item.as_str().expect("escape is a string"),
        )));
    }
    let placement_list = placements(&request["placements"]);
    let mut module_paths: Vec<Value> = Vec::new();
    let mut folder_paths: Vec<Value> = Vec::new();
    for placement in &placement_list {
        module_paths.push(Value::String(module_path_of(placement)));
        folder_paths.push(Value::String(folder_path_of_placement(placement)));
    }
    return success_outcome(object_of(vec![
        ("escapes", Value::Array(escapes)),
        ("modulePaths", Value::Array(module_paths)),
        ("folderPaths", Value::Array(folder_paths)),
    ]));
}

// Run the braced use rewrites, turning each refusal into its outcome record.
fn braced_uses(request: &Value) -> Value {
    let inputs: &Vec<Value> = request["inputs"].as_array().expect("inputs is a list");
    let mut results: Vec<Value> = Vec::new();
    for input in inputs {
        let placement_list = placements(&input["placements"]);
        let answer = braced_use_rewrites_of(
            text(input, "text"),
            text(input, "source"),
            text(input, "oldFolder"),
            &placement_list,
            flag(input, "theFolderGoes"),
        );
        match answer {
            Ok(rewrites) => results.push(success_outcome(json(rewrites))),
            Err(refusal) => {
                results.push(error_outcome(refusal.name(), &refusal.to_string()));
            }
        }
    }
    return success_outcome(Value::Array(results));
}

// Run the path-attribute rewrites over the disposable crate root.
fn path_attribute_rewrites(
    request: &Value,
    dir: &Path,
) -> Value {
    let inputs: &Vec<Value> = request["inputs"].as_array().expect("inputs is a list");
    let mut results: Vec<Value> = Vec::new();
    for input in inputs {
        let placement_list = placements(&input["placements"]);
        let with_root: bool = input
            .get("withCrateRoot")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let text_value: &str = input.get("text").and_then(Value::as_str).unwrap_or("");
        let source_root: &str = input
            .get("sourceRoot")
            .and_then(Value::as_str)
            .unwrap_or("");
        let rewrites = path_attribute_rewrites_of(&PathAttributeRewritesInput {
            source: text(input, "source"),
            placements: &placement_list,
            text: text_value,
            crate_root: if with_root { Some(dir) } else { None },
            source_root,
        })
        .expect("path attribute rewrite reads its tree");
        results.push(json(rewrites));
    }
    return success_outcome(Value::Array(results));
}

// Run the declared path-attribute module pairs over the disposable crate root.
fn declared_pairs(
    request: &Value,
    dir: &Path,
) -> Value {
    let answer = parse::placement_answer_of(&request["answer"]);
    let placement_list = placements(&request["placements"]);
    let pairs = declared_pairs_of_the_placed_files(
        dir,
        &answer,
        &placement_list,
        text(request, "sourceRoot"),
    )
    .expect("declared pairs read the source tree");
    return success_outcome(json(pairs));
}

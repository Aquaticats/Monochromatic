//! What:
//!  Dispatch the graph,
//!  reconciliation and planning allow-list fixture requests to the Rust port.
//! Why:
//!  These operations read the disposable fixture folder or build folder graphs,
//!  and keeping them beside the simple dispatch keeps each replay file small.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // switch (request.operation) { case 'postMoveFolderGraph': ... case 'planAllowList': ... }
//! ```

/// Import paths for disposable fixture roots.
use std::path::Path;
/// Import JSON values for requests and outcomes.
use serde_json::Value;
/// Import the ordered collections.
use git_policy_cli_container_tests::source_move_allow_collections::{
    OrderedStringMap,
    OrderedStringSet,
};
/// Import the allow-list graph functions.
use git_policy_cli_container_tests::source_move_allow_graph::{
    count_by_first_word,
    first_of_each,
    link_paths_now,
    post_move_folder_graph,
    reaches_back,
    report_added_lines,
};
/// Import the folder readers.
use git_policy_cli_container_tests::source_move_allow_folders::{
    shelves_of_the_move,
    source_folders_inside,
    target_uses_folder,
};
/// Import the model records.
use git_policy_cli_container_tests::source_move_allow_model::{
    PostMoveFolderGraph,
    ReconcileUseLinesInput,
    RefuseLinesInput,
};
/// Import planning and reconciliation.
use git_policy_cli_container_tests::source_move_allow_plan::plan_allow_list;
use git_policy_cli_container_tests::source_move_allow_reconcile::{
    reconcile_use_lines,
    refuse_lines_naming_a_folder_the_move_took_away,
};
/// Import the path sorter and refusal type.
use git_policy_cli_container_tests::source_move_allow_refusal::SourceFolderMoveRefusalError;
use git_policy_cli_container_tests::source_move_allow_text::sort_code_units;

use super::common::{
    json_of,
    object_of,
    ordered_entries_json,
    refusal_outcome,
    string_array,
    success_outcome,
};
use super::parse::{
    added_lines,
    map,
    placements,
    plan_input,
    post_graph_input,
    reconcile_graph,
    required_set,
    set,
    strings,
    text,
};

/// Convert an ordered graph map from `[key, [values]]` entries to JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...edges].map(([from, targets]) => [from, [...targets]]);
/// ```
fn graph_edges_json(
    edges: &OrderedStringMap<OrderedStringSet>,
) -> Value {
    let mut entries: Vec<Value> = Vec::new();
    for (from, targets) in edges.iter() {
        let names: Vec<String> = targets.iter().cloned().collect();
        entries.push(Value::Array(vec![
            Value::String(from.clone()),
            string_array(&names),
        ]));
    }
    return Value::Array(entries);
}

/// Encode the post-move graph in the captured map-entry shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { folderOfFile: [...map], edges: [...], userOf: [...], movedOf: [...] };
/// ```
fn graph_outcome(graph: &PostMoveFolderGraph) -> Value {
    return object_of(vec![
        ("folderOfFile", ordered_entries_json(&graph.folder_of_file)),
        ("edges", graph_edges_json(&graph.edges)),
        ("userOf", ordered_entries_json(&graph.user_of)),
        ("movedOf", ordered_entries_json(&graph.moved_of)),
    ]);
}

/// Run one captured graph,
/// reconciliation or planning request when its operation matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (operation === 'postMoveFolderGraph') ...
/// ```
pub fn outcome_io(
    operation: &str,
    request: &Value,
    root: &Path,
) -> Option<Value> {
    match operation {
        "targetUsesFolder" => {
            let found: bool = target_uses_folder(
                &placements(request.get("placements")),
                &map(request.get("newSourceText")),
                &text(request, "target"),
                &text(request, "folder"),
                &map(request.get("folderPaths")),
                &text(request, "sourceRoot"),
            );
            return Some(success_outcome(Value::Bool(found)));
        }
        "shelvesOfTheMove" => {
            let found: Vec<String> = shelves_of_the_move(
                &placements(request.get("placements")),
                &map(request.get("folderPaths")),
            );
            return Some(success_outcome(string_array(&found)));
        }
        "sourceFoldersInside" => {
            return Some(match source_folders_inside(root, &text(request, "folder")) {
                Ok(names) => {
                    let mut values: Vec<String> = names.iter().cloned().collect();
                    sort_code_units(&mut values);
                    success_outcome(string_array(&values))
                }
                Err(error) => refusal_outcome(&SourceFolderMoveRefusalError::new(
                    error.to_string(),
                )),
            });
        }
        "postMoveFolderGraph" => {
            let graph = post_move_folder_graph(&post_graph_input(request));
            return Some(success_outcome(graph_outcome(&graph)));
        }
        "reachesBack" => {
            let mut edges: OrderedStringMap<OrderedStringSet> =
                OrderedStringMap::new();
            if let Some(entries) = request.get("edges").and_then(Value::as_array) {
                for entry in entries {
                    let pair = entry.as_array().expect("edge entry is an array");
                    let from: String = pair[0]
                        .as_str()
                        .expect("edge key is a string")
                        .to_string();
                    edges.insert(from, set(pair.get(1)));
                }
            }
            let found: bool = reaches_back(
                &edges,
                &text(request, "from"),
                &text(request, "to"),
            );
            return Some(success_outcome(Value::Bool(found)));
        }
        "linkPathsNow" => {
            return Some(match link_paths_now(root) {
                Ok(found) => success_outcome(string_array(&found)),
                Err(error) => refusal_outcome(&SourceFolderMoveRefusalError::new(
                    error.to_string(),
                )),
            });
        }
        "firstOfEach" => {
            let values: Vec<String> = strings(request.get("values"));
            return Some(success_outcome(string_array(&first_of_each(&values))));
        }
        "reportAddedLines" => {
            let reported = report_added_lines(
                &added_lines(request.get("added")),
                &required_set(request.get("held")),
                &required_set(request.get("stood")),
            );
            return Some(success_outcome(json_of(reported)));
        }
        "countByFirstWord" => {
            let lines: Vec<String> = strings(request.get("lines"));
            return Some(success_outcome(json_of(count_by_first_word(&lines))));
        }
        "refuseLinesNamingAFolderTheMoveTookAway" => {
            let input = RefuseLinesInput {
                lines: strings(request.get("lines")),
                stood_on: map(request.get("stoodOn")),
                placements: placements(request.get("placements")),
                removed: strings(request.get("removed")),
                old_source_text: map(request.get("oldSourceText")),
                old_path: text(request, "oldPath"),
                level_take: request["levelTake"]
                    .as_bool()
                    .expect("levelTake is a boolean"),
                source_root: text(request, "sourceRoot"),
            };
            return Some(
                match refuse_lines_naming_a_folder_the_move_took_away(&input) {
                    Ok(()) => success_outcome(object_of(vec![(
                        "refused",
                        Value::Bool(false),
                    )])),
                    Err(error) => refusal_outcome(&error),
                },
            );
        }
        "reconcileUseLines" => {
            let input = ReconcileUseLinesInput {
                lines: strings(request.get("lines")),
                graph: reconcile_graph(&request["graph"]),
                target_paths: required_set(request.get("targetPaths")),
                link_paths: required_set(request.get("linkPaths")),
            };
            return Some(success_outcome(json_of(reconcile_use_lines(&input))));
        }
        "planAllowList" => {
            let mut input = plan_input(request);
            input.crate_root = root.to_string_lossy().into_owned();
            return Some(match plan_allow_list(&input) {
                Ok(planned) => success_outcome(json_of(planned)),
                Err(error) => refusal_outcome(&error),
            });
        }
        _ => return None,
    }
}

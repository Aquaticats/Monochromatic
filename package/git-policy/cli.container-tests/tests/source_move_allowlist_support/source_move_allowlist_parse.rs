//! What:
//!  Parse the captured JSON requests into the allow-list port's narrow input records.
//! Why:
//!  The reference corpus encodes TypeScript maps and sets as ordered pairs and arrays,
//!  and the fixture replay builds the Rust inputs from that same encoding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(text) then new Map(pairs), new Set(values)
//! ```

/// Import JSON values for fixture parsing.
use serde_json::Value;
/// Import the ordered collections.
use git_policy_cli_container_tests::source_move_allow_collections::{
    OrderedStringMap,
    OrderedStringSet,
};
/// Import the allow-list input records.
use git_policy_cli_container_tests::source_move_allow_model::{
    AddedAllowLine,
    AllowFilePlacement,
    AllowLineOptions,
    AllowLineProof,
    AllowSplitIndex,
    MovedPath,
    PlanAllowListInput,
    PostMoveFolderGraphInput,
    ReconcileGraph,
};
/// Import the group record types.
use git_policy_cli_container_tests::source_placement_group_record::{
    Library,
    Shelf,
    ShelfKind,
    TargetRow,
    TheGroupOfEachTargetFolder,
};
/// Import sorted maps for group records.
use std::collections::BTreeMap;

/// Read a required string field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string;
/// ```
pub fn text(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .expect("fixture field is a string")
        .to_string();
}

/// Read an optional string array field,
/// defaulting to empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (value[key] as string[] | undefined) ?? [];
/// ```
pub fn strings(value: Option<&Value>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        found.push(entry.as_str().expect("fixture word is a string").to_string());
    }
    return found;
}

/// Read an ordered `[key, value]` map field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(value[key]);
/// ```
pub fn map(value: Option<&Value>) -> OrderedStringMap<String> {
    let mut found: OrderedStringMap<String> = OrderedStringMap::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        let pair = entry.as_array().expect("map entry is an array");
        let key: String = pair[0]
            .as_str()
            .expect("map key is a string")
            .to_string();
        let item: String = pair[1]
            .as_str()
            .expect("map value is a string")
            .to_string();
        found.insert(key, item);
    }
    return found;
}

/// Read a string array as an ordered set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(value[key]);
/// ```
pub fn set(value: Option<&Value>) -> OrderedStringSet {
    let mut found: OrderedStringSet = OrderedStringSet::new();
    for item in strings(value) {
        found.insert(item);
    }
    return found;
}

/// Read one placement list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.placements as AllowFilePlacement[];
/// ```
pub fn placements(value: Option<&Value>) -> Vec<AllowFilePlacement> {
    let mut found: Vec<AllowFilePlacement> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        found.push(AllowFilePlacement {
            source: text(entry, "source"),
            module: text(entry, "module"),
            target: text(entry, "target"),
            target_module: text(entry, "targetModule"),
            target_folder: text(entry, "targetFolder"),
            module_path: text(entry, "modulePath"),
        });
    }
    return found;
}

/// Read one split-index list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.splitIndexes as AllowSplitIndex[];
/// ```
pub fn split_indexes(value: Option<&Value>) -> Vec<AllowSplitIndex> {
    let mut found: Vec<AllowSplitIndex> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        found.push(AllowSplitIndex {
            source: text(entry, "source"),
            target_folder: text(entry, "targetFolder"),
            target: text(entry, "target"),
            module_path: text(entry, "modulePath"),
            reexported_names: strings(entry.get("reexportedNames")),
        });
    }
    return found;
}

/// Read one moved-link list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.links as MovedPath[];
/// ```
pub fn links(value: Option<&Value>) -> Vec<MovedPath> {
    let mut found: Vec<MovedPath> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        found.push(MovedPath {
            from: text(entry, "from"),
            to: text(entry, "to"),
        });
    }
    return found;
}

/// Read one added-line list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as AddedAllowLine[];
/// ```
pub fn added_lines(value: Option<&Value>) -> Vec<AddedAllowLine> {
    let mut found: Vec<AddedAllowLine> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        found.push(AddedAllowLine {
            line: text(entry, "line"),
            used_by: strings(entry.get("usedBy")),
            stood_before: strings(entry.get("stoodBefore")),
        });
    }
    return found;
}

/// Read one proof list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.proofs as AllowLineProof[];
/// ```
pub fn proofs(value: Option<&Value>) -> Vec<AllowLineProof> {
    let mut found: Vec<AllowLineProof> = Vec::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        found.push(AllowLineProof {
            used_by: strings(entry.get("usedBy")),
            stood_before: strings(entry.get("stoodBefore")),
        });
    }
    return found;
}

/// Read the group record fixture into the placement record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { shelves: new Map(...), libraries: new Map(...), rows: new Map(...) };
/// ```
pub fn group(value: &Value) -> TheGroupOfEachTargetFolder {
    let mut shelves: BTreeMap<String, Shelf> = BTreeMap::new();
    if let Some(object) = value.get("shelves").and_then(Value::as_object) {
        for (name, entry) in object {
            let kind: ShelfKind = match entry["kind"].as_str() {
                Some("group") => ShelfKind::Group,
                _ => ShelfKind::Entry,
            };
            shelves.insert(
                name.clone(),
                Shelf {
                    kind,
                    purpose: text(entry, "purpose"),
                    children: strings(entry.get("children")),
                },
            );
        }
    }
    let mut libraries: BTreeMap<String, Library> = BTreeMap::new();
    if let Some(object) = value.get("libraries").and_then(Value::as_object) {
        for (name, entry) in object {
            libraries.insert(
                name.clone(),
                Library {
                    spelled_as: text(entry, "spelled_as"),
                    stands: text(entry, "stands"),
                    holds_target_folders: entry["holds_target_folders"]
                        .as_bool()
                        .expect("library holds_target_folders is a boolean"),
                },
            );
        }
    }
    let mut rows: BTreeMap<String, TargetRow> = BTreeMap::new();
    if let Some(object) = value.get("target_folders").and_then(Value::as_object) {
        for (name, entry) in object {
            rows.insert(
                name.clone(),
                TargetRow {
                    crate_name: text(entry, "crate"),
                    folder: text(entry, "folder"),
                    stands_under: text(entry, "stands_under"),
                    why: text(entry, "why"),
                    what_it_holds: entry
                        .get("what_it_holds")
                        .and_then(Value::as_str)
                        .map(|sentence| return sentence.to_string()),
                },
            );
        }
    }
    return TheGroupOfEachTargetFolder {
        shelves,
        libraries,
        rows,
    };
}

/// Read one shared allow-line options request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as AllowLineOptions;
/// ```
pub fn allow_options(value: &Value) -> AllowLineOptions {
    return AllowLineOptions {
        line: text(value, "line"),
        old_folder: text(value, "oldFolder"),
        source_folder: text(value, "sourceFolder"),
        placements: placements(value.get("placements")),
        links: links(value.get("links")),
        old_source_text: map(value.get("oldSourceText")),
        new_source_text: map(value.get("newSourceText")),
        folder_paths: map(value.get("folderPaths")),
        module_paths: map(value.get("modulePaths")),
        crate_root: text(value, "crateRoot"),
        source_root: text(value, "sourceRoot"),
        group: group(&value["group"]),
        split_indexes: split_indexes(value.get("splitIndexes")),
        level_take: value["levelTake"]
            .as_bool()
            .expect("levelTake is a boolean"),
    };
}

/// Read the post-move graph input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as PostMoveFolderGraphInput;
/// ```
pub fn post_graph_input(value: &Value) -> PostMoveFolderGraphInput {
    return PostMoveFolderGraphInput {
        placements: placements(value.get("placements")),
        new_source_text: map(value.get("newSourceText")),
        level_take: value["levelTake"]
            .as_bool()
            .expect("levelTake is a boolean"),
        source_root: text(value, "sourceRoot"),
        unlinked: set(value.get("unlinked")),
    };
}

/// Read an ordered graph map from entry arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(value);
/// ```
fn graph_edges(value: Option<&Value>) -> OrderedStringMap<OrderedStringSet> {
    let mut found: OrderedStringMap<OrderedStringSet> = OrderedStringMap::new();
    let entries = match value.and_then(Value::as_array) {
        Some(list) => list,
        None => return found,
    };
    for entry in entries {
        let pair = entry.as_array().expect("edge entry is an array");
        let from: String = pair[0]
            .as_str()
            .expect("edge key is a string")
            .to_string();
        found.insert(from, set(pair.get(1)));
    }
    return found;
}

/// Read the reconciliation graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.graph as ReconcileGraph;
/// ```
pub fn reconcile_graph(value: &Value) -> ReconcileGraph {
    return ReconcileGraph {
        edges: graph_edges(value.get("edges")),
        user_of: map(value.get("userOf")),
        moved_of: map(value.get("movedOf")),
    };
}

/// Read the plan allow-list input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as PlanAllowListInput;
/// ```
pub fn plan_input(value: &Value) -> PlanAllowListInput {
    let crate_root: String = match value.get("crateRoot").and_then(Value::as_str) {
        Some(found) => found.to_string(),
        None => String::new(),
    };
    return PlanAllowListInput {
        crate_root,
        old_folder: text(value, "oldFolder"),
        source_folder: text(value, "sourceFolder"),
        placements: placements(value.get("placements")),
        links: links(value.get("links")),
        removed: strings(value.get("removed")),
        old_source_text: map(value.get("oldSourceText")),
        new_source_text: map(value.get("newSourceText")),
        folder_paths: map(value.get("folderPaths")),
        module_paths: map(value.get("modulePaths")),
        level_take: value["levelTake"]
            .as_bool()
            .expect("levelTake is a boolean"),
        source_root: text(value, "sourceRoot"),
        group: group(&value["group"]),
        split_indexes: split_indexes(value.get("splitIndexes")),
    };
}

/// Read one ordered string set from a request field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(value[key]);
/// ```
pub fn required_set(value: Option<&Value>) -> OrderedStringSet {
    return set(value);
}

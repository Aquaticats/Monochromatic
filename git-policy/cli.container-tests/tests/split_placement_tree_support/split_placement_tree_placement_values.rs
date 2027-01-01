//! What:
//!  JSON value builders for the split placement tree captured outcomes.
//! Why:
//!  Every captured case compares the exact tree facts,
//!  folder file lists,
//!  placement data and mover reading by their public record fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! outcomeValue(data); outcomeValue(tree); outcomeValue(files);
//! ```

/// Import the destination row record.
use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow as SplitRow;
/// Import the mover row and source file records.
use git_policy_cli_container_tests::source_placement::{
    PlacementRow as MoverRow,
    SourceFile,
};
/// Import the group record and shelf kind.
use git_policy_cli_container_tests::source_placement_group_record::{
    ShelfKind,
    TheGroupOfEachTargetFolder,
};
/// Import the folder file lists record.
use git_policy_cli_container_tests::split_placement_tree::FilesOfEachFolder;
/// Import the placement tree and data records.
use git_policy_cli_container_tests::split_placement_tree::{
    PlacementDataWithTheFacts,
    PlacementTree,
    TheMoversReading,
};
/// Import JSON maps and values.
use serde_json::{
    Map,
    Value,
};
/// Import ordered collections for map iteration.
use std::collections::BTreeMap;

use super::split_placement_tree_normalization::object_of;

// A JSON object from ordered string values.
fn string_map_value(map: &BTreeMap<String, String>) -> Value {
    let mut out: Map<String, Value> = Map::new();
    for (key, value) in map {
        let _ = out.insert(key.clone(), Value::String(value.clone()));
    }
    return Value::Object(out);
}

// A JSON array from a string list.
fn strings_value(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

// A JSON object from ordered string lists.
fn string_lists_value(map: &BTreeMap<String, Vec<String>>) -> Value {
    let mut out: Map<String, Value> = Map::new();
    for (key, items) in map {
        let _ = out.insert(key.clone(), strings_value(items.as_slice()));
    }
    return Value::Object(out);
}

// One planning or decided row as the corpus writes it.
fn split_row_value(row: &SplitRow) -> Value {
    return object_of(vec![
        ("crate", Value::String(row.crate_name.clone())),
        ("folder", Value::String(row.folder.clone())),
        ("file", Value::String(row.file.clone())),
    ]);
}

// One mover row as the corpus writes it.
fn mover_row_value(row: &MoverRow) -> Value {
    return object_of(vec![
        ("crate", Value::String(row.crate_name.clone())),
        ("folder", Value::String(row.folder.clone())),
        ("file", Value::String(row.file.clone())),
    ]);
}

// One source file as the mover's rule reads it.
fn source_file_value(file: &SourceFile) -> Value {
    return object_of(vec![
        ("path", Value::String(file.path.clone())),
        ("module", Value::String(file.module.clone())),
        ("text", Value::String(file.text.clone())),
        ("sidecar", Value::Bool(file.sidecar)),
        ("testTarget", Value::Bool(file.test_target)),
        ("declaredBy", strings_value(file.declared_by.as_slice())),
    ]);
}

// One folder file map as arrays of source file records.
fn folder_files_value(map: &BTreeMap<String, Vec<SourceFile>>) -> Value {
    let mut out: Map<String, Value> = Map::new();
    for (folder, files) in map {
        let _ = out.insert(
            folder.clone(),
            Value::Array(files.iter().map(source_file_value).collect()),
        );
    }
    return Value::Object(out);
}

/// What:
///  Serialize the tree facts into the captured JSON shape.
/// Why:
///  Captured placement data carries the tree facts beside the plan's rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcomeValue(tree);
/// ```
pub(super) fn tree_value(tree: &PlacementTree) -> Value {
    // The subject declarations keyed by their path under `src`.
    let mut subjects: Map<String, Value> = Map::new();
    for (under, declaration) in &tree.subjects {
        let mut fields: Vec<(&str, Value)> = vec![(
            "declaringFile",
            Value::String(declaration.declaring_file.clone()),
        )];
        if let Some(module) = &declaration.module {
            fields.push(("module", Value::String(module.clone())));
        }
        let _ = subjects.insert(under.clone(), object_of(fields));
    }
    // The source walk record as its arrays and ordered text map.
    let sources_value: Value = object_of(vec![
        ("files", strings_value(tree.sources.files.as_slice())),
        ("sources", strings_value(tree.sources.sources.as_slice())),
        ("texts", string_map_value(&tree.sources.texts)),
    ]);
    return object_of(vec![
        ("standing", string_lists_value(&tree.standing)),
        ("subjects", Value::Object(subjects)),
        (
            "paths",
            strings_value(
                tree.paths
                    .iter()
                    .cloned()
                    .collect::<Vec<String>>()
                    .as_slice(),
            ),
        ),
        ("sources", sources_value),
        (
            "sourceRoot",
            Value::String(tree.source_root.to_string_lossy().into_owned()),
        ),
        ("declarers", string_lists_value(&tree.declarers)),
    ]);
}

/// What:
///  Serialize each folder's own and below files into the captured JSON shape.
/// Why:
///  The pure folder-file cases compare both file lists field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcomeValue(files);
/// ```
pub(super) fn files_value(files: &FilesOfEachFolder) -> Value {
    return object_of(vec![
        ("own", folder_files_value(&files.own)),
        ("below", folder_files_value(&files.below)),
    ]);
}

// Serialize the group record the mover reading carries.
fn group_value(group: &TheGroupOfEachTargetFolder) -> Value {
    let mut shelves: Map<String, Value> = Map::new();
    for (name, shelf) in &group.shelves {
        let kind: &str = match shelf.kind {
            ShelfKind::Group => "group",
            ShelfKind::Entry => "entry",
        };
        let _ = shelves.insert(
            name.clone(),
            object_of(vec![
                ("kind", Value::String(kind.to_string())),
                ("purpose", Value::String(shelf.purpose.clone())),
                ("children", strings_value(shelf.children.as_slice())),
            ]),
        );
    }
    let mut libraries: Map<String, Value> = Map::new();
    for (name, library) in &group.libraries {
        let _ = libraries.insert(
            name.clone(),
            object_of(vec![
                ("spelled_as", Value::String(library.spelled_as.clone())),
                ("stands", Value::String(library.stands.clone())),
                (
                    "holds_target_folders",
                    Value::Bool(library.holds_target_folders),
                ),
            ]),
        );
    }
    let mut rows: Map<String, Value> = Map::new();
    for (key, row) in &group.rows {
        let mut fields: Vec<(&str, Value)> = vec![
            ("crate", Value::String(row.crate_name.clone())),
            ("folder", Value::String(row.folder.clone())),
            ("stands_under", Value::String(row.stands_under.clone())),
            ("why", Value::String(row.why.clone())),
        ];
        if let Some(sentence) = &row.what_it_holds {
            fields.push(("what_it_holds", Value::String(sentence.clone())));
        }
        let _ = rows.insert(key.clone(), object_of(fields));
    }
    return object_of(vec![
        ("shelves", Value::Object(shelves)),
        ("libraries", Value::Object(libraries)),
        ("rows", Value::Object(rows)),
    ]);
}

/// What:
///  Serialize the mover's own reading into the captured JSON shape.
/// Why:
///  The mover reading is one optional part of the placement data record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcomeValue(mover);
/// ```
pub(super) fn mover_value(mover: &TheMoversReading) -> Value {
    let data = &mover.data;
    // Each folder's folder placement targets.
    let mut folder_placement: Map<String, Value> = Map::new();
    for (folder, targets) in &data.folder_placement {
        let entries: Vec<Value> = targets
            .iter()
            .map(|target| {
                return object_of(vec![
                    ("target", Value::String(target.target.clone())),
                    (
                        "files",
                        Value::Number(serde_json::Number::from(target.files)),
                    ),
                ]);
            })
            .collect();
        let _ = folder_placement.insert(folder.clone(), Value::Array(entries));
    }
    // Each planning row by its module key.
    let mut placements: Map<String, Value> = Map::new();
    for (key, row) in &data.placements {
        let _ = placements.insert(key.clone(), mover_row_value(row));
    }
    // Each decided row by its path key.
    let mut decided: Map<String, Value> = Map::new();
    for (key, row) in &mover.decided {
        let _ = decided.insert(key.clone(), mover_row_value(row));
    }
    // The data record as the mover holds it.
    let data_value: Value = object_of(vec![
        ("placements", Value::Object(placements)),
        ("folderPlacement", Value::Object(folder_placement)),
        (
            "newTargetFolders",
            string_map_value(&data.new_target_folders),
        ),
        (
            "rowsWhoseFileIsGone",
            strings_value(data.rows_whose_file_is_gone.as_slice()),
        ),
        ("itemPlacements", string_map_value(&data.item_placements)),
    ]);
    let mut fields: Vec<(&str, Value)> = vec![
        ("programCrate", Value::String(mover.program_crate.clone())),
        ("sourceFolder", Value::String(mover.source_folder.clone())),
        ("data", data_value),
        ("decided", Value::Object(decided)),
    ];
    if let Some(group) = &mover.group {
        fields.push(("group", group_value(group)));
    }
    return object_of(fields);
}

/// What:
///  Serialize the placement data with facts into the captured JSON shape.
/// Why:
///  Every tree case compares the maps,
///  problems,
///  tree facts and mover reading field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcomeValue(data, standingRows);
/// ```
pub(super) fn data_value(
    data: &PlacementDataWithTheFacts,
    standing_rows: &[SplitRow],
) -> Value {
    // Each planning row by its module key.
    let mut placements: Map<String, Value> = Map::new();
    for (key, row) in &data.placements {
        let _ = placements.insert(key.clone(), split_row_value(row));
    }
    // Each source folder's target strings.
    let mut folder_targets: Map<String, Value> = Map::new();
    for (folder, targets) in &data.folder_targets {
        let _ = folder_targets.insert(folder.clone(), strings_value(targets.as_slice()));
    }
    // Each decided row by its path key.
    let mut decided: Map<String, Value> = Map::new();
    for (key, row) in &data.decided {
        let _ = decided.insert(key.clone(), split_row_value(row));
    }
    let mut fields: Vec<(&str, Value)> = vec![
        ("placements", Value::Object(placements)),
        ("folderTargets", Value::Object(folder_targets)),
        ("decided", Value::Object(decided)),
    ];
    if let Some(targets) = &data.test_targets {
        fields.push((
            "testTargets",
            strings_value(targets.iter().cloned().collect::<Vec<String>>().as_slice()),
        ));
    }
    fields.push(("lifted", strings_value(data.lifted.as_slice())));
    fields.push(("folded", strings_value(data.folded.as_slice())));
    if let Some(stands) = &data.stands {
        // Each standing row the case asks about.
        let standings: Vec<Value> = standing_rows
            .iter()
            .map(|row| {
                let standing = stands.standing_of(row);
                let mut standing_fields: Vec<(&str, Value)> =
                    vec![("folder", Value::String(standing.folder.clone()))];
                if let Some(missing) = &standing.missing {
                    standing_fields.push(("missing", Value::String(missing.clone())));
                }
                return object_of(standing_fields);
            })
            .collect();
        let mut spelled: Map<String, Value> = Map::new();
        for (folder, crate_name) in stands.crate_of_spelled_folder() {
            let _ = spelled.insert(folder.clone(), Value::String(crate_name.clone()));
        }
        fields.push((
            "stands",
            object_of(vec![
                ("rows", Value::Number(serde_json::Number::from(stands.rows))),
                ("crateOfSpelledFolder", Value::Object(spelled)),
                ("standings", Value::Array(standings)),
            ]),
        ));
    }
    if let Some(problem) = &data.stands_problem {
        fields.push(("standsProblem", Value::String(problem.clone())));
    }
    if let Some(problem) = &data.lifted_libraries_problem {
        fields.push(("liftedLibrariesProblem", Value::String(problem.clone())));
    }
    if let Some(tree) = &data.tree {
        fields.push(("tree", tree_value(tree)));
    }
    if let Some(mover) = &data.mover {
        fields.push(("mover", mover_value(mover)));
    }
    if let Some(problem) = &data.mover_problem {
        fields.push(("moverProblem", Value::String(problem.clone())));
    }
    return object_of(fields);
}

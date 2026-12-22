//! Mover reading outcome serialization for the split source path fixture cases.

use super::error_outcome;
use super::object_of;
use super::success_outcome;
use git_policy_cli_container_tests::source_placement_group_record::ShelfKind;
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use git_policy_cli_container_tests::split_rust_source_paths::TheMoversReading;
use git_policy_cli_container_tests::split_rust_source_paths::the_movers_reading_of;
use serde_json::Map;
use serde_json::Value;
use std::path::Path;

// Serialize the group record into the captured JSON shape.
fn group_record_value(group: &TheGroupOfEachTargetFolder) -> Value {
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
                (
                    "children",
                    Value::Array(
                        shelf
                            .children
                            .iter()
                            .map(|child| return Value::String(child.clone()))
                            .collect(),
                    ),
                ),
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

// Serialize the mover's reading into the captured JSON shape.
fn mover_value(mover: &TheMoversReading) -> Value {
    let data: Value = serde_json::to_value(&mover.data).expect("mover data serializes");
    let decided: Value = serde_json::to_value(&mover.decided).expect("decided rows serialize");
    let group: Value = match &mover.group {
        Some(record) => group_record_value(record),
        None => Value::Null,
    };
    return object_of(vec![
        ("programCrate", Value::String(mover.program_crate.clone())),
        ("sourceFolder", Value::String(mover.source_folder.clone())),
        ("data", data),
        ("decided", decided),
        ("group", group),
    ]);
}

// Run the mover reading request and return its unnormalized outcome.
pub(super) fn movers_reading_outcome(
    child: &Value,
    root: &Path,
) -> Value {
    let crate_root = root.join(child["crateRoot"].as_str().expect("crateRoot is text"));
    let data_path = root.join(child["dataPath"].as_str().expect("dataPath is text"));
    let decided_path = root.join(
        child["decidedPath"]
            .as_str()
            .expect("decidedPath is text"),
    );
    let group_path = root.join(child["groupPath"].as_str().expect("groupPath is text"));
    return match the_movers_reading_of(
        crate_root.as_path(),
        data_path.as_path(),
        decided_path.as_path(),
        group_path.as_path(),
    ) {
        Ok(mover) => success_outcome(mover_value(&mover)),
        Err(error) => {
            let message: String = error.message();
            error_outcome(error.name(), message.as_str())
        }
    };
}

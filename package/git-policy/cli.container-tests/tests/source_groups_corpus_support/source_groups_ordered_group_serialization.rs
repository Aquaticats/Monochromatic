//! What:
//!  Serialization of ordered group records and placement lists for corpus tests.
//! Why:
//!  The captured cases record each map as an ordered list of entries,
//!  and the tests compare those arrays in the exact document order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! [...group.shelves.entries()]
//! ```

/// Import the group record.
use git_policy_cli_container_tests::source_groups_group_record::OrderedGroupRecord;
/// Import the placement lists.
use git_policy_cli_container_tests::source_groups_group_row_sources::PlacementLists;
/// Import the shelf kind.
use git_policy_cli_container_tests::source_placement_group_record::ShelfKind;
/// Import JSON values.
use serde_json::Value;

/// Serialize one ordered group record to the captured entry arrays.
pub fn serialize_ordered_group(group: &OrderedGroupRecord) -> Value {
    let mut shelves: Vec<Value> = Vec::new();
    for (name, shelf) in &group.shelves {
        let mut shelf_map = serde_json::Map::new();
        let kind: &str = match shelf.kind {
            ShelfKind::Group => "group",
            ShelfKind::Entry => "entry",
        };
        let _ = shelf_map.insert("kind".to_string(), Value::String(kind.to_string()));
        let _ = shelf_map.insert(
            "purpose".to_string(),
            Value::String(shelf.purpose.clone()),
        );
        let _ = shelf_map.insert(
            "children".to_string(),
            Value::Array(
                shelf
                    .children
                    .iter()
                    .map(|child| return Value::String(child.clone()))
                    .collect(),
            ),
        );
        shelves.push(Value::Array(vec![
            Value::String(name.clone()),
            Value::Object(shelf_map),
        ]));
    }
    let mut libraries: Vec<Value> = Vec::new();
    for (name, library) in &group.libraries {
        let mut library_map = serde_json::Map::new();
        let _ = library_map.insert(
            "spelled_as".to_string(),
            Value::String(library.spelled_as.clone()),
        );
        let _ = library_map.insert(
            "stands".to_string(),
            Value::String(library.stands.clone()),
        );
        let _ = library_map.insert(
            "holds_target_folders".to_string(),
            Value::Bool(library.holds_target_folders),
        );
        libraries.push(Value::Array(vec![
            Value::String(name.clone()),
            Value::Object(library_map),
        ]));
    }
    let mut rows: Vec<Value> = Vec::new();
    for (key, row) in &group.rows {
        let mut row_map = serde_json::Map::new();
        let _ = row_map.insert("crate".to_string(), Value::String(row.crate_name.clone()));
        let _ = row_map.insert("folder".to_string(), Value::String(row.folder.clone()));
        let _ = row_map.insert(
            "stands_under".to_string(),
            Value::String(row.stands_under.clone()),
        );
        let _ = row_map.insert("why".to_string(), Value::String(row.why.clone()));
        if let Some(sentence) = &row.what_it_holds {
            let _ = row_map.insert(
                "what_it_holds".to_string(),
                Value::String(sentence.clone()),
            );
        }
        rows.push(Value::Array(vec![
            Value::String(key.clone()),
            Value::Object(row_map),
        ]));
    }
    let mut out = serde_json::Map::new();
    let _ = out.insert("shelves".to_string(), Value::Array(shelves));
    let _ = out.insert("libraries".to_string(), Value::Array(libraries));
    let _ = out.insert("rows".to_string(), Value::Array(rows));
    return Value::Object(out);
}

/// Serialize one read group record and its placement lists.
pub fn serialize_read(
    group: &OrderedGroupRecord,
    placement: &PlacementLists,
) -> Value {
    let mut placement_map = serde_json::Map::new();
    let _ = placement_map.insert(
        "targets".to_string(),
        Value::Array(
            placement
                .targets
                .iter()
                .map(|one| return Value::String(one.clone()))
                .collect(),
        ),
    );
    let _ = placement_map.insert(
        "folded".to_string(),
        Value::Array(
            placement
                .folded
                .iter()
                .map(|one| return Value::String(one.clone()))
                .collect(),
        ),
    );
    let _ = placement_map.insert(
        "lifted".to_string(),
        Value::Array(
            placement
                .lifted
                .iter()
                .map(|one| return Value::String(one.clone()))
                .collect(),
        ),
    );
    let mut out = serde_json::Map::new();
    let _ = out.insert("theGroup".to_string(), serialize_ordered_group(group));
    let _ = out.insert("placement".to_string(), Value::Object(placement_map));
    return Value::Object(out);
}

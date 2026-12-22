//! What:
//!  JSON-to-record helpers shared by the source-group-map corpus tests.
//! Why:
//!  The captured case files store records as JSON arrays and objects,
//!  and each test builds the Rust record from the same fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const useLine = parseUseLine(value);
//! ```

/// Import the group record and shared types.
use git_policy_cli_container_tests::source_groups_group_record::OrderedGroupRecord;
/// Import the placement lists.
use git_policy_cli_container_tests::source_groups_group_row_sources::PlacementLists;
/// Import the allow-list records.
use git_policy_cli_container_tests::source_groups_folder_rule_line::{
    OwedLine,
    UseLine,
    UseSearch,
};
/// Import the shared shelf,
/// library and row types.
use git_policy_cli_container_tests::source_placement_group_record::{
    Library,
    Shelf,
    ShelfKind,
    TargetRow,
};
/// Import JSON values.
use serde_json::Value;

/// Read one string field of an object.
pub fn text_field(
    value: &Value,
    field: &str,
) -> String {
    return value[field]
        .as_str()
        .unwrap_or_else(|| panic!("field '{field}' is a string"))
        .to_string();
}

/// Read one unsigned number field of an object as `usize`.
pub fn number_field(
    value: &Value,
    field: &str,
) -> usize {
    return usize::try_from(
        value[field]
            .as_u64()
            .unwrap_or_else(|| panic!("field '{field}' is a number")),
    )
    .expect("fixture number fits in usize");
}

/// Read one string array field of an object.
pub fn string_list_field(
    value: &Value,
    field: &str,
) -> Vec<String> {
    let items = value[field]
        .as_array()
        .unwrap_or_else(|| panic!("field '{field}' is a list"));
    let mut out: Vec<String> = Vec::new();
    for item in items {
        out.push(
            item.as_str()
                .unwrap_or_else(|| panic!("field '{field}' holds strings"))
                .to_string(),
        );
    }
    return out;
}

/// Read one `UseLine` from a JSON object.
pub fn parse_use_line(value: &Value) -> UseLine {
    return UseLine {
        line: number_field(value, "line"),
        from: text_field(value, "from"),
        to: text_field(value, "to"),
    };
}

/// Read a list of `UseLine` records from a JSON array.
pub fn parse_use_lines(value: &Value) -> Vec<UseLine> {
    let items = value.as_array().expect("uses are a list");
    let mut out: Vec<UseLine> = Vec::new();
    for item in items {
        out.push(parse_use_line(item));
    }
    return out;
}

/// Read one `OwedLine` from a JSON object.
pub fn parse_owed_line(value: &Value) -> OwedLine {
    return OwedLine {
        line: number_field(value, "line"),
        text: text_field(value, "text"),
        from: text_field(value, "from"),
        to: text_field(value, "to"),
        summary: value["summary"]
            .as_bool()
            .expect("summary is a boolean"),
    };
}

/// Read one `UseSearch` from a JSON object.
pub fn parse_use_search(value: &Value) -> UseSearch {
    let kind: &str = value["kind"].as_str().expect("kind is a string");
    if kind == "found" {
        return UseSearch::Found {
            use_line: parse_use_line(&value["use"]),
        };
    }
    return UseSearch::Absent;
}

/// Read the captured loop-mark entries.
pub fn parse_loop_entries(value: &Value) -> Vec<(String, usize)> {
    let items = match value.as_array() {
        Some(found) => found,
        None => return Vec::new(),
    };
    let mut out: Vec<(String, usize)> = Vec::new();
    for item in items {
        let pair = item.as_array().expect("loop entry is a pair");
        let name: String = pair[0].as_str().expect("loop name is a string").to_string();
        let mark: usize = usize::try_from(
            pair[1].as_u64().expect("loop mark is a number"),
        )
        .expect("loop mark fits in usize");
        out.push((name, mark));
    }
    return out;
}

/// Read the captured loop-line entries.
pub fn parse_loop_lines(value: &Value) -> Vec<(usize, Vec<usize>)> {
    let items = match value.as_array() {
        Some(found) => found,
        None => return Vec::new(),
    };
    let mut out: Vec<(usize, Vec<usize>)> = Vec::new();
    for item in items {
        let pair = item.as_array().expect("loop-line entry is a pair");
        let mark: usize = usize::try_from(
            pair[0].as_u64().expect("loop mark is a number"),
        )
        .expect("loop mark fits in usize");
        let lines_value = pair[1].as_array().expect("loop lines are a list");
        let mut lines: Vec<usize> = Vec::new();
        for line in lines_value {
            lines.push(
                usize::try_from(line.as_u64().expect("line is a number"))
                    .expect("line number fits in usize"),
            );
        }
        out.push((mark, lines));
    }
    return out;
}

/// Read one ordered group record from its captured entry arrays.
pub fn parse_group_entries(value: &Value) -> OrderedGroupRecord {
    let mut group = OrderedGroupRecord::default();
    for item in value["shelves"].as_array().expect("shelves are a list") {
        let pair = item.as_array().expect("shelf entry is a pair");
        let name: String = pair[0].as_str().expect("shelf name is a string").to_string();
        let shelf_value = &pair[1];
        let kind_text: String = text_field(shelf_value, "kind");
        let kind: ShelfKind = if kind_text == "group" {
            ShelfKind::Group
        } else {
            ShelfKind::Entry
        };
        group.shelves.push((
            name,
            Shelf {
                kind,
                purpose: text_field(shelf_value, "purpose"),
                children: string_list_field(shelf_value, "children"),
            },
        ));
    }
    for item in value["libraries"].as_array().expect("libraries are a list") {
        let pair = item.as_array().expect("library entry is a pair");
        let name: String = pair[0]
            .as_str()
            .expect("library name is a string")
            .to_string();
        let library_value = &pair[1];
        group.libraries.push((
            name,
            Library {
                spelled_as: text_field(library_value, "spelled_as"),
                stands: text_field(library_value, "stands"),
                holds_target_folders: library_value["holds_target_folders"]
                    .as_bool()
                    .expect("holds_target_folders is a boolean"),
            },
        ));
    }
    for item in value["rows"].as_array().expect("rows are a list") {
        let pair = item.as_array().expect("row entry is a pair");
        let key: String = pair[0].as_str().expect("row key is a string").to_string();
        let row_value = &pair[1];
        let what_it_holds: Option<String> = row_value
            .get("what_it_holds")
            .and_then(Value::as_str)
            .map(str::to_string);
        group.rows.push((
            key,
            TargetRow {
                crate_name: text_field(row_value, "crate"),
                folder: text_field(row_value, "folder"),
                stands_under: text_field(row_value, "stands_under"),
                why: text_field(row_value, "why"),
                what_it_holds,
            },
        ));
    }
    return group;
}

/// Read the placement lists from their captured object.
pub fn parse_placement(value: &Value) -> PlacementLists {
    return PlacementLists {
        targets: string_list_field(value, "targets"),
        folded: string_list_field(value, "folded"),
        lifted: string_list_field(value, "lifted"),
    };
}

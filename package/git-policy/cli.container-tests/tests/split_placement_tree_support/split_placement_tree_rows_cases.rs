//! What:
//!  Direct controls for the placement row and folder target readers.
//! Why:
//!  The planning data's rows map can be a JSON array,
//!  where JavaScript `Object.entries` names rows by index,
//!  and folder targets accept only an object with a target string.
//!  These branches are tested independently of the mover's planning data reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! rowsIn({ holder: after, name: 'placements' });
//! folderTargetsIn(after);
//! ```

/// Import the ordered JSON parser.
use git_policy_cli_container_tests::crate_loop_json_order::ordered_json_from_str;
/// Import the planning row and folder target readers.
use git_policy_cli_container_tests::split_placement_tree::{
    folder_targets_in,
    placement_rows_in,
};

/// What:
///  A placements map written as a JSON array is read by index,
///  and a malformed row is skipped.
/// Why:
///  The TypeScript reader uses `Object.entries` and `rowOf` on the same array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rowsIn({ holder: after, name: 'placements' });
/// ```
#[test]
fn placement_rows_in_reads_an_array_map_by_index_and_skips_bad_rows() {
    let text = "{\"placements\":[[\"cli\",\"folder_a\",\"file_a\"],42,{\"crate\":\"cli\",\"folder\":\"folder_b\",\"file\":\"file_b\",\"why\":\"ignored\"}]}";
    let holder = ordered_json_from_str(text).expect("test JSON parses");
    let rows = placement_rows_in(&holder, "placements").expect("rows read");
    assert_eq!(rows.len(), 2);
    let first = rows.get("0").expect("the first array row is keyed by index");
    assert_eq!(first.crate_name, "cli");
    assert_eq!(first.folder, "folder_a");
    assert_eq!(first.file, "file_a");
    let second = rows.get("2").expect("the object row is keyed by its index");
    assert_eq!(second.crate_name, "cli");
    assert_eq!(second.folder, "folder_b");
    assert_eq!(second.file, "file_b");
}

/// What:
///  Folder targets keep only an array folder row's object entries with a target
///  string,
///  and skip a scalar folder value.
/// Why:
///  The TypeScript folder target reader filters the rows in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folderTargetsIn(after);
/// ```
#[test]
fn folder_targets_in_skips_non_arrays_and_non_string_targets() {
    let text = "{\"folder_placement\":{\"a_folder\":[{\"target\":\"cli/a\"},{\"target\":42},null,[\"nested\"],\"scalar\"],\"not_array\":\"skip\",\"mixed\":[null,{\"target\":\"cli/mixed\"}]}}";
    let holder = ordered_json_from_str(text).expect("test JSON parses");
    let targets = folder_targets_in(&holder).expect("folder targets read");
    assert_eq!(
        targets.get("a_folder"),
        Some(&vec!["cli/a".to_string()])
    );
    assert!(!targets.contains_key("not_array"));
    assert_eq!(
        targets.get("mixed"),
        Some(&vec!["cli/mixed".to_string()])
    );
}

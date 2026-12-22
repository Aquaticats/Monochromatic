//! What:
//!  Reading the planning data's placement rows and source folder targets into
//!  the ordered maps the placement tree record carries.
//! Why:
//!  The rows reader accepts both the planning row array and a decided row object,
//!  skips a row it cannot read,
//!  and reads folder targets from a tolerant array shape.
//!  Both readers keep JavaScript object entry order while they walk,
//!  and resolve duplicate keys the way `JSON.parse` and `Object.entries` do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rowsIn({ holder: after, name: 'placements' })
//! // folderTargetsIn(after)
//! ```

/// Import the order-preserving JSON tree.
use crate::crate_loop_json_order::OrderedJson;
/// Import the destination row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import JavaScript object entry ordering.
use crate::split_lifted_crate_names_json_object_values::js_entries_of;
/// Import the planning data path constant.
use crate::split_placement_inputs_reading::PLACEMENT_DATA;
/// Import the shared object guard,
/// member lookup and row reader.
use crate::split_placement_inputs_data_shapes::{
    is_an_object,
    member_of,
    row_of,
};
/// Import the placement tree reading refusal.
use crate::split_placement_tree_error::SplitPlacementTreeError;
/// Import the ordered map type for rows and targets.
use std::collections::BTreeMap;

/// What:
///  Read one named map of the planning data into placement rows.
/// Why:
///  A missing or scalar map refuses the reading,
///  while a malformed row is skipped as the TypeScript reader skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = rowsIn({ holder: after, name: 'placements' });
/// ```
pub fn placement_rows_in(
    holder: &OrderedJson,
    name: &str,
) -> Result<BTreeMap<String, PlacementRow>, SplitPlacementTreeError> {
    // The named member, when the holder holds one that is an object or array.
    let member: &OrderedJson = match member_of(holder, name) {
        Some(found) => found,
        None => {
            return Err(SplitPlacementTreeError::shape(format!(
                "{PLACEMENT_DATA} holds no {name} map"
            )));
        }
    };
    // Each row this reading can use, by its own key.
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    for (key, value) in js_entries_of(member) {
        let placed = match row_of(&value) {
            Some(found) => found,
            None => continue,
        };
        let _ = rows.insert(
            key,
            PlacementRow {
                crate_name: placed.crate_name,
                folder: placed.folder,
                file: placed.file,
            },
        );
    }
    return Ok(rows);
}

/// What:
///  Read each source folder's target strings from one `after_the_reformat` object.
/// Why:
///  Only an array entry that is an object with a `target` string contributes a
///  target;
///  other folder values and other rows are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targets = folderTargetsIn(after);
/// ```
pub fn folder_targets_in(
    holder: &OrderedJson
) -> Result<BTreeMap<String, Vec<String>>, SplitPlacementTreeError> {
    // The folder placement member, when the holder holds one that is an object or array.
    let member: &OrderedJson = match member_of(holder, "folder_placement") {
        Some(found) => found,
        None => {
            return Err(SplitPlacementTreeError::shape(format!(
                "{PLACEMENT_DATA} holds no folder_placement map"
            )));
        }
    };
    // The target strings of each source folder.
    let mut targets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (folder, written) in js_entries_of(member) {
        if !matches!(written, OrderedJson::Array(_)) {
            continue;
        }
        // The target strings this folder row names, in written order.
        let mut named: Vec<String> = Vec::new();
        for row in written.items() {
            if !is_an_object(row) {
                continue;
            }
            let members = match row {
                OrderedJson::Object(found) => found,
                _ => continue,
            };
            let target: Option<&OrderedJson> = members
                .iter()
                .rev()
                .find(|(key, _)| return key == "target")
                .map(|(_, value)| return value);
            if let Some(value) = target
                && let Some(text) = value.as_str()
            {
                named.push(text.to_string());
            }
        }
        let _ = targets.insert(folder, named);
    }
    return Ok(targets);
}

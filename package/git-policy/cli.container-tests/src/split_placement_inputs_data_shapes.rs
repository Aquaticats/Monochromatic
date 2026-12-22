//! What:
//!  The shared guards and row reader for the plan's placement data and the
//!  decided row files.
//! Why:
//!  A planning row is an array of three strings and a decided row is an object
//!  whose fourth member says why;
//!  one reading of either shape serves every
//!  round,
//!  so no module carries a copy.
//!  `PlacementRow` is re-exported from the existing source-placement module
//!  and `is_an_object` from the existing group-record module because both are
//!  already exact on the repository's document-ordered JSON tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-data-shapes.ts
//! ```

/// Import the document-ordered JSON tree the readers walk.
/// It is the sibling of `serde_json::Value` here:
/// the tree keeps object member
/// order,
/// which `Value`'s default map sorts instead.
use crate::crate_loop_json_order::OrderedJson;
/// Re-export the existing object guard over the ordered JSON tree.
/// What:
///  Whether a JSON value is a non-null object or array.
/// Why:
///  The group-record port already tests `Object` and `Array` together as
///  TypeScript's `typeof value === 'object' && value !== null`;
/// re-exporting the exact guard avoids a second implementation.
pub use crate::source_groups_group_record::is_a_record_ordered as is_an_object;
/// Re-export the existing typed placement row record.
/// What:
///  Where one file of the crate goes:
/// the crate,
/// target folder and file name.
/// Why:
///  The source-placement port already defines and serializes this exact shape;
///  re-exporting it gives the shared reader one row type instead of a fourth
///  copy.
pub use crate::source_placement::PlacementRow;

/// What:
///  One member of a JSON object or array when the holder has that member and
///  its value is an object or array itself.
/// Why:
///  TypeScript readers ask `memberOf({ holder, name }).member` before reading
///  a nested map;
///  returning `None` for a primitive or missing member keeps the
///  same absence distinction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberOf({ holder, name }): { member?: object } {
///   const held = Object.entries(holder).find(([key]) => key === name);
///   if (held === undefined) return {};
///   return isAnObject(held[1]) ? { member: held[1] } : {};
/// }
/// ```
pub fn member_of<'holder>(
    holder: &'holder OrderedJson,
    name: &str,
) -> Option<&'holder OrderedJson> {
    // Objects expose their named members; the last duplicate wins as it does
    // after JSON.parse collapses duplicate keys to the last value.
    if let OrderedJson::Object(members) = holder {
        for (key, value) in members.iter().rev() {
            if key != name {
                continue;
            }
            if is_an_object(value) {
                return Some(value);
            }
            return None;
        }
        return None;
    }
    // Arrays expose decimal index keys through Object.entries; parse only the
    // canonical spelling so "01" and "+1" do not resolve.
    if let OrderedJson::Array(items) = holder {
        let index: usize = match name.parse::<usize>() {
            Ok(found) => found,
            Err(_) => return None,
        };
        if index.to_string() != name {
            return None;
        }
        // The `?` returns None when the array has no such index.
        let value: &OrderedJson = items.get(index)?;
        if is_an_object(value) {
            return Some(value);
        }
        return None;
    }
    return None;
}

/// What:
///  The text of one named object member,
///  empty when the member is missing or
///  is not a string.
/// Why:
///  A decided row's `folder` and `file` fall back to empty strings while a
///  missing or non-string `crate` makes `row_of` refuse the row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(row, name) {
///   const entry = Object.entries(row).find(([key]) => key === name);
///   if (entry === undefined) return '';
///   return typeof entry[1] === 'string' ? entry[1] : '';
/// }
/// ```
fn text_of(
    row: &OrderedJson,
    name: &str,
) -> String {
    let members = match row {
        OrderedJson::Object(found) => found,
        _ => return String::new(),
    };
    for (key, value) in members.iter().rev() {
        if key != name {
            continue;
        }
        return match value {
            OrderedJson::String(text) => text.clone(),
            _ => String::new(),
        };
    }
    return String::new();
}

/// What:
///  The crate,
///  folder and file one row of the data names,
///  or `None` when the value is not a valid row.
/// Why:
///  Planning rows are arrays of three strings and decided rows are objects
///  with a non-empty crate string;
///  malformed values are skipped by the readers
///  instead of stopping the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowOf(row: unknown): { row?: PlacementRow } {
///   if (Array.isArray(row)) {
///     const [crate, folder, file] = row;
///     if (typeof crate === 'string' && typeof folder === 'string' && typeof file === 'string') {
///       return { row: { crate, folder, file } };
///     }
///     return {};
///   }
///   if (!isAnObject(row)) return {};
///   const crate = textOf(row, 'crate');
///   if (crate === '') return {};
///   return { row: { crate, folder: textOf(row, 'folder'), file: textOf(row, 'file') } };
/// }
/// ```
pub fn row_of(row: &OrderedJson) -> Option<PlacementRow> {
    // A planning row is an array whose first three entries are all text;
    // extra entries are ignored as array destructuring does.
    if let OrderedJson::Array(items) = row {
        // Each `?` returns None when that entry is missing or not text.
        let crate_name: String = items
            .first()
            .and_then(OrderedJson::as_str)?
            .to_string();
        let folder: String = items
            .get(1)
            .and_then(OrderedJson::as_str)?
            .to_string();
        let file: String = items
            .get(2)
            .and_then(OrderedJson::as_str)?
            .to_string();
        return Some(PlacementRow {
            crate_name,
            folder,
            file,
        });
    }
    // Any other non-object or array value names no row.
    if !is_an_object(row) {
        return None;
    }
    // A decided row is an object whose crate member is a non-empty string.
    let crate_name: String = text_of(row, "crate");
    if crate_name.is_empty() {
        return None;
    }
    return Some(PlacementRow {
        crate_name,
        folder: text_of(row, "folder"),
        file: text_of(row, "file"),
    });
}

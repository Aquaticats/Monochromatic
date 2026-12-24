//! What:
//!  The record of each target folder's shelf read from the group file,
//!  with the shapes the placement reading already shares.
//! Why:
//!  The checker and the row sources need the record's shelves,
//!  libraries and rows in document order,
//!  and their refusals keep the TypeScript sentences.
//!  The shelf,
//!  library and row validation reuses the shared placement reader.
//!  Captured from `the-group-of-each-target-folder-what-the-record-holds.ts`
//!  and `the-group-of-each-target-folder-reading-the-record.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readGroupRecord } from './the-group-of-each-target-folder.ts';
//! ```

/// Import document-ordered JSON so object member order survives.
use crate::crate_loop_json_order::{
    OrderedJson,
    ordered_json_from_str,
};
/// Import the shared shelf,
/// library and row types.
use crate::source_placement_group_record::{
    Library,
    Shelf,
    TargetRow,
};
/// Import the shared group record validation and refusal.
use crate::source_placement_reading_the_group_record::{
    GroupRecordError,
    group_of_record,
};
/// Import JSON values for the shared reader.
use serde_json::Value;
/// Import formatting for the refusal display.
use std::fmt;
/// Import paths for the record file.
use std::path::Path;

/// The record this module checks,
/// relative to the repository root.
pub const THE_GROUP_FILE: &str =
    "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json";

/// The lifts file naming lifted and folded libraries.
pub const THE_LIFTED_LIBRARIES: &str =
    "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json";

/// The plan's placement data naming every target folder.
pub const THE_PLACEMENT_DATA: &str = "doc/planning/cli-git-source-layout-groups.json";

/// The decided rows folder naming further target folders.
pub const THE_DECIDED_ROWS: &str = "package/git-policy/cli/layout-placement/decided";

/// One readable group record with its maps in document order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheGroupOfEachTargetFolder = { shelves: Map<string, Shelf>; libraries: Map<string, Library>; rows: Map<string, TargetRow> };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrderedGroupRecord {
    /// The shelves in document order.
    pub shelves: Vec<(String, Shelf)>,
    /// The libraries in document order.
    pub libraries: Vec<(String, Library)>,
    /// The target-folder rows in document order.
    pub rows: Vec<(String, TargetRow)>,
}

/// A group-record refusal and the raw read or parse failure that carries the TypeScript error's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Error = TheGroupOfEachTargetFolderError | SyntaxError | Error;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupRecordReadError {
    /// A raw failure such as a missing file or invalid JSON.
    Failed {
        /// The JavaScript error class name the failure carries.
        name: &'static str,
        /// The failure sentence.
        message: String,
    },
    /// A record whose shelves or rows break the reading's shape.
    Record(
        /// What:
        ///     `GroupRecordError` is the refusal that names the broken shelf or row.
        ///     Its sibling a bare message string would lose which reading rule the record broke.
        /// Why:
        ///     this variant passes on the typed refusal without rebuilding its sentence.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// type RecordError = GroupRecordError;
        /// ```
        GroupRecordError,
    ),
}

/// Helpers on the group-record refusal.
impl GroupRecordReadError {
    /// Construct a raw failure with its TypeScript class name.
    pub fn failed(
        name: &'static str,
        message: String,
    ) -> Self {
        return Self::Failed {
            name,
            message,
        };
    }

    /// The JavaScript error class name a reader sees.
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Failed {
                name,
                ..
            } => name,
            Self::Record(error) => error.name(),
        };
    }

    /// The refusal sentence a reader sees.
    pub fn message(&self) -> String {
        return match self {
            Self::Failed {
                message,
                ..
            } => message.clone(),
            Self::Record(error) => error.to_string(),
        };
    }

    /// The findings of a group record refusal,
    /// empty for a raw failure.
    pub fn findings(&self) -> &[String] {
        return match self {
            Self::Failed {
                ..
            } => &[],
            Self::Record(error) => error.findings(),
        };
    }
}

/// Render the refusal as its sentence.
impl fmt::Display for GroupRecordReadError {
    /// Write the carried message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message());
    }
}

/// Mark the refusal as a standard error.
impl std::error::Error for GroupRecordReadError {}

/// Whether a JSON value answers the TypeScript `isARecord` guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isARecord(value: unknown): value is Record<string, unknown> { return isAnObject(value); }
/// ```
pub fn is_a_record(value: &Value) -> bool {
    return value.is_object() || value.is_array();
}

/// Whether a document-ordered JSON value is a non-null object or array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'object' && value !== null
/// ```
pub fn is_a_record_ordered(value: &OrderedJson) -> bool {
    return matches!(value, OrderedJson::Object(_) | OrderedJson::Array(_));
}

/// Convert a document-ordered JSON tree into the shared JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse keeps the same values; the order-preserving tree is only for member order.
/// ```
fn ordered_json_to_value(value: &OrderedJson) -> Value {
    return match value {
        OrderedJson::Null => Value::Null,
        OrderedJson::Bool(flag) => Value::Bool(*flag),
        OrderedJson::Number(number) => match serde_json::Number::from_f64(*number) {
            Some(finite) => Value::Number(finite),
            None => Value::Null,
        },
        OrderedJson::String(text) => Value::String(text.clone()),
        OrderedJson::Array(items) => {
            let mut out: Vec<Value> = Vec::new();
            for item in items {
                out.push(ordered_json_to_value(item));
            }
            Value::Array(out)
        }
        OrderedJson::Object(members) => {
            let mut map = serde_json::Map::new();
            for (name, inner) in members {
                let _ = map.insert(name.clone(), ordered_json_to_value(inner));
            }
            Value::Object(map)
        }
    };
}

/// The entries one optional object member holds,
/// or an empty list when the member is absent and not an object or array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(isARecord(value) ? value : {})
/// ```
fn members_of(value: Option<&OrderedJson>) -> Vec<(String, OrderedJson)> {
    return match value {
        Some(found) => OrderedJson::entries_of(found),
        None => Vec::new(),
    };
}

/// Read one document-ordered JSON file,
/// naming the JavaScript class of a missing-file or parse failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readText({ path }))
/// ```
pub(crate) fn read_ordered_json(path: &Path) -> Result<OrderedJson, GroupRecordReadError> {
    // The file's whole text.
    let text: String = match std::fs::read_to_string(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(GroupRecordReadError::failed("Error", error.to_string()));
        }
    };
    return match ordered_json_from_str(&text) {
        Ok(parsed) => Ok(parsed),
        Err(error) => Err(GroupRecordReadError::failed(
            "SyntaxError",
            error.to_string(),
        )),
    };
}

/// Read one parsed group record into ordered shelves,
/// libraries and rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGroupOfRecord({ record }): TheGroupOfEachTargetFolder
/// ```
pub fn group_of_record_ordered(
    record: &OrderedJson
) -> Result<OrderedGroupRecord, GroupRecordError> {
    // A JavaScript array answers isARecord and has no named members.
    if matches!(record, OrderedJson::Array(_)) {
        return Ok(OrderedGroupRecord::default());
    }
    if !matches!(record, OrderedJson::Object(_)) {
        return Err(GroupRecordError::new(vec![
            "the group record holds no object".to_string(),
        ]));
    }
    // The shared reader validates every shelf, library and row.
    let value: Value = ordered_json_to_value(record);
    let validated = group_of_record(&value)?;
    // The shelves in document order, using the validated records.
    let mut ordered = OrderedGroupRecord::default();
    for (name, _) in members_of(record.member("shelves")) {
        if let Some(shelf) = validated.shelves.get(&name) {
            ordered.shelves.push((name, shelf.clone()));
        }
    }
    // The valid libraries in document order; malformed ones are skipped.
    for (crate_name, _) in members_of(record.member("libraries")) {
        if let Some(library) = validated.libraries.get(&crate_name) {
            ordered.libraries.push((crate_name, library.clone()));
        }
    }
    // The rows in document order.
    for (key, _) in members_of(record.member("target_folders")) {
        if let Some(row) = validated.rows.get(&key) {
            ordered.rows.push((key, row.clone()));
        }
    }
    return Ok(ordered);
}

/// Read the group record of the path a caller names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = JSON.parse(await readText({ path }));
/// if (!isARecord(record)) throw new TheGroupOfEachTargetFolderError([`${path} holds no object`]);
/// return theGroupOfRecord({ record });
/// ```
pub fn read_group_record(path: &Path) -> Result<OrderedGroupRecord, GroupRecordReadError> {
    let record: OrderedJson = read_ordered_json(path)?;
    if !is_a_record_ordered(&record) {
        return Err(GroupRecordReadError::Record(GroupRecordError::new(vec![
            format!("{} holds no object", path.display()),
        ])));
    }
    return match group_of_record_ordered(&record) {
        Ok(ordered) => Ok(ordered),
        Err(error) => Err(GroupRecordReadError::Record(error)),
    };
}

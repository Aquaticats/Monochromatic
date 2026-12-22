//! What:
//!  The check that a parsed JSON value is an object whose named fields can be read.
//! Why:
//!  A data file is parsed as unknown and a list is no object,
//!  so a section written as a list is refused rather than read as an empty object.
//!  Captured from `native-source-folder-placement-reading-a-json-object.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function isAJsonObject(value: unknown): value is Record<string, unknown>;
//! ```

/// Import JSON values to distinguish objects from arrays and scalars.
use serde_json::Value;

/// Whether a parsed JSON value is an object whose fields can be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAJsonObject(value: unknown): boolean {
///   return typeof value === 'object' && value !== null && !Array.isArray(value);
/// }
/// ```
pub fn is_json_object(value: &Value) -> bool {
    return value.is_object();
}

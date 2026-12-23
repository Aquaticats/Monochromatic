//! What:
//!  The object-shape and missing-file guards of the campaign file modules.
//! Why:
//!  Parsed JSON values are checked as plain records and a missing path is recognized by its
//!  `ENOENT` code before a claim or evidence reader treats it as absent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { isRecord, isMissing } from './fs-guards.ts';
//! ```

/// Import the unified error whose Node code carries `ENOENT`.
use crate::campaign_files_errors::CampaignFilesError;
/// Import the ordered JSON tree whose object variant is a JavaScript record.
use crate::campaign_record_json::JsValue;

/// What:
///  `is_record(value: &JsValue) -> bool` reports whether a JSON value is a non-null,
///  non-array object.
/// Why:
///  Record readers distinguish an object from arrays and primitives before reading named fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'object' && value !== null && !Array.isArray(value);
/// ```
pub fn is_record(value: &JsValue) -> bool {
    // What: Match only the ordered JSON object variant.
    // Why:  `JsValue` has no null object, so one variant answers the JavaScript guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return typeof value === 'object' && value !== null && !Array.isArray(value);
    // ```
    return matches!(value, JsValue::Object(_object));
}

/// What:
///  `is_missing(error: Option<&CampaignFilesError>) -> bool` reports a caught `ENOENT` failure.
/// Why:
///  Rust has no untyped caught value,
///  so an absent value is `None` and matches JavaScript's false for non-errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Error.isError(error) && error.code === 'ENOENT';
/// ```
pub fn is_missing(error: Option<&CampaignFilesError>) -> bool {
    // What: Match the optional failure and ask whether it names a missing path.
    // Why:  Only an error carrying `ENOENT` is a missing file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error instanceof Error && error.code === 'ENOENT';
    // ```
    return match error {
        Some(failure) => failure.is_missing(),
        None => false,
    };
}

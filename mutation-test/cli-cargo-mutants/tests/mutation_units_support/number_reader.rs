//! What:
//!  Reading a required unsigned JSON number from a fixture row.
//! Why:
//!  Status codes,
//!  attempt counts and exit codes are whole numbers in the corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! row[key] as number
//! ```

/// Import JSON values for fixture parsing.
use serde_json::Value;

/// What:
///  Read a required unsigned JSON number.
/// Why:
///  The captured rows store counts and statuses as non-negative numbers.
pub fn unsigned_field(
    object: &Value,
    key: &str,
) -> u64 {
    return object
        .get(key)
        .and_then(Value::as_u64)
        .expect("fixture unsigned field exists");
}

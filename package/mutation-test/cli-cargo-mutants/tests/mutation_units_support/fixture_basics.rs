//! What:
//!  Reading committed fixture files and their required text fields.
//! Why:
//!  Every replay test reads the captured corpus rather than rebuilding expected values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync(path, 'utf8'));
//! ```

/// Import JSON values for fixture comparison.
use serde_json::Value;
/// Import filesystem reading for committed fixtures.
use std::fs;
/// Import the path type for fixture locations.
use std::path::Path;

/// What:
///  Read one committed fixture file by its relative name.
/// Why:
///  Tests name the captured corpus directly.
pub fn load_fixture(name: &str) -> Value {
    // What: Build the fixture file path below the program-unit-arguments folder.
    // Why: Tests run from the package root and read the committed oracle.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("program-unit-arguments")
        .join(name);
    // What: Read the file text and parse it as JSON.
    // Why: Every fixture file is a committed JSON document.
    let text: String = fs::read_to_string(path).expect("committed fixture is readable");
    return serde_json::from_str(text.as_str()).expect("committed fixture is valid JSON");
}

/// What:
///  Read a required string member of a JSON object.
/// Why:
///  Fixture rows name every input and expected field explicitly.
pub fn text_field<'value>(
    object: &'value Value,
    key: &str,
) -> &'value str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

//! What:
//!  Loading and string field reading for the committed slot usage fixtures.
//! Why:
//!  Every replay test validates against the TypeScript oracle in `fixtures/slot-usage`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync(join(fixtures, name), 'utf8'));
//! ```

use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Reads a JSON fixture file under `fixtures/slot-usage`.
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("slot-usage")
        .join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Reads a required string field from a JSON object.
pub fn text<'a>(
    object: &'a Value,
    key: &str,
) -> &'a str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

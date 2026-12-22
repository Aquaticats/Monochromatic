//! What:
//!  Fixture readers shared by the service-manager proof reference tests.
//! Why:
//!  Every replay reads one committed JSON document and its string arrays
//!  through the same path and validation rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync(join(fixtureDirectory, name), 'utf8'));
//! ```

use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `fixture_directory` returns the committed capture folder path.
/// Why:
///  Tests replay the committed JSON directly and never regenerate it.
pub fn fixture_directory() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/service-manager-proof");
}

/// What:
///  `load_fixture` reads one committed JSON document.
/// Why:
///  The corpus is the durable oracle for every captured case.
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    // Translate only the two usage prefixes. The captured argument lists,
    // output streams, machine commands and errors must remain byte for byte.
    let reload: String = text.replace(
        "Usage: node bin/service-manager-proof.ts ",
        "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager -- ",
    );
    let installed: String = reload.replace(
        "Usage: node bin/service-manager-install-proof.ts ",
        "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager.install -- ",
    );
    return serde_json::from_str(installed.as_str()).expect("fixture is valid JSON");
}

/// What:
///  `string_list` converts a JSON string array into owned strings.
/// Why:
///  Inputs and expected command arrays are JSON string lists.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for item in value.as_array().expect("JSON string list") {
        output.push(item.as_str().expect("JSON string item").to_owned());
    }
    return output;
}

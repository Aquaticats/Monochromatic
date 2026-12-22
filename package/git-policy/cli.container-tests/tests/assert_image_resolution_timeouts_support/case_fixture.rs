//! What:
//!  Loads the held image resolution timeout fixture cases and normalizes observed text.
//! Why:
//!  The fixture records host-independent image,
//!  resolver reason and path placeholders,
//!  while the Rust control resolves a fixed CachyOS v4 image and uses a disposable directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const cases = JSON.parse(readFileSync(fixturePath, 'utf8')).cases;
//! ```

use git_policy_cli_container_tests::container_image_base_image_constants::{
    CACHYOS_IMAGE_PLAIN,
    CACHYOS_IMAGE_V3,
    CACHYOS_IMAGE_V4,
};
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

/// Fixture directory under this crate's fixtures folder.
pub const FIXTURE_DIRECTORY: &str = "fixtures/assert-image-resolution-timeouts";

/// Fixture file holding the three held TypeScript cases.
pub const CASES_FILE: &str = "cases.json";

/// Reason the injected v4 resolver returns,
/// recorded as a placeholder in the fixture.
pub const RESOLVER_REASON: &str = "the loader reports x86-64-v4 (supported, searched)";

/// Placeholder for the host-resolved CachyOS image in fixture records.
const CACHYOS_IMAGE_PLACEHOLDER: &str = "<cachyos-image>";

/// Placeholder for the resolver reason in fixture records.
const RESOLVER_REASON_PLACEHOLDER: &str = "<resolver-reason>";

/// Placeholder for the stand-in fixture directory in fixture records.
const CASE_ROOT_PLACEHOLDER: &str = "<case-root>";

/// Every CachyOS latest reference the resolver may answer.
const CACHYOS_IMAGES: &[&str] = &[CACHYOS_IMAGE_PLAIN, CACHYOS_IMAGE_V3, CACHYOS_IMAGE_V4];

/// Returns the fixture directory path under this crate's manifest directory.
pub fn fixture_root() -> PathBuf {
    // What: `Path::new` borrows the manifest directory path and `join` adds the fixture folder.
    // Why:  The test binary runs from the crate's target directory, not the fixture root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // join(manifestDir, 'fixtures/assert-image-resolution-timeouts')
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_DIRECTORY);
}

/// Reads one fixture file as JSON.
pub fn read_fixture_json(file_name: &str) -> Value {
    // What: `fs::read` loads the fixture bytes and `serde_json::from_slice` parses them.
    // Why:  A parse failure names the fixture path when the file is malformed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // return JSON.parse(readFileSync(join(fixtureRoot(), file_name), 'utf8'));
    // ```
    let path: PathBuf = fixture_root().join(file_name);
    let bytes: Vec<u8> =
        std::fs::read(path.as_path()).expect("assert image resolution timeout fixture is readable");
    return serde_json::from_slice(bytes.as_slice())
        .expect("assert image resolution timeout fixture is valid JSON");
}

/// Returns the fixture case with the given name.
pub fn case_named(name: &str) -> Value {
    // What: `cases` is the fixture's case list.
    // Why:  Each control selects one named case so fixtures stay deterministic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const found = cases.find((entry) => entry.name === name);
    // ```
    let fixture: Value = read_fixture_json(CASES_FILE);
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("fixture cases are a list");
    let found: Option<Value> = cases
        .iter()
        .find(|entry| return entry["name"].as_str() == Some(name))
        .cloned();
    return found.expect("named fixture case exists");
}

/// Converts a fixture call list into owned argument vectors.
pub fn fixture_calls(value: &Value) -> Vec<Vec<String>> {
    // What: `as_array` borrows the call list and `map` converts each argument list.
    // Why:  The comparison stays in owned strings beside the recorded calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // value.map((call) => call.map((arg) => arg));
    // ```
    return value
        .as_array()
        .expect("fixture calls are a list")
        .iter()
        .map(|call| {
            return call
                .as_array()
                .expect("fixture call is a list")
                .iter()
                .map(|argument| {
                    return argument
                        .as_str()
                        .expect("fixture call argument is text")
                        .to_owned();
                })
                .collect();
        })
        .collect();
}

/// Whether one image reference is an allowed CachyOS latest reference.
pub fn image_is_one_of_the_resolvers(image: &str) -> bool {
    // What: `contains` compares the reference against every allowed CachyOS image.
    // Why:  The captured assertions require the resolved base image to be one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Object.values(CACHYOS_IMAGE_BY_LEVEL).some((allowed) => allowed === image);
    // ```
    return CACHYOS_IMAGES.contains(&image);
}

/// Normalizes one text replacing the fixture directory,
/// CachyOS images and resolver reason.
pub fn normalize_text(
    text: &str,
    case_root: &Path,
) -> String {
    // What: `case_root_text` is the disposable stand-in directory as text.
    // Why:  No fixture record carries a host path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // let result = text.replaceAll(caseRoot, '<case-root>');
    // ```
    let case_root_text: String = case_root.to_string_lossy().into_owned();
    let mut result: String = text.replace(case_root_text.as_str(), CASE_ROOT_PLACEHOLDER);
    // What: each loop replaces one allowed image reference with its placeholder.
    // Why:  The fixture is the same on every CPU level the host resolver may pick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // for (const image of images) result = result.replaceAll(image, '<cachyos-image>');
    // ```
    for image in CACHYOS_IMAGES {
        let replaced: String = result.replace(image, CACHYOS_IMAGE_PLACEHOLDER);
        result = replaced;
    }
    // What: replaces the v4 resolver reason with its placeholder.
    // Why:  The reason text is part of the captured base image line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // result = result.replaceAll(reason, '<resolver-reason>');
    // ```
    return result.replace(RESOLVER_REASON, RESOLVER_REASON_PLACEHOLDER);
}

/// Normalizes every string nested in a JSON value.
pub fn normalize_value(
    value: &Value,
    case_root: &Path,
) -> Value {
    // What: `match` walks strings, lists, objects and unchanged primitives.
    // Why:  Observed results and recorded results compare as one JSON value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // return typeof value === 'string' ? normalizeText(value) : Array.isArray(value) ? value.map(...) : ...
    // ```
    return match value {
        Value::String(text) => {
            // What: normalizes one string leaf.
            // Why:  Results and error messages carry normalized placeholders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // normalizeText(text)
            // ```
            Value::String(normalize_text(text.as_str(), case_root))
        }
        Value::Array(items) => {
            // What: normalizes each list element and keeps the list.
            // Why:  Build arguments are lists of strings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // items.map((item) => normalizeValue(item))
            // ```
            Value::Array(
                items
                    .iter()
                    .map(|item| return normalize_value(item, case_root))
                    .collect(),
            )
        }
        Value::Object(map) => {
            // What: `normalized` collects each property under its original name.
            // Why:  Result objects keep their field names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Object.fromEntries(Object.entries(map).map(([key, item]) => [key, normalizeValue(item)]))
            // ```
            let mut normalized: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in map {
                let entry: Value = normalize_value(item, case_root);
                normalized.insert(key.clone(), entry);
            }
            Value::Object(normalized)
        }
        other => other.clone(),
    };
}

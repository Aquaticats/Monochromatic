//! Fixture paths,
//! JSON records and path normalization for the step 21 tests.
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};

/// join(import.meta.dirname,
/// '../fixtures/guest-step-21');
/// ```rust
pub fn fixture_root() -> PathBuf {
    // Join the fixture folder below this crate's manifest folder.
    // Why: The repository path is baked at compile time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(packageFolder, 'fixtures/guest-step-21');
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("guest-step-21");
}

/// JSON.parse(readFileSync(join(fixtureRoot(),
/// name),
/// 'utf8'));
/// ```rust
pub fn fixture(name: &str) -> Value {
    // Read the whole file bytes.
    // Why: JSON parsing from bytes avoids a second string conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(path);
    // ```
    let bytes: Vec<u8> =
        std::fs::read(fixture_root().join(name)).expect("fixture file is readable");
    // Parse one JSON value.
    // Why: A malformed corpus must fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(bytes.toString('utf8'));
    // ```
    return serde_json::from_slice(bytes.as_slice()).expect("fixture file is valid JSON");
}

/// resolve(import.meta.dirname,
/// '../../..');
/// ```rust
pub fn repo_root() -> PathBuf {
    // Climb from this crate's manifest folder to the repository root.
    // Why: The captured paths replace that exact absolute prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(import.meta.dirname, '../../..');
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root above this crate")
        .to_path_buf();
}

/// Object.fromEntries(pairs);
/// ```rust
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // Insert every pair in the supplied order.
    // Why: JSON object equality ignores key order while arrays keep it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.fromEntries(pairs);
    // ```
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// text.replaceAll('<case>',
/// caseDir).replaceAll('<repo>',
/// repoRoot);
/// ```rust
pub fn materialize_text(
    text: &str,
    case_dir: &Path,
) -> String {
    // Replace the case placeholder first.
    // Why: The case folder itself lies below the repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = text.split('<case>').join(caseDir);
    // ```
    let with_case: String = text
        .split("<case>")
        .collect::<Vec<&str>>()
        .join(case_dir.to_string_lossy().as_ref());
    // Replace the repository placeholder with the real repository root.
    // Why: Recipe and package paths are absolute in the driver's real run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.split('<repo>').join(repoRoot);
    // ```
    let repository: String = repo_root().to_string_lossy().into_owned();
    return with_case
        .split("<repo>")
        .collect::<Vec<&str>>()
        .join(repository.as_str());
}

/// text.split(caseDir).join('<case>').split(repoRoot).join('<repo>');
/// ```rust
pub fn normalize_text(
    text: &str,
    case_dir: &Path,
) -> String {
    // Replace the case path before the repository path.
    // Why: The case folder is below the repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = text.split(caseDir).join('<case>');
    // ```
    let with_case: String = text
        .split(case_dir.to_string_lossy().as_ref())
        .collect::<Vec<&str>>()
        .join("<case>");
    // Replace the remaining repository prefix.
    // Why: Recipe and package paths stay comparable across checkouts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.split(repoRoot).join('<repo>');
    // ```
    let repository: String = repo_root().to_string_lossy().into_owned();
    return with_case
        .split(repository.as_str())
        .collect::<Vec<&str>>()
        .join("<repo>");
}

/// Object.entries(input.env).map(([name,
/// value]) => [name,
/// value]);
/// ```rust
pub fn environment_pairs(value: &Value) -> Vec<(String, String)> {
    // Collect each string field of the env object.
    // Why: Only plain string variables reach the backend lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs = [];
    // ```
    let mut pairs: Vec<(String, String)> = Vec::new();
    if let Some(object) = value.as_object() {
        for (name, item) in object {
            if let Some(text) = item.as_str() {
                pairs.push((name.clone(), text.to_owned()));
            }
        }
    }
    return pairs;
}

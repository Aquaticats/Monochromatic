//! What:
//!  Shared reading and disposable-root helpers for the fresh-build fixture tests.
//! Why:
//!  every replay test reads the committed corpus,
//!  materializes the same package tree and compares normalized outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const fixture = JSON.parse(readFileSync('fixtures/fresh-build/build.json', 'utf8'));
//! ```

/// Import the fresh-build refusal type for error comparisons.
///
/// What:
///     `FreshBuildError` carries the class name and sentence under test;
///     its sibling `std::io::Error` is only a local operation failure.
/// Why:
///     rejected cases compare both the class name and the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeBuildFreshError } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_error::FreshBuildError;

/// Import `Value` for fixture documents and nested records.
///
/// What:
///     `Value` is serde_json's owned JSON tree;
///     its sibling `Map` is one object inside it.
/// Why:
///     the corpus cases are JSON documents with input and expected members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
use serde_json::Value;

/// Import file system,
/// path and temporary directory helpers.
///
/// What:
///     `fs` reads fixtures and writes disposable trees,
///     `Path`/`PathBuf` join paths,
///     and `TempDir` removes the case folder when it drops;
///     its sibling `std::env::temp_dir` uses `/tmp`,
///     which this repository forbids.
/// Why:
///     every case gets its own disposable project under the package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await mkdtemp(join(packageTarget, 'fresh-build-'))
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// What:
///  `read_fixture` parses one committed file under `fixtures/fresh-build`.
/// Why:
///  nextest may run from another directory,
///  so the path is crate-relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadFixture(name: string): Value {
///   return JSON.parse(readFileSync(join(fixtureRoot, name), 'utf8'));
/// }
/// ```
pub fn read_fixture(name: &str) -> Value {
    // `path` joins the crate manifest directory, fixture folder and file name.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("fresh-build")
        .join(name);
    // `text` is the fixture file's owned UTF-8 text.
    let text: String = fs::read_to_string(path.as_path()).expect("fresh-build fixture is readable");
    // `serde_json::from_str` parses the document or panics with its detail.
    return serde_json::from_str(text.as_str()).expect("fresh-build fixture is valid JSON");
}

/// What:
///  `strings` copies one JSON string array into owned `Vec<String>` values.
/// Why:
///  argument lists and fixture expectations are JSON string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function strings(value: Value): string[] {
///   return value.map((entry) => String(entry));
/// }
/// ```
pub fn strings(value: &Value) -> Vec<String> {
    // `array` borrows the JSON array value.
    let array: &Vec<Value> = value.as_array().expect("expected a JSON string array");
    // `items` owns the copied strings.
    let mut items: Vec<String> = Vec::new();
    for entry in array {
        items.push(
            entry
                .as_str()
                .expect("expected a JSON string element")
                .to_owned(),
        );
    }
    return items;
}

/// What:
///  `scratch_dir` creates one disposable case folder under the package target.
/// Why:
///  the repository forbids `/tmp`,
///  and the target folder is the allowed build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tempfile.mkdtemp(join(packageTarget, 'fresh-build-fixture-tests', 'case-'))
/// ```
pub fn scratch_dir(prefix: &str) -> TempDir {
    // `base` is the shared scratch parent under the package build directory.
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("fresh-build-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fresh-build scratch base exists");
    // `safe_prefix` keeps the case name usable as a folder prefix.
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fresh-build scratch directory is made under the package target");
}

/// What:
///  `root_text` returns the disposable root path as text.
/// Why:
///  captured outputs write that path as `<root>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// root.toString()
/// ```
pub fn root_text(root: &Path) -> String {
    // `to_string_lossy` renders a temporary path as UTF-8 text.
    return root.to_string_lossy().into_owned();
}

/// What:
///  `normalize_text` replaces the disposable root and cargo stand-in paths with placeholders.
/// Why:
///  captured paths stay identical on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>').replaceAll(cargo, '<cargo>')
/// ```
pub fn normalize_text(
    text: &str,
    root: &Path,
    cargo_program: &str,
) -> String {
    // `replaced` first substitutes the cargo program path.
    let replaced: String = text.replace(cargo_program, "<cargo>");
    return replaced.replace(root_text(root).as_str(), "<root>");
}

/// What:
///  `normalize_value` applies the same text replacements inside one JSON value.
/// Why:
///  invocation records and nested expected values hold paths as strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalize(value: Value): Value { ... }
/// ```
pub fn normalize_value(
    value: &Value,
    root: &Path,
    cargo_program: &str,
) -> Value {
    // `as_str` handles a plain string leaf.
    if let Some(text) = value.as_str() {
        return Value::String(normalize_text(text, root, cargo_program));
    }
    // `as_array` handles a nested list.
    if let Some(list) = value.as_array() {
        return Value::Array(
            list.iter()
                .map(|item| return normalize_value(item, root, cargo_program))
                .collect(),
        );
    }
    // `as_object` handles a nested object.
    if let Some(object) = value.as_object() {
        // `rebuilt` keeps every key with its normalized value.
        let mut rebuilt = serde_json::Map::new();
        for (key, item) in object {
            rebuilt.insert(key.clone(), normalize_value(item, root, cargo_program));
        }
        return Value::Object(rebuilt);
    }
    return value.clone();
}

/// What:
///  `replace_root_placeholders` substitutes `<root>` inside one JSON value.
/// Why:
///  the stand-in plan stores paths relative to the disposable case root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(plan).replaceAll('<root>', root)
/// ```
pub fn replace_root_placeholders(
    value: &Value,
    root: &Path,
) -> Value {
    // `as_str` handles a plain string leaf.
    if let Some(text) = value.as_str() {
        return Value::String(text.replace("<root>", root_text(root).as_str()));
    }
    // `as_array` handles a nested list.
    if let Some(list) = value.as_array() {
        return Value::Array(
            list.iter()
                .map(|item| return replace_root_placeholders(item, root))
                .collect(),
        );
    }
    // `as_object` handles a nested object.
    if let Some(object) = value.as_object() {
        // `rebuilt` keeps every key with its substituted value.
        let mut rebuilt = serde_json::Map::new();
        for (key, item) in object {
            rebuilt.insert(key.clone(), replace_root_placeholders(item, root));
        }
        return Value::Object(rebuilt);
    }
    return value.clone();
}

/// What:
///  `assert_message_matches` compares one refusal sentence against a captured pattern.
/// Why:
///  the corpus uses `<runtime-error>` for a Node or operating system detail
///  that the Rust port need not copy word for word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.match(actual, expectedPattern)
/// ```
pub fn assert_fixed_message(
    actual: &str,
    expected: &str,
) {
    match expected.split_once("<runtime-error>") {
        Some((prefix, suffix)) => {
            assert!(
                actual.starts_with(prefix),
                "message {actual:?} must start with {prefix:?}"
            );
            assert!(
                actual.ends_with(suffix),
                "message {actual:?} must end with {suffix:?}"
            );
            // `end` is where the fixed suffix starts in the actual sentence.
            let end: usize = actual.len() - suffix.len();
            // `middle` is the text between the fixed prefix and suffix.
            let middle: &str = &actual[prefix.len()..end];
            assert!(
                !middle.is_empty(),
                "message {actual:?} must carry runtime error text between {prefix:?} and {suffix:?}"
            );
        }
        None => {
            assert_eq!(actual, expected);
        }
    }
}

/// What:
///  `assert_message_matches` compares one refusal sentence against a captured pattern.
/// Why:
///  the corpus uses `<runtime-error>` for a Node or operating system detail
///  that the Rust port need not copy word for word,
///  and `<root>`/`<cargo>` for machine paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.match(actual, expectedPattern)
/// ```
pub fn assert_message_matches(
    actual: &str,
    expected: &str,
    root: &Path,
    cargo_program: &str,
) {
    // `normalized` is the actual sentence with machine paths replaced.
    let normalized: String = normalize_text(actual, root, cargo_program);
    match expected.split_once("<runtime-error>") {
        Some((prefix, suffix)) => {
            assert!(
                normalized.starts_with(prefix),
                "message {normalized:?} must start with {prefix:?}"
            );
            assert!(
                normalized.ends_with(suffix),
                "message {normalized:?} must end with {suffix:?}"
            );
            // `middle` is the text between the fixed prefix and suffix.
            let end: usize = normalized.len() - suffix.len();
            let middle: &str = &normalized[prefix.len()..end];
            assert!(
                !middle.is_empty(),
                "message {normalized:?} must carry runtime error text between {prefix:?} and {suffix:?}"
            );
        }
        None => {
            assert_eq!(normalized, expected);
        }
    }
}

/// What:
///  `materialize_package_tree` writes the committed sample manifest and Rust source into the crate.
/// Why:
///  the corpus keeps the sources as `*.fixture` files so their bytes stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(join(crate, 'Cargo.toml'), manifestFixture);
/// writeFile(join(crate, 'src/main.rs'), mainFixture);
/// ```
pub fn materialize_package_tree(root: &Path) {
    // `fixture_root` is the committed fresh-build fixture folder.
    let fixture_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("fresh-build")
        .join("package-tree");
    // `crate_root` is the disposable crate folder under the case root.
    let crate_root: PathBuf = root.join("crate");
    fs::create_dir_all(crate_root.join("src")).expect("disposable crate source folder exists");
    // `manifest` is the sample Cargo manifest's exact bytes.
    let manifest: String = fs::read_to_string(fixture_root.join("Cargo.toml.fixture"))
        .expect("sample manifest fixture is readable");
    fs::write(crate_root.join("Cargo.toml"), manifest).expect("sample manifest is written");
    // `main_source` is the sample Rust source's exact bytes.
    let main_source: String = fs::read_to_string(fixture_root.join("src").join("main.rs.fixture"))
        .expect("sample Rust source fixture is readable");
    fs::write(crate_root.join("src").join("main.rs"), main_source)
        .expect("sample Rust source is written");
}

/// What:
///  `write_plan` writes one fixture stand-in plan into the control directory.
/// Why:
///  the native stand-in reads the same calls the captured Node stand-in read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(join(control, 'plan.json'), JSON.stringify(plan));
/// ```
pub fn write_plan(
    control: &Path,
    plan: &Value,
    root: &Path,
) {
    fs::create_dir_all(control).expect("stand-in control directory exists");
    // `materialized` is the plan with disposable root paths filled in.
    let materialized: Value = replace_root_placeholders(plan, root);
    // `text` is the pretty JSON document.
    let text: String = serde_json::to_string_pretty(&materialized)
        .expect("stand-in plan serializes as JSON");
    fs::write(control.join("plan.json"), text + "\n").expect("stand-in plan is written");
}

/// What:
///  `read_invocations` reads the native stand-in's recorded calls in call order.
/// Why:
///  the fixture pins the exact argument arrays,
///  working directory and artifact state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// invocations.sort((a, b) => index(a) - index(b)).map((name) => JSON.parse(readFileSync(name)));
/// ```
pub fn read_invocations(control: &Path) -> Vec<Value> {
    // `numbered` pairs each invocation file's number with its path.
    let mut numbered: Vec<(usize, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(control) {
        for entry in entries.flatten() {
            // `name` is the file name as text.
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if let Some(rest) = name.strip_prefix("invocation-")
                && let Some(number_text) = rest.strip_suffix(".json")
                && let Ok(number) = number_text.parse::<usize>()
            {
                numbered.push((number, entry.path()));
            }
        }
    }
    numbered.sort_by_key(|(number, _path)| return *number);
    // `invocations` parses each record into its JSON value.
    let mut invocations: Vec<Value> = Vec::new();
    for (number, path) in numbered {
        // `text` is one invocation record's text.
        let text: String = fs::read_to_string(path.as_path())
            .unwrap_or_else(|error| panic!("invocation {number} is readable: {error}"));
        invocations.push(
            serde_json::from_str(text.as_str())
                .unwrap_or_else(|error| panic!("invocation {number} is valid JSON: {error}")),
        );
    }
    return invocations;
}

/// What:
///  `error_record` converts one Rust refusal into the fixture error shape.
/// Why:
///  rejected cases compare class names and sentences through one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorRecord(error: Error): Value { return { name: error.name, message: error.message }; }
/// ```
pub fn error_record(error: &FreshBuildError) -> Value {
    // `record` holds the class name and sentence keys.
    let mut record = serde_json::Map::new();
    record.insert(
        String::from("name"),
        Value::String(error.class_name().to_owned()),
    );
    record.insert(
        String::from("message"),
        Value::String(error.message()),
    );
    return Value::Object(record);
}

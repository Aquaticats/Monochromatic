//! Shared readers,
//! disposable roots and normalizers for planted evidence fixture replay.
//!
//! What:
//!  Loads the committed fixture files,
//!  materializes their file inputs below a package build scratch root,
//!  and normalizes only the fields documented by those fixtures.
//! Why:
//!  Every fixture test compares the Rust answer with the captured TypeScript behavior.

/// Import the shared JSON value types.
use serde_json::{
    Map,
    Value,
};
/// Import file copying and directory creation for fixture inputs.
use std::fs;
/// Import the path types for fixture and scratch paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the temporary directory builder that creates under the package build root.
use tempfile::TempDir;

#[path = "planted_evidence_fixture_value_readers.rs"]
mod planted_evidence_fixture_value_readers;

pub use planted_evidence_fixture_value_readers::*;

/// Load one committed fixture case file.
///
/// What:
///  Reads the JSON document from the package fixture directory with an owned `Value`.
/// Why:
///  Tests read the durable oracle directly from the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(`${fixtureDir}/${name}.json`, 'utf8'))
/// ```
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("planted-evidence")
        .join(format!("{name}.json"));
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Borrow the fixture's `cases` array.
///
/// What:
///  Returns the array entries in order.
/// Why:
///  Every case file holds one cases list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases
/// ```
pub fn fixture_cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"]
        .as_array()
        .expect("fixture holds a cases array");
}

/// Create a disposable root below the package target directory.
///
/// What:
///  Makes the shared scratch parent and one unique directory inside it.
/// Why:
///  Scratch never goes under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/planted-evidence-fixture-tests/...'))
/// ```
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("planted-evidence-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// Materialize one fixture input's directories and files under a root.
///
/// What:
///  Creates listed directories first and then writes each file text.
/// Why:
///  File-based cases drive the Rust readers and writers from the same inputs TypeScript saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const dir of input.directories ?? []) await mkdir(join(root, dir), { recursive: true });
/// for (const [file, text] of Object.entries(input.files ?? {})) await writeFile(join(root, file), text);
/// ```
pub fn materialize(
    root: &Path,
    input: &Value,
) {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories.iter() {
            let relative: &str = directory.as_str().expect("input directory is text");
            fs::create_dir_all(root.join(relative)).expect("input directory is made");
        }
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files.iter() {
            let text: &str = text_value.as_str().expect("input file text is text");
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent exists");
            }
            fs::write(path.as_path(), text).expect("input file is written");
        }
    }
}

/// List one directory with trailing slashes on directory entries,
/// or nothing when it does not exist.
///
/// What:
///  Returns sorted names like the capture's file listings.
/// Why:
///  Atomic writes must leave the record and no temporary sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(dir, { withFileTypes: true })).map(e => e.name + (e.isDirectory() ? '/' : '')).sort()
/// ```
pub fn listing_or_absent(
    root: &Path,
    relative: &str,
) -> Option<Vec<String>> {
    let directory: PathBuf = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let entries = match fs::read_dir(directory.as_path()) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => panic!("listing {relative:?} failed: {error}"),
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.expect("directory entry is readable");
        let mut name: String = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().expect("entry type is readable").is_dir() {
            name.push('/');
        }
        names.push(name);
    }
    names.sort();
    return Some(names);
}

/// Replace the disposable root path with `<root>`.
///
/// What:
///  Performs the documented root-path normalization.
/// Why:
///  Captured paths contain no disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>')
/// ```
fn normalize_root(
    root: &Path,
    text: &str,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    if root_text.is_empty() {
        return text.to_string();
    }
    return text.replace(root_text.as_str(), "<root>");
}

/// Replace a temporary record sibling suffix with `<temp>.tmp`.
///
/// What:
///  Finds `planted-controls-passed.json.` followed by any temporary suffix ending in `.tmp`.
/// Why:
///  The TypeScript writer uses a process id and random identifier in that suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/(planted-controls-passed\.json)\.[A-Za-z0-9._-]+\.tmp/g, '$1.<temp>.tmp')
/// ```
fn normalize_temporary_suffix(text: &str) -> String {
    let needle: &str = "planted-controls-passed.json.";
    let mut output: String = String::new();
    let mut rest: &str = text;
    while let Some(position) = rest.find(needle) {
        let end_of_needle: usize = position + needle.len();
        output.push_str(&rest[..end_of_needle]);
        let after: &str = &rest[end_of_needle..];
        match after.find(".tmp") {
            Some(temporary_end) => {
                output.push_str("<temp>.tmp");
                rest = &after[temporary_end + 4..];
            }
            None => {
                output.push_str(after);
                rest = "";
            }
        }
    }
    output.push_str(rest);
    return output;
}

/// Normalize Node filesystem error detail after a known Node code to `<runtime-error>`.
///
/// What:
///  Truncates the text at the first code marker and writes the placeholder after it.
/// Why:
///  Node error wording differs from the Rust operating-system message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/\b(ENOENT|ENOTDIR|EISDIR|EEXIST|EACCES|EPERM): .*$/gs, '$1: <runtime-error>')
/// ```
fn normalize_filesystem_detail(text: &str) -> String {
    let codes: [&str; 6] = ["ENOENT", "ENOTDIR", "EISDIR", "EEXIST", "EACCES", "EPERM"];
    let mut earliest: Option<usize> = None;
    for code in codes.iter() {
        let marker: String = format!("{code}: ");
        if let Some(position) = text.find(marker.as_str()) {
            earliest = match earliest {
                Some(current) => Some(current.min(position)),
                None => Some(position),
            };
        }
    }
    return match earliest {
        Some(position) => {
            let marker_length: usize = text[position..].find(": ").expect("marker has a colon") + 2;
            let prefix: &str = &text[..position + marker_length];
            format!("{prefix}<runtime-error>")
        }
        None => text.to_string(),
    };
}

/// Normalize a JSON parse refusal placeholder inside the reference sentence.
///
/// What:
///  Replaces a non-empty parenthetical after `cannot be read as a JSON object (` with `<runtime-error>`.
/// Why:
///  Node and Rust JSON parsers word syntax failures differently,
///  while a valid non-object keeps the empty parentheses the reference prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reason.replace(/cannot be read as a JSON object \(SyntaxError:.*\)$/, 'cannot be read as a JSON object (<runtime-error>)')
/// ```
fn normalize_json_parse_detail(text: &str) -> String {
    let marker: &str = "cannot be read as a JSON object (";
    let position: usize = match text.find(marker) {
        Some(found) => found,
        None => return text.to_string(),
    };
    let open_end: usize = position + marker.len();
    let close: usize = match text.rfind(')') {
        Some(found) => found,
        None => return text.to_string(),
    };
    if close < open_end {
        return text.to_string();
    }
    if close == open_end {
        return text.to_string();
    }
    let mut output: String = String::new();
    output.push_str(&text[..open_end]);
    output.push_str("<runtime-error>");
    output.push_str(&text[close..]);
    return output;
}

/// Apply every documented normalization to one actual string.
///
/// What:
///  Replaces the root,
///  temporary suffix,
///  filesystem detail and JSON parse detail.
/// Why:
///  Fixture expectations compare byte for byte after only these transformations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeString(value, root)
/// ```
pub fn normalize_string(
    root: &Path,
    text: &str,
) -> String {
    let with_root: String = normalize_root(root, text);
    let with_temp: String = normalize_temporary_suffix(with_root.as_str());
    let with_fs: String = normalize_filesystem_detail(with_temp.as_str());
    return normalize_json_parse_detail(with_fs.as_str());
}

/// Normalize all strings recursively in one JSON value.
///
/// What:
///  Walks objects and arrays and normalizes every string.
/// Why:
///  Fixture expectations include paths and messages nested in records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeValue(value, root)
/// ```
pub fn normalize_value(
    root: &Path,
    value: &Value,
) -> Value {
    match value {
        Value::String(text) => return Value::String(normalize_string(root, text.as_str())),
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items.iter() {
                normalized.push(normalize_value(root, item));
            }
            return Value::Array(normalized);
        }
        Value::Object(object) => {
            let mut normalized: Map<String, Value> = Map::new();
            for (key, item) in object.iter() {
                normalized.insert(key.clone(), normalize_value(root, item));
            }
            return Value::Object(normalized);
        }
        _other => return value.clone(),
    }
}

/// Assert that two JSON values match after normalizing the actual one.
///
/// What:
///  Normalizes actual strings and compares arrays,
///  objects and scalars exactly.
/// Why:
///  Failure messages name the case and the differing value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(normalizeValue(actual, root), expected, caseName)
/// ```
pub fn assert_json_matches(
    case_name: &str,
    root: &Path,
    actual: &Value,
    expected: &Value,
) {
    let normalized: Value = normalize_value(root, actual);
    assert_eq!(
        normalized, *expected,
        "case {case_name}: actual normalized value differs"
    );
}

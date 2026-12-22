//! Shared readers and materializers for planted proof identity fixture replay.
//!
//! What:
//!  Loads the committed fixture document,
//!  materializes each captured file set in a disposable folder,
//!  and converts Rust results and errors into the captured JSON shapes.
//! Why:
//!  Every fixture test reads the same captured TypeScript behavior without touching the repository tree.

/// Import the planted evidence error that carries JavaScript names and Node codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node fs errors carry name Error and code ENOENT/ENOTDIR/EISDIR
/// ```
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import the JSON value and insertion-ordered object types for fixture comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::{
    Map,
    Value,
};
/// Import file reading,
///  directory creation and file writing for disposable fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, readFile, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import borrowed and owned path types for fixture and source paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import temporary directory creation under the package build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp, rm } from 'node:fs/promises';
/// ```
use tempfile::TempDir;

/// Node filesystem error codes whose runtime detail a captured refusal normalizes.
///
/// What:
///  A slice of error code texts.
///  The sibling `[&str; 6]` keeps a fixed count that every added code must edit.
/// Why:
///  Captured errors keep the code and replace the varying filesystem detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_CODES = ['ENOENT', 'ENOTDIR', 'EISDIR', 'EEXIST', 'EACCES', 'EPERM'];
/// ```
const ERROR_CODES: &[&str] = &["ENOENT", "ENOTDIR", "EISDIR", "EEXIST", "EACCES", "EPERM"];

/// Path of the committed planted proof identity fixture folder.
///
/// What:
///  Joins the crate manifest folder with the fixture folder and topic.
/// Why:
///  Tests read the durable oracle directly from the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures', 'planted-proof-identity')
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("planted-proof-identity");
}

/// Load the committed identity fixture document.
///
/// What:
///  Reads `identity.json` from the fixture folder and parses it as JSON.
/// Why:
///  Every captured case and its expected answer comes from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureFolder, 'identity.json'), 'utf8'))
/// ```
pub fn load_fixture() -> Value {
    let path: PathBuf = fixture_root().join("identity.json");
    let text: String = fs::read_to_string(path.as_path()).expect("identity fixture is readable");
    return serde_json::from_str(text.as_str()).expect("identity fixture is JSON");
}

/// Create a disposable directory under the package build folder.
///
/// What:
///  Makes the fixture scratch parent and one unique temporary folder inside it.
/// Why:
///  Materialized sources never touch the repository tree or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/planted-proof-identity-fixture-tests/...'))
/// ```
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("planted-proof-identity-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch parent exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch folder is made under the package target");
}

/// Read a required text field from a fixture object.
///
/// What:
///  Returns the field text or panics naming the field.
/// Why:
///  Fixture inputs and expected values always hold the shape their case declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string
/// ```
pub fn string_field(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"))
        .to_string();
}

/// Read a string array from a fixture value.
///
/// What:
///  Returns owned texts in array order.
/// Why:
///  Selected file lists preserve the order the digest must cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((entry) => String(entry))
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected string array");
    let mut texts: Vec<String> = Vec::new();
    for entry in entries.iter() {
        // What: `entry.as_str()` borrows the text when the JSON element is a string.
        // Why:  A non-text element must reject the fixture instead of being coerced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // String(entry)
        // ```
        let text: &str = entry.as_str().expect("entry is a string");
        // What: `text.to_string()` allocates an owned copy of the borrowed text.
        // Why:  The returned list outlives the fixture value borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text
        // ```
        texts.push(text.to_string());
    }
    return texts;
}

/// Materialize one fixture input's directories and files under a disposable root.
///
/// What:
///  Creates listed directories,
///  then writes each entry from inline text,
///  inline byte numbers or a committed fixture file.
/// Why:
///  Rust and TypeScript runs see the exact same file names and bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of input.files ?? []) await writeFile(join(root, entry.name), bytes);
/// ```
pub fn materialize(
    root: &Path,
    fixture_folder: &Path,
    input: &Value,
) {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories.iter() {
            let relative: &str = directory.as_str().expect("directory name is text");
            fs::create_dir_all(root.join(relative)).expect("fixture directory is made");
        }
    }
    let files: &Vec<Value> = input["files"]
        .as_array()
        .expect("fixture input holds files array");
    for entry in files.iter() {
        let relative: &str = entry["name"].as_str().expect("file name is text");
        let target: PathBuf = root.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture file parent exists");
        }
        if let Some(fixture_relative) = entry["fixture"].as_str() {
            let source_path: PathBuf = fixture_folder.join(fixture_relative);
            let source_bytes: Vec<u8> =
                fs::read(source_path.as_path()).expect("sample fixture file is readable");
            fs::write(target.as_path(), source_bytes.as_slice())
                .expect("sample fixture file is materialized");
        } else if let Some(byte_values) = entry["bytes"].as_array() {
            let mut bytes: Vec<u8> = Vec::new();
            for byte_value in byte_values.iter() {
                let number: u64 = byte_value.as_u64().expect("byte entry is unsigned");
                bytes.push(u8::try_from(number).expect("byte entry fits u8"));
            }
            fs::write(target.as_path(), bytes.as_slice()).expect("binary fixture file is written");
        } else {
            let text: &str = entry["text"].as_str().expect("file text is text");
            fs::write(target.as_path(), text.as_bytes()).expect("text fixture file is written");
        }
    }
}

/// Replace Node filesystem error detail with the captured placeholder.
///
/// What:
///  Finds a Node code prefix up to the end of the message and replaces its detail.
/// Why:
///  Captured errors keep the constant name and code while omitting the varying detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// message.replace(/\b(ENOENT|ENOTDIR|EISDIR|EEXIST|EACCES|EPERM): .*$/gs, '$1: <runtime-error>')
/// ```
fn normalize_error_message(message: &str) -> String {
    for code in ERROR_CODES.iter() {
        let prefix: String = format!("{code}: ");
        if let Some(index) = message.find(prefix.as_str()) {
            let head: &str = &message[..index];
            return format!("{head}{code}: <runtime-error>");
        }
    }
    return message.to_string();
}

/// Build the captured error descriptor object for one Rust error.
///
/// What:
///  Writes name,
///  optional Node code and normalized message.
/// Why:
///  Rejected fixture cases record caught errors this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, ...(error.code ? { code: error.code } : {}), message: normalized(error.message) }
/// ```
fn error_value(error: &PlantedEvidenceError) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("name".to_string(), Value::String(error.name().to_string()));
    if let Some(code) = error.code() {
        object.insert("code".to_string(), Value::String(code.to_string()));
    }
    object.insert(
        "message".to_string(),
        Value::String(normalize_error_message(error.message())),
    );
    return Value::Object(object);
}

/// Turn one digest result into the fixture response shape.
///
/// What:
///  Wraps a digest text in `{ digest }` or an error in `{ error }`.
/// Why:
///  Every captured case compares one uniform object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { digest } | { error: errorDescriptor(error) }
/// ```
pub fn result_value(result: Result<String, PlantedEvidenceError>) -> Value {
    let mut object: Map<String, Value> = Map::new();
    match result {
        Ok(digest) => {
            object.insert("digest".to_string(), Value::String(digest));
        }
        Err(error) => {
            object.insert("error".to_string(), error_value(&error));
        }
    }
    return Value::Object(object);
}

/// Extract the single-quoted text on one TypeScript source line.
///
/// What:
///  Returns the text between the first two single quotes,
///  or nothing when the line has fewer than two quotes.
/// Why:
///  The TypeScript harness file list uses one quoted file name per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = line.match(/'([^']*)'/); return match?.[1];
/// ```
fn text_inside_quotes(line: &str) -> Option<String> {
    // What: `?` returns `None` early when the quote is absent.
    // Why:  A line without a quoted name supplies no file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const open = line.indexOf("'"); if (open < 0) return undefined;
    // ```
    let open: usize = line.find('\'')?;
    let rest: &str = &line[open + 1..];
    // What: `?` returns `None` early when the closing quote is absent.
    // Why:  An unterminated quote supplies no complete file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const close = rest.indexOf("'"); if (close < 0) return undefined;
    // ```
    let close: usize = rest.find('\'')?;
    return Some(rest[..close].to_string());
}

/// Parse the loaded identity literal and default file list from the TypeScript harness source.
///
/// What:
///  Reads `plantedHarnessId` and the entries of `plantedHarnessFiles` from the current source text.
/// Why:
///  The live proof compares the shipped literal with the digest of the current listed sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedHarnessId, plantedHarnessFiles } from './native-planted-controls-harness.ts';
/// ```
pub fn parse_ts_harness(text: &str) -> (String, Vec<String>) {
    let mut literal: Option<String> = None;
    let mut files: Vec<String> = Vec::new();
    let mut in_files: bool = false;
    for line in text.lines() {
        if literal.is_none() {
            let marker: &str = "export const plantedHarnessId = '";
            if let Some(start) = line.find(marker) {
                let rest: &str = &line[start + marker.len()..];
                if let Some(end) = rest.find('\'') {
                    literal = Some(rest[..end].to_string());
                }
            }
        }
        if line.contains("export const plantedHarnessFiles") {
            in_files = true;
            continue;
        }
        if in_files {
            if line.contains("];") {
                in_files = false;
                continue;
            }
            if let Some(name) = text_inside_quotes(line) {
                files.push(name);
            }
        }
    }
    let loaded_literal: String =
        literal.expect("TypeScript harness source declares plantedHarnessId");
    return (loaded_literal, files);
}

/// Change one character of an identity literal.
///
/// What:
///  Replaces the first character with another ASCII digit.
/// Why:
///  Loaded identity comparison must reject a literal that differs by one character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (text[0] === '0' ? '1' : '0') + text.slice(1)
/// ```
pub fn changed_first_character(text: &str) -> String {
    let first: char = text.chars().next().expect("identity text is not empty");
    let replacement: char = if first == '0' { '1' } else { '0' };
    let mut changed: String = String::new();
    changed.push(replacement);
    changed.push_str(&text[first.len_utf8()..]);
    return changed;
}

/// Materialize one committed sample source under a disposable root.
///
/// What:
///  Reads the committed `.fixture` bytes and writes them under the target relative name.
/// Why:
///  Sample Rust harness sources keep their exact committed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(root, targetName), await readFile(join(fixtureRoot, fixtureRelative)));
/// ```
pub fn materialize_sample(
    root: &Path,
    target_name: &str,
    fixture_relative: &str,
) {
    let fixture_path: PathBuf = fixture_root().join(fixture_relative);
    let bytes: Vec<u8> = fs::read(fixture_path.as_path()).expect("sample fixture is readable");
    let target_path: PathBuf = root.join(target_name);
    fs::write(target_path.as_path(), bytes.as_slice()).expect("sample fixture is materialized");
}

/// Find the expected digest text of one named fixture case.
///
/// What:
///  Searches the fixture cases for the exact name and returns its digest.
/// Why:
///  The supplied Rust sample test compares against the captured values by case name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases.find((entry) => entry.name === name).expected.digest
/// ```
pub fn expected_digest_for_case(
    fixture: &Value,
    case_name: &str,
) -> String {
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("identity fixture holds cases array");
    for case in cases.iter() {
        if case["name"].as_str() == Some(case_name) {
            return string_field(&case["expected"], "digest");
        }
    }
    panic!("fixture case {case_name} exists");
}

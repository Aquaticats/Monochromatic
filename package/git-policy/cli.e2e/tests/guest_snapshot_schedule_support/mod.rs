//! What:
//!  Shared readers,
//!  disposable case builders and record normalizers for the guest snapshot
//!  schedule reference tests.
//! Why:
//!  Every corpus case and CLI caller test needs the same corpus loader,
//!  disposable folder and JSON placeholder normalization.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cases = JSON.parse(await readFile('fixtures/guest-sanoid-coverage/cases.json', 'utf8'));
//! ```

/// Expose the disposable case layout and stand-in setup.
/// What:
///     The sibling module owns folders,
///     stand-in links,
///     answer config and the tiny snapshot package root;
///     the corpus test also reads the record helpers.
/// Why:
///     Each support file stays under the flat-file code line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture setup helpers
/// ```
pub mod case_setup;

/// Expose the stand-in call and log file record readers.
/// What:
///     The sibling module reads calls,
///     file records and log folder listings;
///     the corpus test compares those records.
/// Why:
///     Record normalization stays separate from fixture loading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only record helpers
/// ```
pub mod records;

/// Expose the built executable caller helper and answer builders.
/// What:
///     The sibling module runs the built driver with inert stand-ins;
///     the CLI caller tests compare status and streams.
/// Why:
///     CLI caller setup is shared across focused test files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only executable caller helper
/// ```
pub mod cli_runner;

/// Re-export the case setup helpers under the support module root.
/// What:
///     The corpus test calls the folder,
///     stand-in,
///     answer config and tiny package helpers through `support`;
///     the sibling modules keep their own names too.
/// Why:
///     One import path reaches the test layout helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './case_setup';
/// ```
pub use case_setup::{
    case_environment,
    make_owner_only_directory,
    prepare_case_directories,
    tiny_package_root,
    write_stand_in_config,
};

/// Re-export the record readers under the support module root.
/// What:
///     The corpus test calls the call,
///     file and log readers through `support`;
///     the sibling modules keep their own names too.
/// Why:
///     One import path reaches the record readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './records';
/// ```
pub use records::{
    file_record,
    list_log_files,
    read_calls,
};

/// Import JSON map and value types.
/// What:
///     `Map` builds record objects and `Value` holds parsed fixture data;
///     the sibling typed structs would duplicate every fixture field.
/// Why:
///     The corpus compares full JSON records field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use serde_json::{
    Map,
    Value,
};
/// Import filesystem and path types.
/// What:
///     `fs` reads the corpus file and creates the build scratch folder,
///     `Path` borrows a case folder and `PathBuf` owns joined paths;
///     the sibling `String` would lose path joining.
/// Why:
///     Corpus and case files live below known folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The material manifest bytes materialized into the tiny package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_MANIFEST = readFileSync('Cargo.toml.fixture', 'utf8');
/// ```
pub const SAMPLE_MANIFEST: &str = include_str!("material/Cargo.toml.fixture");

/// The material Rust source bytes materialized into the tiny package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_LIBRARY = readFileSync('library.rs.fixture', 'utf8');
/// ```
pub const SAMPLE_LIBRARY: &str = include_str!("material/library.rs.fixture");

/// What:
///  Read the committed reference corpus JSON.
/// Why:
///  The corpus is the durable TypeScript oracle for every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/guest-sanoid-coverage/cases.json', 'utf8'));
/// ```
pub fn fixture() -> Value {
    // What: `path` is the corpus file inside this crate's fixtures folder.
    // Why: Tests run from any working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // join(import.meta.dirname, '../fixtures/guest-sanoid-coverage/cases.json');
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("guest-sanoid-coverage")
        .join("cases.json");
    // What: Read the file bytes and parse them as JSON.
    // Why: A malformed corpus must fail the test loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.parse(readFileSync(path, 'utf8'));
    // ```
    let bytes: Vec<u8> = fs::read(path.as_path()).expect("the reference corpus is readable");
    return serde_json::from_slice(bytes.as_slice()).expect("the reference corpus is valid JSON");
}

/// What:
///  Borrow the case array of the corpus document.
/// Why:
///  Every reference test walks this list in file order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// document.cases;
/// ```
pub fn cases(document: &Value) -> &Vec<Value> {
    // What: `cases` borrows the required array field.
    // Why: A corpus without cases would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return document.cases;
    // ```
    return document["cases"]
        .as_array()
        .expect("the corpus holds a cases array");
}

/// What:
///  Read one required string field from a JSON object.
///  `value` and `key` are borrowed and the returned string borrows from the
///  value.
/// Why:
///  Case names and operations are plain strings in the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    // What: Borrow the string member or panic naming the missing field.
    // Why: A malformed corpus record must fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key];
    // ```
    return match value[key].as_str() {
        Some(text) => text,
        None => panic!("field {key} is a string"),
    };
}

/// What:
///  Read a JSON string array as owned words.
///  `value` is borrowed and the result owns copies of each word.
/// Why:
///  Argument arrays and marker lists become `Vec<String>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((word) => word);
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // What: `words` collects one owned copy per array item.
    // Why: The parser and runner take owned word lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [];
    // ```
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        words.push(item.as_str().expect("list item is a string").to_owned());
    }
    return words;
}

/// What:
///  Build a JSON object from ordered field pairs.
///  `pairs` is consumed into a new map.
/// Why:
///  Actual records keep the corpus field shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // What: `map` inserts each key and value in the given order.
    // Why: Record comparisons use this object shape.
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

/// What:
///  Locate the repository root above this crate.
///  The result owns the path because normalization keeps it while comparing.
/// Why:
///  Recipe arguments name files below the real checkout during tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
pub fn repository_root() -> PathBuf {
    // What: Walk three parents above `package/git-policy/cli.e2e`.
    // Why: The fixture names that folder `<repo>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(import.meta.dirname, '../../..');
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three parents above this crate")
        .to_path_buf();
}

/// What:
///  Create one disposable case folder under this crate's build folder.
///  The result removes the folder when dropped.
/// Why:
///  Scratch never goes under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(packageTarget, 'guest-snapshot-schedule-'));
/// ```
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    // What: `parent` is this crate's `target` folder.
    // Why: Temporary case folders stay inside the build folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(packageFolder, 'target');
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the target folder exists");
    // What: Create a name-prefixed disposable folder inside `target`.
    // Why: Each case gets its own folder and cleans it up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdtemp(join(parent, prefix));
    // ```
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("the disposable case folder is created");
}

/// What:
///  Replace every fixture placeholder in a borrowed text.
/// Why:
///  Case paths come from one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('<case>').join(caseDirectory);
/// ```
pub fn materialize_path_text(
    text: &str,
    case_directory: &Path,
) -> String {
    // What: `case_text` is the case folder's UTF-8 path text.
    // Why: Placeholder replacement uses path spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseText = String(caseDirectory);
    // ```
    let case_text: String = case_directory.to_string_lossy().into_owned();
    // What: Replace the case placeholder with the real folder path.
    // Why: The stand-in receives and records real disposable paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.split('<case>').join(caseText);
    // ```
    return text.replace("<case>", case_text.as_str());
}

/// What:
///  Replace disposable case,
///  default log and repository root paths with their
///  fixture placeholders.
/// Why:
///  Only those documented paths vary between capture runs and tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(defaultLogDir).join('<default-log-dir>').split(caseDir).join('<case>').split(repoRoot).join('<repo>');
/// ```
pub fn normalize_text(
    text: &str,
    case_directory: &Path,
    default_log_directory: &str,
) -> String {
    // What: `normalized` replaces the default log path, case path and repo root
    // in that order.
    // Why: The default log path sits inside the case folder in the tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let normalized = text.replaceAll(defaultLogDir, '<default-log-dir>');
    // normalized = normalized.replaceAll(caseDir, '<case>');
    // return normalized.replaceAll(repoRoot, '<repo>');
    // ```
    let case_text: String = case_directory.to_string_lossy().into_owned();
    let repo_text: String = repository_root().to_string_lossy().into_owned();
    let without_default: String = if default_log_directory.is_empty() {
        text.to_owned()
    } else {
        text.replace(default_log_directory, "<default-log-dir>")
    };
    let without_case: String = without_default.replace(case_text.as_str(), "<case>");
    return without_case.replace(repo_text.as_str(), "<repo>");
}

/// What:
///  Normalize every string inside a JSON value to fixture placeholders.
/// Why:
///  Calls and answers can contain disposable paths inside arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceStrings(value, caseDir, '<case>');
/// ```
pub fn normalize_value(
    value: &Value,
    case_directory: &Path,
    default_log_directory: &str,
) -> Value {
    // What: Walk the JSON tree and normalize every string leaf.
    // Why: Record fields keep the same shape while paths become placeholders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mapStrings(value, (text) => normalizeText(text));
    // ```
    match value {
        Value::String(text) => {
            return Value::String(normalize_text(
                text.as_str(),
                case_directory,
                default_log_directory,
            ));
        }
        Value::Array(items) => {
            let mut normalized_items: Vec<Value> = Vec::new();
            for item in items {
                normalized_items.push(normalize_value(item, case_directory, default_log_directory));
            }
            return Value::Array(normalized_items);
        }
        Value::Object(members) => {
            let mut normalized_members: Map<String, Value> = Map::new();
            for (key, item) in members {
                normalized_members.insert(
                    key.clone(),
                    normalize_value(item, case_directory, default_log_directory),
                );
            }
            return Value::Object(normalized_members);
        }
        _ => return value.clone(),
    }
}

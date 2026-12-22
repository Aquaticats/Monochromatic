//! What:
//!  Reading the committed install execution fixtures and normalizing captured
//!  text and JSON values.
//! Why:
//!  The Rust replay compares captured statuses,
//!  streams,
//!  repository state and recorded calls with the documented normalizations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture loading and normalization of install-execution cases
//! ```

/// Import the JSON value tree for fixture fields and normalized records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse and JSON.stringify
/// ```
use serde_json::Value;
/// Import `Path` and `PathBuf` for crate-relative fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `load_fixture` parses one committed fixture file under
///  `fixtures/install-execution`.
/// Why:
///  The captured TypeScript outputs are the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadFixture(name: string): unknown {
///   return JSON.parse(readFileSync(join(manifestDir, 'fixtures/install-execution', name), 'utf8'));
/// }
/// ```
pub fn load_fixture(name: &str) -> Value {
    // `path` joins the crate manifest directory,
    // the fixture folder and the file name.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("install-execution")
        .join(name);
    // `text` is the fixture file's UTF-8 text.
    let text: String =
        std::fs::read_to_string(path.as_path()).expect("the install execution fixture is readable");
    // `from_str` parses the JSON tree.
    return serde_json::from_str(text.as_str()).expect("the install execution fixture is JSON");
}

/// What:
///  `cases` borrows the fixture's `cases` array.
/// Why:
///  Every fixture holds one captured case per input and expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cases(fixture: unknown): unknown[] { return fixture.cases; }
/// ```
pub fn cases(fixture: &Value) -> &[Value] {
    // `cases_value` borrows the fixture's cases array.
    let cases_value: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the fixture holds a cases array");
    return cases_value.as_slice();
}

/// What:
///  `case_name` borrows one case's stable name.
/// Why:
///  Assertion messages name the captured case that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseName(item: unknown): string { return item.name; }
/// ```
pub fn case_name(item: &Value) -> &str {
    return item
        .get("name")
        .and_then(Value::as_str)
        .expect("the case has a string name");
}

/// What:
///  `case_input` borrows one case's input object.
/// Why:
///  Each operation reads its typed fields from the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseInput(item: unknown): unknown { return item.input; }
/// ```
pub fn case_input(item: &Value) -> &Value {
    return item.get("input").expect("the case holds an input");
}

/// What:
///  `case_expected` borrows one case's expected object.
/// Why:
///  Assertions compare produced records with this oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseExpected(item: unknown): unknown { return item.expected; }
/// ```
pub fn case_expected(item: &Value) -> &Value {
    return item
        .get("expected")
        .expect("the case holds an expected value");
}

/// What:
///  `string_field` reads one required string member.
/// Why:
///  Fixture names,
///  operation names and options are JSON strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringField(value: unknown, name: string): string { return value[name]; }
/// ```
pub fn string_field<'a>(
    value: &'a Value,
    name: &str,
) -> &'a str {
    return value
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("fixture field {name} is a string"));
}

/// What:
///  `string_list` reads a JSON array of strings into owned strings.
/// Why:
///  Arguments,
///  markers and expected path lists are string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringList(value: unknown): string[] { return value.map(String); }
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // `array` borrows the JSON array entries.
    let array: &Vec<Value> = value.as_array().expect("fixture field is a string array");
    // `items` owns each copied string.
    let mut items: Vec<String> = Vec::new();
    // `for` visits each JSON element once.
    for element in array {
        // `as_str` requires each element to be a string.
        let text: &str = element.as_str().expect("fixture array element is a string");
        // `to_owned` copies the string into the result.
        items.push(text.to_owned());
    }
    return items;
}

/// What:
///  `object_value` builds a JSON object from ordered name and value pairs.
/// Why:
///  Tests compare typed records as JSON without an implicit-unwrap JSON macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectValue(entries: [string, unknown][]): Record<string, unknown> {
///   return Object.fromEntries(entries);
/// }
/// ```
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    // `members` collects the object's named values.
    let mut members = serde_json::Map::new();
    // `for` inserts each pair in order.
    for (name, value) in entries {
        // `insert` stores the value under its name.
        members.insert(String::from(name), value);
    }
    return Value::Object(members);
}

/// What:
///  `normalize_hashes_in_line` replaces Git blob and short commit hashes in
///  one line with the documented placeholders.
/// Why:
///  Blob and commit abbreviations vary by repository content and commit time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeHashesInLine(line: string): string { ... }
/// ```
fn normalize_hashes_in_line(line: &str) -> String {
    // `with_index` replaces the two blob names of an index line.
    let with_index: String = match line.strip_prefix("index ") {
        Some(rest) => match rest.find(' ') {
            Some(space) if rest[..space].contains("..") => {
                format!("index <before-blob>..<after-blob>{}", &rest[space..])
            }
            _ => line.to_owned(),
        },
        None => line.to_owned(),
    };
    // `bracket` locates a short commit name in a `[main ...]` line.
    let Some(start) = with_index.find("[main ") else {
        return with_index;
    };
    // `close_offset` locates the closing bracket after that start.
    let Some(close_offset) = with_index[start..].find(']') else {
        return with_index;
    };
    // `close` is the closing bracket's byte offset in the line.
    let close: usize = start + close_offset;
    // `replaced` joins the prefix,
    // the commit placeholder and the remainder.
    let replaced: String = format!(
        "{}[main <commit>]{}",
        &with_index[..start],
        &with_index[close + 1..]
    );
    return replaced;
}

/// What:
///  `normalize_commit_duration` replaces the sample commit duration figures
///  with the documented placeholder.
/// Why:
///  The sample commit duration is a measured time,
///  not a fixed output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeCommitDuration(text: string): string {
///   return text.replace(/== the sample commit took \d+ ms/g, '== the sample commit took <milliseconds> ms');
/// }
/// ```
fn normalize_commit_duration(text: &str) -> String {
    // `marker` is the fixed prefix before the measured number.
    let marker: &str = "== the sample commit took ";
    // `result` builds the text with each duration replaced.
    let mut result: String = text.to_owned();
    // `search_from` advances past each replacement.
    let mut search_from: usize = 0;
    while let Some(relative) = result[search_from..].find(marker) {
        // `prefix_end` is the byte offset where the number begins.
        let prefix_end: usize = search_from + relative + marker.len();
        // `digits_end` scans the decimal digits of the duration.
        let mut digits_end: usize = prefix_end;
        while digits_end < result.len() && result.as_bytes()[digits_end].is_ascii_digit() {
            digits_end += 1;
        }
        if result[digits_end..].starts_with(" ms") {
            // `replaced` joins the text before the digits and the placeholder suffix.
            let replaced: String = format!(
                "{}<milliseconds>{}",
                &result[..prefix_end],
                &result[digits_end..]
            );
            result = replaced;
            search_from = prefix_end + "<milliseconds>".len();
            continue;
        }
        search_from = digits_end.max(prefix_end + 1);
    }
    return result;
}

/// What:
///  `normalize_text` applies every documented text normalization to one
///  captured or produced string.
/// Why:
///  Both the commands' strong output and rejection sentences need the same
///  stable comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeText(text: string, root: string, installerCwd: string): string { ... }
/// ```
pub fn normalize_text(
    text: &str,
    root: &str,
    installer_working_directory: &str,
) -> String {
    // `value` first replaces the installer working directory then the fixture root.
    let mut value: String = text.to_owned();
    if !installer_working_directory.is_empty() {
        value = value.replace(installer_working_directory, "<installer-working-directory>");
    }
    value = value.replace(root, "<root>");
    value = normalize_commit_duration(value.as_str());
    // `lines` rebuilds each line with hashes normalized.
    let mut lines: String = String::new();
    for line in value.split_inclusive('\n') {
        lines.push_str(normalize_hashes_in_line(line).as_str());
    }
    if lines.is_empty() && !value.is_empty() {
        lines = normalize_hashes_in_line(value.as_str());
    }
    value = lines;
    // `marker` is the start of the runtime start error detail.
    let marker: &str = "could not be run: ";
    match value.find(marker) {
        Some(index) => {
            // `prefix_end` keeps the start-error marker itself.
            let prefix_end: usize = index + marker.len();
            return format!("{}<start-error>", &value[..prefix_end]);
        }
        None => {
            return value;
        }
    }
}

/// What:
///  `normalize_json_value` recursively normalizes every string in a JSON value.
/// Why:
///  Captured records and recorded calls are compared as JSON trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeJsonValue(value: unknown, root: string, installerCwd: string): unknown { ... }
/// ```
pub fn normalize_json_value(
    value: &Value,
    root: &str,
    installer_working_directory: &str,
) -> Value {
    match value {
        Value::String(text) => {
            if text.starts_with("--since=") {
                return Value::String(String::from("--since=<journal-since>"));
            }
            return Value::String(normalize_text(
                text.as_str(),
                root,
                installer_working_directory,
            ));
        }
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_json_value(
                    item,
                    root,
                    installer_working_directory,
                ));
            }
            return Value::Array(normalized);
        }
        Value::Object(members) => {
            let mut normalized = serde_json::Map::new();
            for (name, item) in members {
                normalized.insert(
                    name.clone(),
                    normalize_json_value(item, root, installer_working_directory),
                );
            }
            return Value::Object(normalized);
        }
        _other => {
            return value.clone();
        }
    }
}

//! What:
//!  Path,
//!  elapsed-time and rejection normalization for concurrent image case replay.
//! Why:
//!  Disposable roots and random context suffixes vary per run,
//!  and Node stack frames are not reproduced by the Rust command;
//!  the corpus records only the normalized fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text.replaceAll(root, '<root>') ... parse error line
//! ```

/// Import filesystem reads for invocation records and scratch entries.
use std::fs;
/// Import borrowed and owned paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import JSON values for normalized records and reported errors.
use serde_json::{
    Map,
    Value,
};

/// Replace generated context folder names until the next path separator or delimiter.
///
/// What:
///  replaces `<marker><random suffix>` with one placeholder;
///  its sibling a fixed-size slice would cut a variable-length random suffix.
/// Why:
///  TempDir names carry random suffixes not recorded in the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(new RegExp(marker + '[^/\\\\\\s"\']+', 'g'), placeholder)
/// ```
fn replace_generated_contexts(
    text: &str,
    marker: &str,
    placeholder: &str,
) -> String {
    let mut result: String = String::new();
    let mut remaining: &str = text;
    loop {
        let marker_at: Option<usize> = remaining.find(marker);
        let position: usize = match marker_at {
            Some(found) => found,
            None => {
                result.push_str(remaining);
                break;
            }
        };
        result.push_str(&remaining[..position]);
        let after_marker: &str = &remaining[position + marker.len()..];
        let end_offset: usize = after_marker
            .char_indices()
            .find(|(_, character)| {
                return matches!(character, '/' | '\\' | '"' | '\'' | '\n' | '\r' | '\t')
                    || character.is_whitespace();
            })
            .map(|(offset, _)| return offset)
            .unwrap_or(after_marker.len());
        result.push_str(placeholder);
        remaining = &after_marker[end_offset..];
    }
    return result;
}

/// Normalize one text from a disposable case tree.
///
/// What:
///  replaces the case root with `<root>` and both generated build context paths with placeholders;
///  its sibling only replacing the root would leave random context suffixes.
/// Why:
///  captured texts and argument arrays never hold host-specific paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>').replace(/...base-[^/]+/g, '<base-context>')...
/// ```
pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let replaced_root: String = text.replace(root_text.as_str(), "<root>");
    let replaced_base: String = replace_generated_contexts(
        replaced_root.as_str(),
        "package/git-policy/cli/node_modules/.monochromatic/monochromatic-git-policy-cli-base-",
        "<base-context>",
    );
    return replace_generated_contexts(
        replaced_base.as_str(),
        "package/git-policy/cli/node_modules/.monochromatic/cli-git-e2e-native-",
        "<native-context>",
    );
}

/// Replace the numeric seconds in a built or found line with `<seconds>`.
///
/// What:
///  scans for ` in <digits> s` and substitutes the digits;
///  its sibling `str::replace` would also change numbers elsewhere in output.
/// Why:
///  elapsed seconds vary between runs while the line shape is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/ in \d+ s/g, ' in <seconds> s')
/// ```
pub fn normalize_elapsed_seconds(text: &str) -> String {
    let mut result: String = String::new();
    let mut remaining: &str = text;
    loop {
        let prefix_at: Option<usize> = remaining.find(" in ");
        let position: usize = match prefix_at {
            Some(found) => found,
            None => {
                result.push_str(remaining);
                break;
            }
        };
        result.push_str(&remaining[..position + 4]);
        let tail: &str = &remaining[position + 4..];
        let digit_length: usize = tail
            .bytes()
            .take_while(|byte| return byte.is_ascii_digit())
            .count();
        if digit_length > 0 && tail[digit_length..].starts_with(" s") {
            result.push_str("<seconds>");
            remaining = &tail[digit_length..];
        } else {
            remaining = tail;
        }
    }
    return result;
}

/// Normalize every string leaf inside one JSON value.
///
/// What:
///  applies `normalize_text` recursively to strings,
///  arrays and objects;
///  its sibling top-level replacement would miss nested argument arrays.
/// Why:
///  invocation records hold paths at several depths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeValue(value, root): Value { ... }
/// ```
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    if let Some(text) = value.as_str() {
        return Value::String(normalize_text(text, root));
    }
    if let Some(items) = value.as_array() {
        let normalized: Vec<Value> = items
            .iter()
            .map(|item| return normalize_value(item, root))
            .collect();
        return Value::Array(normalized);
    }
    if let Some(object) = value.as_object() {
        let mut rebuilt = Map::new();
        for (key, item) in object {
            rebuilt.insert(key.clone(), normalize_value(item, root));
        }
        return Value::Object(rebuilt);
    }
    return value.clone();
}

/// Read the recorded invocations of one case as normalized JSON values.
///
/// What:
///  parses each non-empty line of `standin/invocations.jsonl` and normalizes paths;
///  its sibling reading only total count would miss argument ordering.
/// Why:
///  each replay compares every recorded program call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(join(standinDir, 'invocations.jsonl'), 'utf8').split('\n').filter(Boolean).map(JSON.parse)
/// ```
pub fn read_invocations(
    root: &Path,
) -> Vec<Value> {
    let path: PathBuf = root.join("standin/invocations.jsonl");
    let text: String = fs::read_to_string(path).unwrap_or_default();
    let mut invocations: Vec<Value> = Vec::<Value>::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value =
            serde_json::from_str(line).expect("recorded invocation line is valid JSON");
        invocations.push(normalize_value(&parsed, root));
    }
    return invocations;
}

/// Parse the Rust binary's last `Name: message` report line.
///
/// What:
///  finds the last known error class prefix and returns the normalized name and message,
///  stripping the single newline `eprintln` added;
///  its sibling reading the first line would miss child stderr before the report.
/// Why:
///  captured rejection records compare error name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of ['NativeVerificationError', 'CargoMutantsToolingError', 'Error']) { ... }
/// ```
pub fn parse_report(
    stderr: &str,
    root: &Path,
) -> Option<Value> {
    let names: [&str; 3] = [
        "NativeVerificationError",
        "CargoMutantsToolingError",
        "Error",
    ];
    let mut chosen: Option<(usize, &str, usize)> = None;
    for name in names {
        let marker: String = format!("{name}: ");
        let mut search_from: usize = 0;
        while let Some(relative) = stderr[search_from..].find(marker.as_str()) {
            let found: usize = search_from + relative;
            let at_line_start: bool = found == 0 || stderr.as_bytes()[found - 1] == b'\n';
            if at_line_start {
                let better: bool = match chosen {
                    Some((best, _, _)) => found > best,
                    None => true,
                };
                if better {
                    chosen = Some((found, name, marker.len()));
                }
            }
            search_from = found + 1;
        }
    }
    let (start, name, marker_length) = chosen?;
    let rest: &str = &stderr[start + marker_length..];
    let message: &str = match rest.strip_suffix('\n') {
        Some(stripped) => stripped,
        None => rest,
    };
    let mut report = Map::new();
    report.insert(String::from("name"), Value::String(String::from(name)));
    report.insert(
        String::from("message"),
        Value::String(normalize_text(message, root)),
    );
    return Some(Value::Object(report));
}

/// List the scratch folder's remaining entries after one case.
///
/// What:
///  reads directory names under the package scratch base and sorts them;
///  its sibling checking only existence would hide leaked context folders.
/// Why:
///  every generated context must be removed when the action returns or fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(scratchBase).sort()
/// ```
pub fn scratch_entries(
    root: &Path,
) -> Vec<String> {
    let scratch_base: PathBuf = root
        .join("package/git-policy/cli/node_modules/.monochromatic");
    let mut names: Vec<String> = Vec::<String>::new();
    if let Ok(entries) = fs::read_dir(scratch_base.as_path()) {
        for entry_result in entries {
            if let Ok(entry) = entry_result {
                names.push(normalize_text(
                    entry.file_name().to_string_lossy().as_ref(),
                    root,
                ));
            }
        }
    }
    names.sort();
    return names;
}

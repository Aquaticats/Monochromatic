//! What:
//!  The documented normalizations of the gate assembly corpus applied to live binary output.
//! Why:
//!  Disposable paths and random names differ on each run,
//!  and concurrent container and metadata calls have no promised arrival order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! text.replaceAll(root, '<root>').replaceAll(runId, '<run-id>');
//! ```

use std::path::{
    Path,
    PathBuf,
};

use serde_json::{
    Map,
    Value,
};

use crate::fixture::{
    find_evidence,
    read_calls,
    read_evidence_files,
};

/// The ordered path and identifier replacements of one run.
pub struct Normalization {
    /// Pairs to replace in output,
    /// arguments,
    /// evidence and Containerfile text.
    replacements: Vec<(String, String)>,
}

/// Read the argument texts of one recorded call.
fn call_arguments(call: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in call["args"].as_array().expect("call args is an array") {
        words.push(item.as_str().expect("call arg is a string").to_owned());
    }
    return words;
}

/// The context path one podman build call names,
/// and whether it is the base build.
fn build_context(call: &Value) -> Option<(String, bool)> {
    if call["program"].as_str() != Some("podman") {
        return None;
    }
    let words: Vec<String> = call_arguments(call);
    if words.first().map(String::as_str) != Some("build") {
        return None;
    }
    let context: String = words.last().cloned().unwrap_or_default();
    let is_base: bool = words.iter().any(|word| return word == "--file");
    return Some((context, is_base));
}

/// Build the normalization for one run from its root,
/// raw calls and evidence directory.
pub fn normalization_for(
    root: &Path,
    raw_calls: &[Value],
    evidence: Option<&(PathBuf, String)>,
) -> Normalization {
    let mut replacements: Vec<(String, String)> = Vec::new();
    if let Some((evidence_path, _name)) = evidence {
        replacements.push((
            evidence_path.to_string_lossy().into_owned(),
            String::from("<evidence>"),
        ));
    }
    let mut base_context: Option<String> = None;
    let mut test_context: Option<String> = None;
    for call in raw_calls {
        if let Some((context, is_base)) = build_context(call) {
            if is_base && base_context.is_none() {
                base_context = Some(context.clone());
            }
            if !is_base && test_context.is_none() {
                test_context = Some(context);
            }
        }
    }
    if let Some(path) = base_context {
        replacements.push((path, String::from("<base-context>")));
    }
    if let Some(path) = test_context {
        replacements.push((path, String::from("<context>")));
    }
    replacements.push((
        root.to_string_lossy().into_owned(),
        String::from("<root>"),
    ));
    if let Some((_path, run_id)) = evidence {
        replacements.push((run_id.clone(), String::from("<run-id>")));
    }
    return Normalization {
        replacements,
    };
}

impl Normalization {
    /// Apply every replacement in order to one text.
    pub fn apply(
        &self,
        text: &str
    ) -> String {
        let mut result: String = String::from(text);
        for (from, to) in &self.replacements {
            result = result.replace(from.as_str(), to.as_str());
        }
        let marker: &str = "not-json (";
        if let Some(index) = result.find(marker) {
            let inside_start: usize = index + marker.len();
            if let Some(end_offset) = result[inside_start..].find(')') {
                let suffix_start: usize = inside_start + end_offset;
                result = format!(
                    "{}<json-error>{}",
                    &result[..inside_start],
                    &result[suffix_start..]
                );
            }
        }
        return result;
    }
}

/// The sort key of one concurrent suite or Clippy container run or removal call.
fn container_call_key(call: &Value) -> Option<i32> {
    if call["program"].as_str() != Some("podman") {
        return None;
    }
    let words: Vec<String> = call_arguments(call);
    let command: &str = words.first().map(String::as_str).unwrap_or("");
    let mut cid: String = String::new();
    for (index, word) in words.iter().enumerate() {
        if word == "--cidfile" {
            cid = words.get(index + 1).cloned().unwrap_or_default();
        }
    }
    let file_name: String = Path::new(cid.as_str())
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let is_suite: bool = file_name == "suite.cid";
    if command == "run" {
        return Some(if is_suite { 0 } else { 1 });
    }
    if command == "rm" {
        return Some(if is_suite { 2 } else { 3 });
    }
    return None;
}

/// Whether one call is a concurrent dependency stand-in metadata query.
fn is_stand_in_metadata(call: &Value) -> bool {
    if call["program"].as_str() != Some("cargo") {
        return false;
    }
    let words: Vec<String> = call_arguments(call);
    return words.first().map(String::as_str) == Some("metadata")
        && words.iter().any(|word| return word == "--no-deps");
}

/// Answer the manifest path one metadata call names.
fn manifest_path_of(call: &Value) -> String {
    let words: Vec<String> = call_arguments(call);
    for (index, word) in words.iter().enumerate() {
        if word == "--manifest-path" {
            return words.get(index + 1).cloned().unwrap_or_default();
        }
    }
    return String::new();
}

/// Sort the concurrent call blocks into the corpus order.
pub fn sort_call_blocks(calls: &mut [Value]) {
    let mut index: usize = 0;
    while index < calls.len() {
        if is_stand_in_metadata(&calls[index]) {
            let mut end: usize = index;
            while end < calls.len() && is_stand_in_metadata(&calls[end]) {
                end += 1;
            }
            calls[index..end].sort_by(|left, right| {
                return manifest_path_of(left).cmp(&manifest_path_of(right));
            });
            index = end;
            continue;
        }
        if container_call_key(&calls[index]).is_some() {
            let mut end: usize = index;
            while end < calls.len() && container_call_key(&calls[end]).is_some() {
                end += 1;
            }
            calls[index..end].sort_by(|left, right| {
                return container_call_key(left).cmp(&container_call_key(right));
            });
            index = end;
            continue;
        }
        index += 1;
    }
}

/// Normalize the recorded calls and place concurrent blocks in corpus order.
pub fn normalize_calls(
    raw_calls: &[Value],
    normalization: &Normalization,
) -> Vec<Value> {
    let mut calls: Vec<Value> = Vec::new();
    for call in raw_calls {
        let mut object = Map::new();
        object.insert(
            String::from("program"),
            call["program"].clone(),
        );
        let mut args: Vec<Value> = Vec::new();
        for word in call_arguments(call) {
            args.push(Value::String(normalization.apply(word.as_str())));
        }
        object.insert(String::from("args"), Value::Array(args));
        let tmpdir: Value = match call.get("tmpdir") {
            Some(Value::String(text)) => Value::String(normalization.apply(text.as_str())),
            Some(other) => other.clone(),
            None => Value::Null,
        };
        object.insert(String::from("tmpdir"), tmpdir);
        if let Some(containerfile) = call.get("containerfile") {
            let value: Value = match containerfile {
                Value::String(text) => Value::String(normalization.apply(text.as_str())),
                other => other.clone(),
            };
            object.insert(String::from("containerfile"), value);
        }
        calls.push(Value::Object(object));
    }
    sort_call_blocks(&mut calls);
    return calls;
}

/// The order key of one concurrent container identity or ID line.
fn identity_line_key(line: &str) -> Option<i32> {
    if line.starts_with("Gate container suite: name ") {
        return Some(0);
    }
    if line.starts_with("Gate container clippy: name ") {
        return Some(1);
    }
    if line.starts_with("Gate container suite: ID ") {
        return Some(2);
    }
    if line.starts_with("Gate container clippy: ID ") {
        return Some(3);
    }
    return None;
}

/// Split one stream into lines the way the capture did.
pub fn output_lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let without_tail: &str = text.strip_suffix('\n').unwrap_or(text);
    let mut lines: Vec<String> = Vec::new();
    for line in without_tail.split('\n') {
        lines.push(line.to_owned());
    }
    return lines;
}

/// Normalize standard output lines and order concurrent identity lines.
pub fn normalize_stdout(
    text: &str,
    normalization: &Normalization,
) -> Vec<Value> {
    let mut lines: Vec<String> = Vec::new();
    for line in output_lines(text) {
        lines.push(normalization.apply(line.as_str()));
    }
    let mut index: usize = 0;
    while index < lines.len() {
        if identity_line_key(lines[index].as_str()).is_some() {
            let mut end: usize = index;
            while end < lines.len() && identity_line_key(lines[end].as_str()).is_some() {
                end += 1;
            }
            lines[index..end].sort_by(|left, right| {
                return identity_line_key(left.as_str()).cmp(&identity_line_key(right.as_str()));
            });
            index = end;
            continue;
        }
        index += 1;
    }
    let mut values: Vec<Value> = Vec::new();
    for line in lines {
        values.push(Value::String(line));
    }
    return values;
}

/// Normalize standard error lines without reordering them.
pub fn normalize_stderr(
    text: &str,
    normalization: &Normalization,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in output_lines(text) {
        lines.push(normalization.apply(line.as_str()));
    }
    return lines;
}

/// Read the evidence files and normalize their text into the captured map value.
pub fn normalize_evidence(
    evidence: Option<&(PathBuf, String)>,
    normalization: &Normalization,
) -> Value {
    let (evidence_path, _name) = match evidence {
        Some(found) => found,
        None => return Value::Null,
    };
    let mut object = Map::new();
    for (name, text) in read_evidence_files(evidence_path.as_path()) {
        object.insert(
            name,
            Value::String(normalization.apply(text.as_str())),
        );
    }
    return Value::Object(object);
}

/// Collect the evidence and raw calls of one case and its normalization.
pub fn collect_run(
    root: &Path
) -> (Vec<Value>, Normalization, Option<(PathBuf, String)>) {
    let evidence: Option<(PathBuf, String)> = find_evidence(root);
    let raw_calls: Vec<Value> = read_calls(root);
    let normalization: Normalization = normalization_for(root, raw_calls.as_slice(), evidence.as_ref());
    return (raw_calls, normalization, evidence);
}

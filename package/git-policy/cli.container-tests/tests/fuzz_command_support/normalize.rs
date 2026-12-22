//! What:
//!  Normalization and serialization helpers for the fuzz command fixture replays.
//! Why:
//!  The captured corpus replaces disposable paths,
//!  host base image fields and logger diagnostics,
//!  so the Rust replay applies the same documented transformations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text.replaceAll(root, '<root>'); // ... replaceAll(image, '<base-image>')
//! ```

use serde::{
    Deserialize,
    Serialize,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

pub const IMAGE_REFERENCES: [&str; 3] = [
    "docker.io/cachyos/cachyos-v4:latest",
    "docker.io/cachyos/cachyos-v3:latest",
    "docker.io/cachyos/cachyos:latest",
];
const STAND_IN_IMAGE_ID: &str =
    "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const STAND_IN_IMAGE_DIGITS: &str =
    "1111111111111111111111111111111111111111111111111111111111111111";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InvocationRecord {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct EvidenceRow {
    pub path: String,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NormalizeContext {
    pub root: PathBuf,
    pub context_path: Option<PathBuf>,
    pub evidence_path: Option<PathBuf>,
}

pub fn normalize_stream_ending(text: &str) -> String {
    return text.trim_end_matches('\n').to_string();
}

pub fn normalize_logger_lines(text: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        let is_logger = line.starts_with("[debug] ")
            || line.starts_with("[info] ")
            || line.starts_with("[warn] ")
            || line.starts_with("[error] ");
        if is_logger && line.contains("] [") {
            continue;
        }
        kept.push(line);
    }
    return kept.join("\n");
}

fn normalize_base_lines(text: &str) -> String {
    let mut kept: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if line.starts_with("Base image ") {
            kept.push(String::from("Base image <base-image> (<base-id>): <reason>"));
        } else {
            kept.push(line.to_string());
        }
    }
    return kept.join("\n");
}

pub fn normalize_text(
    text: &str,
    context: &NormalizeContext,
) -> String {
    let mut result: String = text.to_string();
    if let Some(context_path) = context.context_path.as_ref() {
        result = result.replace(
            context_path.to_string_lossy().as_ref(),
            "<context>",
        );
    }
    if let Some(evidence_path) = context.evidence_path.as_ref() {
        result = result.replace(
            evidence_path.to_string_lossy().as_ref(),
            "<evidence>",
        );
    }
    result = result.replace(context.root.to_string_lossy().as_ref(), "<root>");
    result = result.replace(STAND_IN_IMAGE_DIGITS, "<base-id>");
    result = result.replace(STAND_IN_IMAGE_ID, "<base-id>");
    result = normalize_base_lines(result.as_str());
    for reference in IMAGE_REFERENCES {
        result = result.replace(reference, "<base-image>");
    }
    return result;
}

pub fn normalize_manifest(content: &str) -> String {
    let mut value: serde_json::Value = match serde_json::from_str(content) {
        Ok(parsed) => parsed,
        Err(error) => panic!("manifest is JSON: {error}"),
    };
    if let Some(object) = value.as_object_mut() {
        object.insert(
            String::from("baseImage"),
            serde_json::Value::from("<base-image>"),
        );
        object.insert(
            String::from("baseImageId"),
            serde_json::Value::from("<base-id>"),
        );
    }
    let rendered: String = serde_json::to_string_pretty(&value)
        .expect("the manifest rewrites to JSON");
    return format!("{rendered}\n");
}

pub fn normalize_stderr(
    text: &str,
    context: &NormalizeContext,
) -> String {
    let no_logger: String = normalize_logger_lines(text);
    let replaced: String = normalize_text(no_logger.as_str(), context);
    return normalize_stream_ending(replaced.as_str());
}

fn collect_rows(
    root: &Path,
    folder: &Path,
    context: &NormalizeContext,
    rows: &mut Vec<EvidenceRow>,
) {
    let mut names: Vec<String> = Vec::new();
    let entries = fs::read_dir(folder).expect("evidence folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("evidence entry is readable");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        let full = folder.join(name.as_str());
        let relative = full
            .strip_prefix(root)
            .expect("evidence path is below root")
            .to_string_lossy()
            .replace('\\', "/");
        let metadata = fs::metadata(&full).expect("evidence metadata is readable");
        if metadata.is_dir() {
            rows.push(EvidenceRow {
                path: relative,
                kind: "directory",
                content: None,
            });
            collect_rows(root, full.as_path(), context, rows);
        } else {
            let text = fs::read_to_string(&full).expect("evidence file is UTF-8 text");
            let mut normalized = normalize_text(text.as_str(), context);
            if relative == "manifest.json" {
                normalized = normalize_manifest(normalized.as_str());
            }
            rows.push(EvidenceRow {
                path: relative,
                kind: "file",
                content: Some(normalized),
            });
        }
    }
}

pub fn walk_evidence(
    root: &Path,
    context: &NormalizeContext,
) -> Vec<EvidenceRow> {
    let mut rows: Vec<EvidenceRow> = Vec::new();
    collect_rows(root, root, context, &mut rows);
    return rows;
}

pub fn canonicalize_compile_copies(invocations: Vec<InvocationRecord>) -> Vec<InvocationRecord> {
    let mut output: Vec<InvocationRecord> = Vec::new();
    let mut batch: Vec<InvocationRecord> = Vec::new();
    for invocation in invocations {
        let is_compile_copy = invocation.program == "podman"
            && invocation.args.first().map(String::as_str) == Some("cp")
            && invocation
                .args
                .get(1)
                .map(|argument| return argument.contains(":/work/build/"))
                .unwrap_or(false);
        if is_compile_copy {
            batch.push(invocation);
        } else {
            batch.sort_by(|left, right| {
                return left.args.get(1).cmp(&right.args.get(1));
            });
            output.append(&mut batch);
            output.push(invocation);
        }
    }
    batch.sort_by(|left, right| {
        return left.args.get(1).cmp(&right.args.get(1));
    });
    output.append(&mut batch);
    return output;
}

pub fn read_invocations(
    state: &Path,
    context: &NormalizeContext,
) -> Vec<InvocationRecord> {
    let path: PathBuf = state.join("invocations.jsonl");
    let text: String = fs::read_to_string(path).unwrap_or_default();
    let mut records: Vec<InvocationRecord> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: InvocationRecord = match serde_json::from_str(line) {
            Ok(record) => record,
            Err(error) => panic!("invocation record is JSON: {error}"),
        };
        let mut normalized_args: Vec<String> = Vec::new();
        for argument in parsed.args {
            normalized_args.push(normalize_text(argument.as_str(), context));
        }
        records.push(InvocationRecord {
            program: parsed.program,
            args: normalized_args,
            cwd: normalize_text(parsed.cwd.as_str(), context),
        });
    }
    return canonicalize_compile_copies(records);
}

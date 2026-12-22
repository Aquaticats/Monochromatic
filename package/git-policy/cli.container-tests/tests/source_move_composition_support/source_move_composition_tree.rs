//! What:
//!  Snapshots a disposable fixture tree and normalizes its root and commit hashes.
//! Why:
//!  Captured outcomes hold file bytes,
//!  link targets and directory entries with only
//!  the fixture root and forty-character commit hashes normalized.

/// Import filesystem operations.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import JSON values.
use serde_json::Value;

/// Build the JSON object one tree snapshot entry needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'file', text } | { kind: 'link', target } | { kind: 'dir' }
/// ```
fn snapshot_kind(
    kind: &str,
    field: Option<(&str, String)>,
) -> Value {
    // The object fields in insertion order.
    let mut map = serde_json::Map::new();
    map.insert("kind".to_string(), Value::String(kind.to_string()));
    if let Some((name, text)) = field {
        map.insert(name.to_string(), Value::String(text));
    }
    return Value::Object(map);
}

/// Snapshot every file,
/// directory and symlink under one disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: { kind, text?, target? } }
/// ```
fn snapshot_entries(
    root: &Path,
    dir: &Path,
    entries: &mut serde_json::Map<String, Value>,
) {
    // The directory's entry names in sorted order.
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("snapshot directory is readable")
        .map(|entry| {
            return entry
                .expect("snapshot entry is readable")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    names.sort();
    for name in names {
        if dir == root && (name == ".git" || name.starts_with(".sterile-")) {
            continue;
        }
        // The entry's full path.
        let full: PathBuf = dir.join(name.as_str());
        // The entry's path relative to the root.
        let rel: String = full
            .strip_prefix(root)
            .expect("entry stands under root")
            .to_string_lossy()
            .replace('\\', "/");
        // The entry's metadata without following symlinks.
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata is readable");
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            // The link's target spelling.
            let target: String = fs::read_link(full.as_path())
                .expect("symlink target is readable")
                .to_string_lossy()
                .into_owned();
            entries.insert(rel, snapshot_kind("link", Some(("target", target))));
        } else if file_type.is_dir() {
            entries.insert(rel, snapshot_kind("dir", None));
            snapshot_entries(root, full.as_path(), entries);
        } else if file_type.is_file() {
            // The file's whole text.
            let bytes: Vec<u8> = fs::read(full.as_path()).expect("snapshot file is readable");
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            entries.insert(rel, snapshot_kind("file", Some(("text", text))));
        } else {
            entries.insert(rel, snapshot_kind("other", None));
        }
    }
}

/// Snapshot one disposable tree as a JSON object keyed by relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot(root);
/// ```
pub fn snapshot_tree(root: &Path) -> Value {
    // Every entry keyed by its relative path.
    let mut entries = serde_json::Map::new();
    snapshot_entries(root, root, &mut entries);
    return Value::Object(entries);
}

/// Whether one byte may belong to a JavaScript word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_]/.test(character);
/// ```
fn is_word_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'_';
}

/// Whether one byte is a lowercase hexadecimal digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9a-f]/.test(character);
/// ```
fn is_lower_hex(byte: u8) -> bool {
    return matches!(byte, b'0'..=b'9' | b'a'..=b'f');
}

/// Replace root paths and forty-character lowercase commit hashes in one string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>').replace(/\b[0-9a-f]{40}\b/g, '<hash>');
/// ```
fn normalize_text(
    text: &str,
    root: &str,
) -> String {
    // The root-replaced text before hash normalization.
    let replaced: String = if root.is_empty() {
        text.to_string()
    } else {
        text.replace(root, "<root>")
    };
    // The bytes of the root-replaced text.
    let bytes: &[u8] = replaced.as_bytes();
    // The normalized output built in one pass.
    let mut out: String = String::new();
    // The byte position being read.
    let mut at: usize = 0;
    while at < bytes.len() {
        // Whether a word boundary stands before this byte.
        let boundary_before: bool = at == 0 || !is_word_byte(bytes[at - 1]);
        if boundary_before && at + 40 <= bytes.len() {
            // Whether this run is exactly forty lowercase hex digits.
            let mut is_hash: bool = bytes[at..at + 40]
                .iter()
                .all(|byte| return is_lower_hex(*byte));
            if is_hash && at + 40 < bytes.len() && is_word_byte(bytes[at + 40]) {
                is_hash = false;
            }
            if is_hash {
                out.push_str("<hash>");
                at += 40;
                continue;
            }
        }
        // The next character copied unchanged.
        let character: char = replaced[at..]
            .chars()
            .next()
            .expect("at stands before a character");
        out.push(character);
        at += character.len_utf8();
    }
    return out;
}

/// Normalize every string field of one JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeValue(value, root);
/// ```
pub fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), root)),
        Value::Array(items) => {
            return Value::Array(
                items
                    .iter()
                    .map(|item| return normalize_value(item, root))
                    .collect(),
            );
        }
        Value::Object(map) => {
            // The converted object.
            let mut converted = serde_json::Map::new();
            for (key, item) in map {
                converted.insert(key.clone(), normalize_value(item, root));
            }
            return Value::Object(converted);
        }
        other => other.clone(),
    };
}

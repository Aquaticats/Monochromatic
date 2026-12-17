//! What:
//! Reads one rule file as `.jsonc` and keeps a line and column for every value and key.
//! Why:
//! Every mistake names its file and line,
//! and the rule reader needs positions without rescanning the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadRuleSource(path: string): { root?: JsonNode; mistake?: Mistake };
//! ```

/// Imports a dependency this module uses.
use std::path::PathBuf;

/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::JsoncKind;
/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::JsoncSpans;
/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::JsoncValue;
/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::jsonc_position_at;
/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::parse_jsonc_with_spans;
/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::value::JsoncEntry;
/// Imports a dependency this module uses.
use monochromatic_jsonc_edit::value::JsoncKey;

/// What:
/// Where one value or key begins:
/// a file read order number,
/// a one-based line and column.
/// Why:
/// Mistakes are collected across files and rendered with the file path in read order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Place {
    /// What the `file` field holds.
    pub file: usize,
    /// What the `line` field holds.
    pub line: usize,
    /// What the `column` field holds.
    pub column: usize,
}

/// What:
/// One reported rule-file problem before its path is attached.
/// Why:
/// The compiler collects every mistake,
/// and the state file remembers which files were already reported.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Mistake {
    /// What the `place` field holds.
    pub place: Place,
    /// What the `message` field holds.
    pub message: String,
}

/// What:
/// The path and content hash of one rule file.
/// Why:
/// A mistake is reported again when its file changes,
/// so the hash is kept beside the path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceMeta {
    /// What the `path` field holds.
    pub path: PathBuf,
    /// What the `hash` field holds.
    pub hash: u64,
}

/// What:
/// One parsed `.jsonc` value with a position on every node and key.
/// Why:
/// The rule parser reports the exact place of an unknown key,
/// bad pattern or duplicate name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsonNode {
    /// What the `place` field holds.
    pub place: Place,
    /// What the `kind` field holds.
    pub kind: NodeKind,
}

/// What:
/// The JSON shape of a rule file node.
/// Why:
/// Only strings,
/// booleans and containers matter to rules;
/// numbers are recognized to report their type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NodeKind {
    /// The `Text` variant.
    Text(
        /// The decoded string.
        String,
    ),
    /// The `Boolean` variant.
    Boolean(
        /// The truth value.
        bool,
    ),
    /// The `Null` variant.
    Null,
    /// The `Number` variant.
    Number,
    /// The `Array` variant.
    Array(
        /// Elements in source order.
        Vec<JsonNode>,
    ),
    /// The `Record` variant.
    Record(
        /// Members in source order.
        Vec<EntryNode>,
    ),
}

/// What:
/// One key and value of a JSON object,
/// in source order.
/// Why:
/// Duplicate keys are visible in source order so the first rule name read keeps it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntryNode {
    /// What the `key_place` field holds.
    pub key_place: Place,
    /// What the `key` field holds.
    pub key: String,
    /// What the `value` field holds.
    pub value: JsonNode,
}

/// What:
/// What loading one file produced.
/// Why:
/// A broken file has metadata for state reporting but no tree,
/// so it is off as a whole.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadedSource {
    /// What the `meta` field holds.
    pub meta: SourceMeta,
    /// What the `root` field holds.
    pub root: Option<JsonNode>,
    /// What the `mistakes` field holds.
    pub mistakes: Vec<Mistake>,
}

/// What:
/// A small stable hash of a file's bytes for the reported-mistake state.
/// Why:
/// The state only needs to answer whether the file changed;
/// it never stores the typed line.
pub fn content_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    return hash;
}

/// What:
/// Parses one rule file,
/// returning its tree or its file-level mistake.
/// Why:
/// A file that is not valid `.jsonc`,
/// is not an object,
/// or holds an unpaired surrogate is off as a whole.
pub fn load_source(
    file_index: usize,
    path: PathBuf,
    source: String,
) -> LoadedSource {
    let hash: u64 = content_hash(source.as_bytes());
    let meta: SourceMeta = SourceMeta {
        path,
        hash,
    };
    let parsed = match parse_jsonc_with_spans(&source) {
        Ok(spanned) => spanned,
        Err(error) => {
            let position = jsonc_position_at(&source, error.offset);
            return LoadedSource {
                meta,
                root: None,
                mistakes: vec![Mistake {
                    place: Place {
                        file: file_index,
                        line: position.line,
                        column: position.column,
                    },
                    message: format!("not valid .jsonc: {}", error.message),
                }],
            };
        }
    };
    let mut value_cursor: usize = 0;
    let mut key_cursor: usize = 0;
    let root_result = convert_node(
        &parsed.value,
        &parsed.spans,
        &source,
        file_index,
        &mut value_cursor,
        &mut key_cursor,
    );
    match root_result {
        Ok(root) => {
            if !matches!(root.kind, NodeKind::Record { .. }) {
                return LoadedSource {
                    meta,
                    root: None,
                    mistakes: vec![Mistake {
                        place: root.place,
                        message: String::from("rule file must hold a JSON object"),
                    }],
                };
            }
            return LoadedSource {
                meta,
                root: Some(root),
                mistakes: Vec::new(),
            };
        }
        Err(mistake) => {
            return LoadedSource {
                meta,
                root: None,
                mistakes: vec![mistake],
            };
        }
    }
}

/// What:
/// Converts one JSONC value into the positioned tree,
/// advancing the span cursors in document order.
/// Why:
/// The JSONC crate records spans pre-order;
/// one cursor per list reads each node's span without lookup.
fn convert_node(
    value: &JsoncValue,
    spans: &JsoncSpans,
    source: &str,
    file_index: usize,
    value_cursor: &mut usize,
    key_cursor: &mut usize,
) -> Result<JsonNode, Mistake> {
    let span = spans.values[*value_cursor];
    *value_cursor += 1;
    let place: Place = Place {
        file: file_index,
        line: span.start.line,
        column: span.start.column,
    };
    let kind: NodeKind = match &value.kind {
        JsoncKind::Text {
            units,
            ..
        } => {
            let text: String = monochromatic_jsonc_edit::text_units::units_to_string(units)
                .map_err(|_| {
                    return Mistake {
                        place: place.clone(),
                        message: String::from("string holds an unpaired surrogate"),
                    };
                })?;
            NodeKind::Text(text)
        }
        JsoncKind::Number {
            ..
        } => NodeKind::Number,
        JsoncKind::Boolean {
            value: flag,
        } => NodeKind::Boolean(*flag),
        JsoncKind::Null => NodeKind::Null,
        JsoncKind::Array {
            elements,
        } => {
            let mut children: Vec<JsonNode> = Vec::with_capacity(elements.len());
            for element in elements {
                children.push(convert_node(
                    element,
                    spans,
                    source,
                    file_index,
                    value_cursor,
                    key_cursor,
                )?);
            }
            NodeKind::Array(children)
        }
        JsoncKind::Record {
            entries,
        } => {
            let mut members: Vec<EntryNode> = Vec::with_capacity(entries.len());
            for entry in entries {
                members.push(convert_entry(
                    entry,
                    spans,
                    source,
                    file_index,
                    value_cursor,
                    key_cursor,
                )?);
            }
            NodeKind::Record(members)
        }
    };
    return Ok(JsonNode {
        place,
        kind,
    });
}

/// What:
/// Converts one object member,
/// reading its key span and then its value span.
/// Why:
/// A key with an unpaired surrogate cannot be a rule or string name and is reported at the key.
fn convert_entry(
    entry: &JsoncEntry,
    spans: &JsoncSpans,
    source: &str,
    file_index: usize,
    value_cursor: &mut usize,
    key_cursor: &mut usize,
) -> Result<EntryNode, Mistake> {
    let key_span = spans.keys[*key_cursor];
    *key_cursor += 1;
    let key_place: Place = Place {
        file: file_index,
        line: key_span.start.line,
        column: key_span.start.column,
    };
    let key: String = key_text(&entry.key).map_err(|_| {
        return Mistake {
            place: key_place.clone(),
            message: String::from("key holds an unpaired surrogate"),
        };
    })?;
    let value: JsonNode = convert_node(
        &entry.value,
        spans,
        source,
        file_index,
        value_cursor,
        key_cursor,
    )?;
    return Ok(EntryNode {
        key_place,
        key,
        value,
    });
}

/// What:
/// Decodes an object key from its UTF-16 units.
/// Why:
/// A key that holds an unpaired surrogate cannot be represented in Rust text.
fn key_text(key: &JsoncKey) -> Result<String, bool> {
    return monochromatic_jsonc_edit::text_units::units_to_string(&key.units)
        .map_err(|_| return false);
}

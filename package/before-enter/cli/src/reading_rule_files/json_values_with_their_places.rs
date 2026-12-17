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

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Each file keeps its path,
/// so a mistake can still name the file after it was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the kinds of value in a `.jsonc` file.
/// What:
/// `monochromatic_jsonc_edit` is the `.jsonc` library of this repository,
/// with a twin for TS.
/// It keeps comments and the exact spelling of everything,
/// because it is made for changing files that people write.
/// `JsoncKind` is the value itself:
/// text,
/// number,
/// list,
/// object and so on.
/// Why:
/// Each kind is turned into a `NodeKind`,
/// which keeps only what rules can use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsonc } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::JsoncKind;

/// Import the places of everything in a `.jsonc` file.
/// What:
/// `JsoncSpans` is the part of the library that lists where each value and each key was written.
/// They are plain lists,
/// in the order in which the file is read from top to bottom.
/// Why:
/// The parser lists all places in one table,
/// which is walked in step with the values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncSpans = { values: Span[]; keys: Span[] };
/// ```
use monochromatic_jsonc_edit::JsoncSpans;

/// Import one value of a `.jsonc` file.
/// What:
/// `JsoncValue` is a value together with the comment that belongs to it.
/// Why:
/// This is what becomes a `JsonNode`,
/// one value at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsonc } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::JsoncValue;

/// Import the way from a byte to a line.
/// What:
/// `jsonc_position_at` counts the line ends in front of a byte and gives a line and a column,
/// both starting at 1.
/// Why:
/// A file with broken syntax gives only a byte offset,
/// and the person needs a line to look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = source.slice(0, offset).split('\n').length;
/// ```
use monochromatic_jsonc_edit::jsonc_position_at;

/// Import the `.jsonc` parser that remembers places.
/// What:
/// `parse_jsonc_with_spans` reads a whole file and also gives the place of every value.
/// Its sibling `parse_jsonc` gives only the values.
/// Why:
/// Every mistake in a rule is reported with its line,
/// and `JSON.parse` and its kind throw the places away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseTree } from 'jsonc-parser';
/// ```
use monochromatic_jsonc_edit::parse_jsonc_with_spans;

/// Import one key with its value.
/// What:
/// `JsoncEntry` is one pair of an object.
/// An object is a list of these and not a table,
/// so a key that stands there twice is still seen twice.
/// Why:
/// Each pair of an object becomes an `EntryNode`,
/// with the place of its key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncEntry = { key: JsoncKey; value: JsoncValue };
/// ```
use monochromatic_jsonc_edit::value::JsoncEntry;

/// Import the key of such a pair.
/// What:
/// `JsoncKey` holds the key as the numbers JSON defines text by,
/// which are also what a TS string consists of.
/// JSON allows half of a pair there,
/// which is no character and which a Rust text cannot hold.
/// Why:
/// A key comes as UTF-16 units,
/// which is how JSON defines text,
/// and has to become a normal string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a TS string holds the same numbers.
/// key.charCodeAt(0);
/// ```
use monochromatic_jsonc_edit::value::JsoncKey;

/// What:
/// Where one value or key begins:
/// a file read order number,
/// a one-based line and column.
/// Why:
/// Mistakes are collected across files and rendered with the file path in read order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Place {
    /// Which file,
    /// as a position in the list of files.
    pub file: usize,
    /// The line,
    /// counted from 1.
    pub line: usize,
    /// The column,
    /// counted from 1.
    pub column: usize,
}

/// What:
/// One reported rule-file problem before its path is attached.
/// Why:
/// The compiler collects every mistake,
/// and the state file remembers which files were already reported.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Mistake {
    /// Where to look.
    pub place: Place,
    /// What is wrong there,
    /// in words for the person who wrote the rule.
    pub message: String,
}

/// What:
/// Makes a mistake out of a place and a text.
/// Why:
/// Most mistakes are found while a value is at hand that is only lent,
/// so the place has to be copied,
/// and that is written once here.
pub fn mistake_at(
    place: &Place,
    message: String,
) -> Mistake {
    return Mistake {
        place: place.clone(),
        message,
    };
}

/// What:
/// The path and content hash of one rule file.
/// Why:
/// A mistake is reported again when its file changes,
/// so the hash is kept beside the path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceMeta {
    /// Where the file is.
    pub path: PathBuf,
    /// A number that changes with the text of the file,
    /// so its mistakes are shown again after an edit.
    pub hash: u64,
}

/// What:
/// One parsed `.jsonc` value with a position on every node and key.
/// Why:
/// The rule parser reports the exact place of an unknown key,
/// bad pattern or duplicate name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsonNode {
    /// Where the value starts.
    pub place: Place,
    /// Where the first character behind the value is.
    pub end: Place,
    /// The value.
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
    /// Text.
    Text(
        /// The decoded string.
        String,
    ),
    /// `true` or `false`.
    Boolean(
        /// The truth value.
        bool,
    ),
    /// `null`,
    /// which takes a variable away in `env`.
    Null,
    /// A number;
    /// no part of a rule is one,
    /// so its value is not kept.
    Number,
    /// A list.
    Array(
        /// Elements in source order.
        Vec<JsonNode>,
    ),
    /// An object,
    /// with its keys in the order they were written.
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
    /// Where the key starts,
    /// for a mistake in the key itself.
    pub key_place: Place,
    /// The key.
    pub key: String,
    /// What the key is set to.
    pub value: JsonNode,
}

/// What:
/// What loading one file produced.
/// Why:
/// A broken file has metadata for state reporting but no tree,
/// so it is off as a whole.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadedSource {
    /// Which file this is.
    pub meta: SourceMeta,
    /// The outer object of the file,
    /// or `None` when the file cannot be used.
    pub root: Option<JsonNode>,
    /// Why the file cannot be used;
    /// empty when it can.
    pub mistakes: Vec<Mistake>,
}

/// What:
/// A small stable hash of a file's bytes for the reported-mistake state.
/// Why:
/// The state only needs to answer whether the file changed;
/// it never stores the typed line.
pub fn content_hash(bytes: &[u8]) -> u64 {
    // What:
    // `u64` is a whole number of 64 bits,
    // and `0x` starts a hexadecimal one.
    // Why:
    // This is the FNV-1a hash,
    // and its authors chose this number and the factor.
    // Nobody attacks a file they wrote themselves,
    // so a stronger and longer hash would bring nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = 0xcbf29ce484222325n;
    // ```
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        // Each byte is mixed into the lowest bits,
        // and the multiplication spreads it over all of them.
        hash ^= u64::from(*byte);
        // What:
        // `wrapping_mul` multiplies and drops what does not fit into 64 bits.
        // Why:
        // A plain `*` takes that for a mistake in the program and can end it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = BigInt.asUintN(64, hash * 0x100000001b3n);
        // ```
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
    // The whole text counts,
    // so a changed comment shows the mistakes of the file again as well.
    let hash: u64 = content_hash(source.as_bytes());
    let meta: SourceMeta = SourceMeta {
        path,
        hash,
    };
    // What:
    // The parser gives a success or a failure.
    // `match` takes the value out of the one and deals with the other on the spot.
    // Why:
    // A file with broken syntax has no values at all,
    // so it ends here with one mistake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   parsed = parseJsoncWithSpans(source);
    // } catch (error) {
    //   return { meta, root: undefined, mistakes: [/* ... */] };
    // }
    // ```
    let parsed = match parse_jsonc_with_spans(&source) {
        Ok(spanned) => spanned,
        Err(error) => {
            // The parser counts bytes,
            // and a person looks for a line.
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
                    // Nothing in such a file has a name yet,
                    // so the line is the only way to find the mistake.
                    message: format!(
                        "not valid .jsonc on line {}: {}",
                        position.line, error.message
                    ),
                }],
            };
        }
    };
    // How many places were used so far;
    // the lists of places are read along with the tree.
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
    // A text that is half a character can stand in JSON and not in Rust,
    // and then the file cannot be used.
    match root_result {
        Ok(root) => {
            // A list or a single value is good JSON,
            // but it has no room for `rules`.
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
    // What:
    // `*value_cursor` is the number behind the loan,
    // which belongs to the caller.
    // Why:
    // The parser lists a value before the values inside it,
    // and this function meets them in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const span = spans.values[state.valueCursor];
    // state.valueCursor += 1;
    // ```
    let span = spans.values[*value_cursor];
    *value_cursor += 1;
    let place: Place = Place {
        file: file_index,
        line: span.start.line,
        column: span.start.column,
    };
    let end: Place = Place {
        file: file_index,
        line: span.end.line,
        column: span.end.column,
    };
    // Comments and the spelling of numbers end here,
    // because no rule depends on them.
    let kind: NodeKind = match &value.kind {
        JsoncKind::Text {
            units,
            ..
        } => {
            let text: String = monochromatic_jsonc_edit::text_units::units_to_string(units)
                // What:
                // `map_err` replaces a failure and leaves a success alone.
                // `|_| ...` is a small function that ignores what it is given,
                // and `?` further down passes the failure on.
                // Why:
                // The library only knows that the text is broken,
                // and this place knows where it stands.
                .map_err(|_| {
                    return mistake_at(
                        &place,
                        format!("string on line {} holds an unpaired surrogate", place.line),
                    );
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
            // The entries are read from first to last,
            // because each one moves the positions on.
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
            // A list and not a table,
            // so the order of the keys is kept.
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
        end,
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
    // Keys have their own list of places.
    let key_span = spans.keys[*key_cursor];
    *key_cursor += 1;
    let key_place: Place = Place {
        file: file_index,
        line: key_span.start.line,
        column: key_span.start.column,
    };
    // What:
    // `ok_or_else` turns `None` into a failure,
    // and `?` ends the function with it.
    // Why:
    // A key that cannot be read cannot be compared with any known key either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = keyText(entry.key);
    // if (key === undefined) throw mistakeAt(keyPlace, '...');
    // ```
    let key: String = key_text(&entry.key).ok_or_else(|| {
        return mistake_at(
            &key_place,
            format!("key on line {} holds an unpaired surrogate", key_place.line),
        );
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
fn key_text(key: &JsoncKey) -> Option<String> {
    // `ok` turns the failure into `None`,
    // because the caller words the mistake.
    return monochromatic_jsonc_edit::text_units::units_to_string(&key.units).ok();
}

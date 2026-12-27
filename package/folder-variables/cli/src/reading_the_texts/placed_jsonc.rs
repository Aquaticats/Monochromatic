//! What:
//! Reads a JSONC file into a small tree that keeps the line of every key and value.
//! Why:
//! A mistake in the allowed file or in a project's file has to name its line,
//! and a wrong list can only be explained where it was written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { parseJsoncWithSpans } from '@monochromatic-dev/jsonc-edit-core-ts/ts';
//! ```

/// Import the JSONC parser that records the position of every value and key.
/// What:
/// `parse_jsonc_with_spans` gives the document and the spans of its values and keys in one parse.
/// Why:
/// The spans and the tree come from the same parse,
/// so their lines cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsoncWithSpans } from '@monochromatic-dev/jsonc-edit-core-ts/ts';
/// ```
use monochromatic_jsonc_edit::{
    JsoncKind,
    JsoncSpanned,
    JsoncSpans,
    JsoncValue,
    parse_jsonc_with_spans,
};

/// Import the function that turns a byte offset into a line and column.
/// What:
/// `jsonc_position_at` asks the parser where a byte offset stands in the source.
/// Why:
/// A syntax mistake is reported by offset,
/// which a person reads as a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: count newlines before the offset.
/// ```
use monochromatic_jsonc_edit::jsonc_position_at;

/// What:
/// One value in the parsed file and the line it begins on.
/// Why:
/// The checks below name a line for every mistake and warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacedValue = { line: number; column: number; kind: PlacedKind };
/// ```
#[derive(Clone, Debug)]
pub struct PlacedValue {
    /// The line the value begins on,
    /// counted from 1.
    pub line: usize,
    /// The column the value begins on,
    /// counted from 1.
    pub column: usize,
    /// What the value is.
    pub kind: PlacedKind,
}

/// What:
/// The possible shapes of a placed value.
/// Why:
/// Validation needs the decoded text and the children,
/// each with its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacedKind = { kind: 'text'; text: string } | { kind: 'array'; elements: PlacedValue[] } | { kind: 'record'; entries: PlacedEntry[] } | { kind: 'other'; what: string };
/// ```
#[derive(Clone, Debug)]
pub enum PlacedKind {
    /// A JSON text,
    /// decoded.
    Text {
        /// The decoded text.
        text: String,
    },
    /// A list of placed values.
    Array {
        /// The elements in order.
        elements: Vec<PlacedValue>,
    },
    /// A list of members with their keys.
    Record {
        /// The members in order.
        entries: Vec<PlacedEntry>,
    },
    /// A number,
    /// a boolean or null,
    /// which neither file may use where it asks for text.
    Other {
        /// What kind of value it is,
        /// such as a number.
        what: &'static str,
    },
    /// A text that holds an escaped unpaired surrogate,
    /// so no Rust text can hold it.
    UnreadableText,
}

/// What:
/// One member of an object,
/// with the line of its key and its placed value.
/// Why:
/// A mistake names the key's line,
/// and the value carries its own line for a wrong value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacedEntry = { key: string; keyLine: number; keyColumn: number; value: PlacedValue };
/// ```
#[derive(Clone, Debug)]
pub struct PlacedEntry {
    /// The decoded key.
    pub key: String,
    /// The line the key begins on.
    pub key_line: usize,
    /// The column the key begins on.
    pub key_column: usize,
    /// The value behind the key.
    pub value: PlacedValue,
}

/// What:
/// Why a JSONC text could not be placed.
/// Why:
/// The caller prints the file path,
/// the line and the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlacementProblem { constructor(readonly line: number, readonly column: number, readonly message: string) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlacementProblem {
    /// The line the parser stopped on,
    /// counted from 1.
    pub line: usize,
    /// The column the parser stopped on,
    /// counted from 1.
    pub column: usize,
    /// What the parser said.
    pub message: String,
}

/// What:
/// Parses a JSONC text into a placed tree.
/// Why:
/// Every later check reads exactly one type and never sees a raw JSONC value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function place(source: string): PlacedValue // throws PlacementProblem
/// ```
pub fn place(source: &str) -> Result<PlacedValue, PlacementProblem> {
    let parsed: JsoncSpanned = match parse_jsonc_with_spans(source) {
        Ok(parsed) => parsed,
        Err(error) => {
            let position = jsonc_position_at(source, error.offset);
            return Err(PlacementProblem {
                line: position.line,
                column: position.column,
                message: error.message,
            });
        }
    };
    let mut value_index: usize = 0;
    let mut key_index: usize = 0;
    return Ok(place_value(
        &parsed.value,
        &parsed.spans,
        source,
        &mut value_index,
        &mut key_index,
    ));
}

/// What:
/// Walks the parsed tree once in document order and records each node's place.
/// Why:
/// The parser lists values and keys in the same pre-order,
/// so counters walk both lists together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeValue(value: JsoncValue, spans: JsoncSpans, source: string, v: { i: number }, k: { i: number }): PlacedValue
/// ```
fn place_value(
    value: &JsoncValue,
    spans: &JsoncSpans,
    source: &str,
    value_index: &mut usize,
    key_index: &mut usize,
) -> PlacedValue {
    let span = spans
        .values
        .get(*value_index)
        .expect("the parser records one span per value");
    *value_index += 1;
    let kind: PlacedKind = match &value.kind {
        JsoncKind::Text {
            text,
        } => match text.decoded() {
            Ok(decoded) => PlacedKind::Text {
                text: decoded.into_owned(),
            },
            Err(_) => PlacedKind::UnreadableText,
        },
        JsoncKind::Array {
            elements,
        } => {
            let mut placed: Vec<PlacedValue> = Vec::new();
            for element in elements {
                placed.push(place_value(element, spans, source, value_index, key_index));
            }
            PlacedKind::Array {
                elements: placed,
            }
        }
        JsoncKind::Record {
            entries,
        } => {
            let mut placed: Vec<PlacedEntry> = Vec::new();
            for entry in entries {
                let key_span = spans
                    .keys
                    .get(*key_index)
                    .expect("the parser records one span per object key");
                *key_index += 1;
                let key: String = match entry.key.name.decoded() {
                    Ok(decoded) => decoded.into_owned(),
                    Err(_) => String::new(),
                };
                let member_value: PlacedValue =
                    place_value(&entry.value, spans, source, value_index, key_index);
                placed.push(PlacedEntry {
                    key,
                    key_line: key_span.start.line,
                    key_column: key_span.start.column,
                    value: member_value,
                });
            }
            PlacedKind::Record {
                entries: placed,
            }
        }
        JsoncKind::Number {
            ..
        } => PlacedKind::Other {
            what: "a number",
        },
        JsoncKind::Boolean {
            ..
        } => PlacedKind::Other {
            what: "a boolean",
        },
        JsoncKind::Null => PlacedKind::Other {
            what: "null",
        },
    };
    return PlacedValue {
        line: span.start.line,
        column: span.start.column,
        kind,
    };
}

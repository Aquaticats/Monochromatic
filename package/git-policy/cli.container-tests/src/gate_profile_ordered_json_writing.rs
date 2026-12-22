//! What:
//!  Writing the ordered JSON value as `JSON.stringify(value, undefined, '\t')` does.
//! Why:
//!  The gate writes the derived seccomp profile into an evidence file,
//!  and the host's rules must keep their original key order,
//!  JavaScript number spelling and string escaping.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! `${JSON.stringify(value, undefined, '\t')}`
//! ```

/// Import the ordered JSON value this writer walks.
///
/// What:
///     `GateProfileJson` is the parsed value with ordered object entries.
///     Its sibling `serde_json::Value` would sort keys and format numbers differently.
/// Why:
///     the serializer matches the TypeScript artifact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GateProfileJson } from './gate-profile-ordered-json.ts';
/// ```
use crate::gate_profile_ordered_json::GateProfileJson;
/// Import the shared JavaScript number formatter.
///
/// What:
///     `javascript_number_to_string` prints a finite f64 the way `String(number)` does.
///     Its sibling Rust's `format!("{value}")` differs for exponential ranges.
/// Why:
///     A JSON profile can carry numbers whose text `JSON.stringify` normalizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(number)
/// ```
use crate::rented_options_javascript_text::javascript_number_to_string;

/// Return the JavaScript array-index key a string spells,
/// or none.
///
/// What:
///     `Option<u32>` is the numeric index of a canonical array-index key;
///     its sibling `Option<u64>` would allow keys past JavaScript's index range.
/// Why:
///     `JSON.stringify` writes integer-index object keys first in ascending numeric order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function arrayIndexKey(name) {
///   if (!/^(0|[1-9][0-9]*)$/.test(name)) return undefined;
///   const n = Number(name);
///   return Number.isSafeInteger(n) && n < 4294967295 ? n : undefined;
/// }
/// ```
fn array_index_key(name: &str) -> Option<u32> {
    if name == "0" {
        // What: `Some` wraps zero as the first array-index key.
        // Why:  the key "0" is canonical.
        return Some(0);
    }
    if name.is_empty() || name.starts_with('0') {
        // What: `None` says this key is not an array index.
        // Why:  empty and leading-zero keys are ordinary string keys.
        return None;
    }
    for byte in name.bytes() {
        if !byte.is_ascii_digit() {
            // What: `None` rejects a non-digit byte.
            // Why:  array-index keys contain only ASCII digits.
            return None;
        }
    }
    match name.parse::<u64>() {
        Ok(number) => {
            if number < 4_294_967_295 {
                // What: `as u32` narrows a value already below JavaScript's array-index bound.
                // Why:  the return type holds the index.
                return Some(number as u32);
            }
            // What: `None` rejects a number at or past 2^32 - 1.
            // Why:  JavaScript treats those keys as ordinary string keys.
            return None;
        }
        Err(_error) => {
            // What: `None` rejects text too large for an integer.
            // Why:  it cannot be an array index.
            return None;
        }
    }
}

/// List an object's entries in the order `JSON.stringify` writes them.
///
/// What:
///     array-index keys first in ascending numeric order,
///     then other keys in insertion order;
///     its sibling traversal order would put every key in insertion order only.
/// Why:
///     JavaScript property enumeration orders integer keys first,
///     and JSON.stringify follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = [...indexed.sort((a, b) => a.index - b.index), ...named];
/// ```
fn ordered_entries(entries: &[(String, GateProfileJson)]) -> Vec<&(String, GateProfileJson)> {
    // What: `Vec::new` starts the list of integer-indexed entries with their numbers.
    // Why:  they are sorted by number before the named entries.
    let mut indexed: Vec<(u32, &(String, GateProfileJson))> = Vec::new();
    // What: `Vec::new` starts the list of named entries in insertion order.
    // Why:  non-index keys keep their order.
    let mut named: Vec<&(String, GateProfileJson)> = Vec::new();
    for entry in entries {
        match array_index_key(entry.0.as_str()) {
            Some(index) => {
                // What: `push` stores the index with the borrowed entry.
                // Why:  the pair is sorted by its index.
                indexed.push((index, entry));
            }
            None => {
                // What: `push` stores the borrowed named entry.
                // Why:  named entries keep insertion order.
                named.push(entry);
            }
        }
    }
    indexed.sort_by_key(|pair| return pair.0);
    // What: `Vec::with_capacity` reserves room for every entry.
    // Why:  the returned list holds all keys.
    let mut ordered: Vec<&(String, GateProfileJson)> = Vec::with_capacity(entries.len());
    for pair in indexed {
        // What: `push` adds the borrowed entry after sorting the indexed pairs.
        // Why:  integer keys precede named keys.
        ordered.push(pair.1);
    }
    for entry in named {
        // What: `push` appends each named entry in its original order.
        // Why:  named keys follow integer keys.
        ordered.push(entry);
    }
    return ordered;
}

/// Write one JSON string with `JSON.stringify` escaping.
///
/// What:
///     quotes the text and escapes quotes,
///     backslashes and control characters;
///     its sibling `format!("{:?}")` escapes differently.
/// Why:
///     The profile file is compared byte for byte and read as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(text)
/// ```
fn write_json_string(
    text: &str,
    output: &mut String,
) {
    // What: `push` appends the opening quote character.
    // Why:  JSON strings are enclosed in double quotes.
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000C}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            other => {
                if u32::from(other) < 0x20 {
                    // What: `format!` spells the control character as `\u00xx`.
                    // Why:  JSON strings escape the remaining control characters.
                    output.push_str(format!("\\u{:04x}", u32::from(other)).as_str());
                } else {
                    // What: `push` writes any other character unchanged.
                    // Why:  JSON.stringify leaves them raw.
                    output.push(other);
                }
            }
        }
    }
    // What: `push` appends the closing quote character.
    // Why:  the string literal ends there.
    output.push('"');
}

/// Append one indentation level `depth` times.
///
/// What:
///     pushes one tab per depth;
///     its sibling writing spaces would not match tab-indented JSON.
/// Why:
///     `JSON.stringify(value, undefined, '\t')` indents with tabs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '\t'.repeat(depth)
/// ```
fn push_indent(
    depth: usize,
    output: &mut String,
) {
    for _index in 0..depth {
        // What: `push` adds one tab at this indent depth.
        // Why:  each nesting level adds one tab.
        output.push('\t');
    }
}

/// Write one ordered value in the pretty tab format.
///
/// What:
///     renders objects and arrays with tabs and newlines and scalars inline;
///     its sibling `serde_json::to_string_pretty` uses two-space indentation.
/// Why:
///     The derived profile artifact uses this exact format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeValue(value, depth) { ... }
/// ```
fn write_json_value(
    value: &GateProfileJson,
    depth: usize,
    output: &mut String,
) {
    match value {
        GateProfileJson::Null => output.push_str("null"),
        GateProfileJson::Bool(true) => output.push_str("true"),
        GateProfileJson::Bool(false) => output.push_str("false"),
        GateProfileJson::Number(number) => {
            if number.is_finite() {
                // What: `push_str` appends the JavaScript number spelling.
                // Why:  JSON.stringify writes finite numbers with Number::toString.
                output.push_str(javascript_number_to_string(*number).as_str());
            } else {
                // What: `push_str` writes JavaScript's non-finite JSON spelling.
                // Why:  JSON.stringify writes null for Infinity and NaN.
                output.push_str("null");
            }
        }
        GateProfileJson::String(text) => write_json_string(text.as_str(), output),
        GateProfileJson::Array(items) => {
            if items.is_empty() {
                // What: `push_str` writes the empty array inline.
                // Why:  JSON.stringify writes [] without newlines.
                output.push_str("[]");
                return;
            }
            // What: `push_str` opens the array with a newline.
            // Why:  pretty JSON puts each item on its own line.
            output.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                push_indent(depth + 1, output);
                write_json_value(item, depth + 1, output);
                if index + 1 < items.len() {
                    // What: `push` adds a comma after every item but the last.
                    // Why:  JSON separates array items with commas.
                    output.push(',');
                }
                // What: `push` ends each item's line.
                // Why:  every item stands on its own line.
                output.push('\n');
            }
            push_indent(depth, output);
            // What: `push` closes the array on the parent indent.
            // Why:  JSON array ends with the closing bracket.
            output.push(']');
        }
        GateProfileJson::Object(entries) => {
            if entries.is_empty() {
                // What: `push_str` writes the empty object inline.
                // Why:  JSON.stringify writes {} without newlines.
                output.push_str("{}");
                return;
            }
            // What: `push_str` opens the object with a newline.
            // Why:  pretty JSON puts each member on its own line.
            output.push_str("{\n");
            // What: `ordered_entries` returns the entries in JavaScript property order.
            // Why:  JSON.stringify writes integer-index keys first.
            let emitted: Vec<&(String, GateProfileJson)> = ordered_entries(entries.as_slice());
            let last_index: usize = emitted.len() - 1;
            for (index, entry) in emitted.iter().enumerate() {
                push_indent(depth + 1, output);
                write_json_string(entry.0.as_str(), output);
                // What: `push_str` writes the colon and following space.
                // Why:  JSON.stringify separates key and value with `: `.
                output.push_str(": ");
                write_json_value(&entry.1, depth + 1, output);
                if index < last_index {
                    // What: `push` adds a comma after every member but the last.
                    // Why:  JSON separates object members with commas.
                    output.push(',');
                }
                // What: `push` ends each member's line.
                // Why:  every member stands on its own line.
                output.push('\n');
            }
            push_indent(depth, output);
            // What: `push` closes the object on the parent indent.
            // Why:  JSON object ends with the closing brace.
            output.push('}');
        }
    }
}

/// Serialize one ordered value with tab indentation and no trailing newline.
///
/// What:
///     returns `JSON.stringify(value, undefined, '\t')` bytes;
///     its sibling adding a newline is done by the profile holder.
/// Why:
///     Both profile text and rule text append one newline themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value, undefined, '\t')
/// ```
pub fn pretty_json_tabs(value: &GateProfileJson) -> String {
    // What: `String::new` starts an empty owned output string.
    // Why:  the writer appends every byte in order.
    let mut output: String = String::new();
    write_json_value(value, 0, &mut output);
    return output;
}

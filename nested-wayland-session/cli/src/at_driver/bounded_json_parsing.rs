//! Bounded JSON decoding for AT Driver text frames through `serde_json`.
//!
//! `serde_json` owns JSON syntax,
//! string escapes,
//! and value types.
//! This module only rejects nesting deeper than the endpoint's bound before decoding,
//! so neither this check nor `serde_json`'s own recursive parser can be driven past it.

/// What:
///      `use serde_json::Value;` imports the library's JSON value enum
///      (whose siblings are `serde_json::Map` for objects and the scalar types it wraps).
/// Why:
///      Every incoming frame decodes to one `Value`,
///      and every response builder constructs a `Value`,
///      so the whole endpoint shares the library's representation instead of a hand-written one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsonValue } from 'serde_json';
/// ```
use serde_json::Value;

/// The JSON value type shared with the command and response layers.
///
/// What:
///      `pub(super) type JsonValue = Value;` names `serde_json`'s value enum for the AT Driver modules.
/// Why:
///      The command,
///      validation,
///      and response files already speak of `JsonValue`;
///      an alias keeps those signatures while the library owns the type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonValue = JsonValue;
/// ```
pub(super) type JsonValue = Value;

/// Maximum nesting depth the parser accepts.
///
/// What:
///      `const MAXIMUM_DEPTH: usize = 64;`.
///  `usize` holds a depth count (the siblings `u32` and `u64` would need a cast to compare with arithmetic).
/// Why:
///      The endpoint rejects deeper documents before decoding,
///      keeping the documented input bound independent of the library's larger default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_DEPTH = 64;
/// ```
pub(super) const MAXIMUM_DEPTH: usize = 64;

/// Parses one JSON document after checking its nesting depth.
///
/// What:
///      `pub(super) fn parse_json(text: &str) -> Result<JsonValue, String>`.
/// Why:
///      Each WebSocket text frame is parsed before any command field is read.
///
/// # Errors
///
/// Fails with a short diagnostic when the nesting exceeds `MAXIMUM_DEPTH` or `serde_json` refuses the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseJson = (text: string): JsonValue => JSON.parse(text);
/// ```
pub(super) fn parse_json(text: &str) -> Result<JsonValue, String> {
    // What: `nesting_depth(text) > MAXIMUM_DEPTH` compares the counted bracket depth with the endpoint bound.
    // Why: Reject first so the library parser never recurses past the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nestingDepth(text) > MAXIMUM_DEPTH) throw 'JSON nesting is deeper than ' + MAXIMUM_DEPTH;
    // ```
    if nesting_depth(text) > MAXIMUM_DEPTH {
        return Err(format!("JSON nesting is deeper than {MAXIMUM_DEPTH}"));
    }
    // What: `serde_json::from_str::<JsonValue>(text)` parses and checks the whole document, and
    //       `.map_err(library_error_text)` converts the library error into the `String` this layer returns.
    // Why: `serde_json` owns JSON grammar, escapes and number syntax now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str::<JsonValue>(text).map_err(library_error_text);
}

/// Turns one `serde_json` parse failure into the short text this layer returns.
///
/// What:
///      `fn library_error_text(error: serde_json::Error) -> String`.
/// Why:
///      `Result::map_err` takes a named function path without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libraryErrorText = (error: Error) => String(error);
/// ```
fn library_error_text(error: serde_json::Error) -> String {
    return error.to_string();
}

/// Counts the deepest open array or object outside strings.
///
/// What:
///      `fn nesting_depth(text: &str) -> usize`.
/// Why:
///      Checking the raw bytes lets one linear pass reject deep input before the recursing decoder runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nestingDepth(text: string): number { ... }
/// ```
fn nesting_depth(text: &str) -> usize {
    let mut depth: usize = 0;
    let mut deepest: usize = 0;
    let mut in_string = false;
    let mut escaped = false;
    // What: `text.bytes()` visits the UTF-8 bytes one at a time (ASCII syntax characters are single bytes).
    // Why: JSON delimiters and quotes are ASCII, so byte scanning avoids character decoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of new TextEncoder().encode(text)) { ... }
    // ```
    for byte in text.bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        if byte == b'"' {
            in_string = true;
            continue;
        }
        if byte == b'{' || byte == b'[' {
            depth += 1;
            if depth > deepest {
                deepest = depth;
            }
            continue;
        }
        if byte == b'}' || byte == b']' {
            depth = depth.saturating_sub(1);
        }
    }
    return deepest;
}

/// Unit tests for the bounded JSON reader.
#[cfg(test)]
#[path = "bounded_json_parsing_tests.rs"]
mod tests;

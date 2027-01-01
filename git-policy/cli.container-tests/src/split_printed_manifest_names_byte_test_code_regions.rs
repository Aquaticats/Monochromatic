//! What:
//!  The brace,
//!  signature,
//!  parameter and one-call reading of a byte-test declaration.
//! Why:
//!  A declaration's signature and body are read from the code left after comments
//!  and text literals are blanked,
//!  and the existing code-region walk owns that blanking.
//!  This module adds only the declaration reading the byte-test group needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { bodyClosesAt, bodyOpensAt, callOfBody, isOneSignature, parameterIn } from './the-crate-split-rounds-left-byte-test-declarations-the-code-regions.ts';
//! ```

/// Import the comment and literal pieces and the code blanker.
use crate::source_placement_code_regions::{
    NonCodePiece,
    code_in,
    non_code_pieces_in,
};
/// Import the word scanner and the Rust name-character predicate.
use crate::source_placement_text_lines::{
    is_name_character,
    words_of,
};
/// Import serialization for the captured declaration records.
use serde::Serialize;

/// What:
///  The eight function names the four one-line byte tests are copied under.
/// Why:
///  Debt ledger item 12 counts a declaration under any of these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTE_TEST_NAMES = ['is_nul_byte', 'is_nul', 'is_line_feed_byte', 'is_newline', 'is_line_feed', 'is_slash', 'is_space_byte', 'is_space'];
/// ```
pub const BYTE_TEST_NAMES: &[&str] = &[
    "is_nul_byte",
    "is_nul",
    "is_line_feed_byte",
    "is_newline",
    "is_line_feed",
    "is_slash",
    "is_space_byte",
    "is_space",
];

/// What:
///  The word that opens a declaration.
/// Why:
///  A name is a declaration where a line spells this word before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECLARES = 'fn';
/// ```
pub const DECLARES: &str = "fn";

/// What:
///  The word a returned expression is written after.
/// Why:
///  The round's calls hand their answer back with a return or as a tail expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETURN = 'return';
/// ```
const RETURN: &str = "return";

/// What:
///  The characters a signature of one declaration never holds.
/// Why:
///  Either character ends a declaration rather than writing one,
///  so text holding one is no single signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDS_A_SIGNATURE = [';', '}'];
/// ```
const ENDS_A_SIGNATURE: &[&str] = &[";", "}"];

/// What:
///  The byte that opens a body.
/// Why:
///  A declaration's body starts at its first code opening brace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENING = '{';
/// ```
const OPENING: u8 = b'{';

/// What:
///  The byte that closes a body.
/// Why:
///  The matching close is counted over code braces alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOSING = '}';
/// ```
const CLOSING: u8 = b'}';

/// What:
///  The names of the path one call writes,
///  the function it calls last.
/// Why:
///  Round eight compares that whole path with the shared file's own module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByteTestCall = { readonly path: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ByteTestCall {
    /// The names of the path the call writes,
    /// in order.
    pub path: Vec<String>,
}

/// What:
///  One declaration of one of the byte-test names,
///  with the parameter and the one call its body holds.
/// Why:
///  Round eight counts every declaration and excuses only one fixed body shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByteTestDeclaration = { readonly name: string; readonly parameter: string; readonly call?: ByteTestCall };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ByteTestDeclaration {
    /// The declared name,
    /// one of `BYTE_TEST_NAMES`.
    pub name: String,
    /// The first parameter's name,
    /// empty for a declaration that takes none.
    pub parameter: String,
    /// The one call the body holds,
    /// absent when the body is anything else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<ByteTestCall>,
}

/// What:
///  The runs of code one text holds,
///  in order,
///  between its comments and literals.
/// Why:
///  Brace searches must skip every piece that is not code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeRegionsIn({ text, pieces }): readonly CodeRegion[]
/// ```
fn code_regions_in(
    text_length: usize,
    pieces: &[NonCodePiece],
) -> Vec<(usize, usize)> {
    // The code regions found so far.
    let mut regions: Vec<(usize, usize)> = Vec::new();
    // Where the next run of code starts.
    let mut start: usize = 0;
    for piece in pieces {
        regions.push((start, piece.start));
        start = piece.after;
    }
    regions.push((start, text_length));
    return regions;
}

/// What:
///  Where the `{` that opens a declaration's body stands,
///  or nothing when no code brace stands after the place.
/// Why:
///  The body starts at the first code brace,
///  never at a brace in a comment or literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bodyOpensAt({ text, from }: { text: string; from: number }): number
/// ```
pub fn body_opens_at(
    text: &str,
    from: usize,
) -> Option<usize> {
    // The text's non-code pieces in order.
    let pieces: Vec<NonCodePiece> = non_code_pieces_in(text);
    for (start, end) in code_regions_in(text.len(), &pieces) {
        if end <= from {
            continue;
        }
        // Where this run's search begins.
        let search_from: usize = if from > start { from } else { start };
        if search_from >= end {
            continue;
        }
        if let Some(offset) = text[search_from..end].find('{') {
            return Some(search_from + offset);
        }
    }
    return None;
}

/// What:
///  Where the `}` that closes a declaration's body stands,
///  counting only braces that stand in code.
/// Why:
///  A brace in a comment or literal would close the body too early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bodyClosesAt({ text, open }: { text: string; open: number }): number
/// ```
pub fn body_closes_at(
    text: &str,
    open: usize,
) -> Option<usize> {
    // The text's non-code pieces in order.
    let pieces: Vec<NonCodePiece> = non_code_pieces_in(text);
    // How many braces stand open so far.
    let mut depth: i64 = 0;
    for (start, end) in code_regions_in(text.len(), &pieces) {
        if end <= open {
            continue;
        }
        // Where this run's code after the opening brace begins.
        let slice_start: usize = if open > start { open } else { start };
        if slice_start >= end {
            continue;
        }
        let bytes: &[u8] = text.as_bytes();
        for (offset, byte) in bytes[slice_start..end].iter().enumerate() {
            // Where this byte stands in the whole text.
            let at: usize = slice_start + offset;
            if *byte == OPENING {
                depth += 1;
                continue;
            }
            if *byte == CLOSING {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
        }
    }
    return None;
}

/// What:
///  The names of one path and whether the text is one.
/// Why:
///  A call's path must hold Rust name characters and non-empty segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathNamesIn({ text }: { text: string }): { readonly names?: readonly string[] }
/// ```
fn path_names_in(text: &str) -> Option<Vec<String>> {
    // The names the path writes.
    let mut names: Vec<String> = Vec::new();
    for name in text.split("::") {
        if name.is_empty() {
            return None;
        }
        for byte in name.as_bytes() {
            if !is_name_character(*byte) {
                return None;
            }
        }
        names.push(name.to_string());
    }
    return Some(names);
}

/// What:
///  The call one expression holds,
///  when the expression is exactly one call of the declaration's own parameter.
/// Why:
///  A call handing anything else is no one-line excuse of the shared file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callIn({ expression, parameter }: { expression: string; parameter: string }): { readonly call?: ByteTestCall }
/// ```
fn call_in(
    expression: &str,
    parameter: &str,
) -> Option<ByteTestCall> {
    if parameter.is_empty() {
        return None;
    }
    // The closing a call handing over the declaration's parameter writes.
    let argument: String = format!("({parameter})");
    if !expression.ends_with(argument.as_str()) {
        return None;
    }
    // The path text before that closing.
    let path_text: &str = expression[..expression.len() - argument.len()].trim();
    let names: Vec<String> = path_names_in(path_text)?;
    return Some(ByteTestCall {
        path: names,
    });
}

/// What:
///  The one call a declaration's body holds,
///  when the body is exactly one expression that is one call.
/// Why:
///  The round's shared calls are a returned call or a tail call and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callOfBody({ body, parameter }: { body: string; parameter: string }): { readonly call?: ByteTestCall }
/// ```
pub fn call_of_body(
    body: &str,
    parameter: &str,
) -> Option<ByteTestCall> {
    // The body's code with comments and literals blanked.
    let code: String = code_in(body);
    // The code without whitespace at either end.
    let trimmed: &str = code.trim();
    // The word and the space a returned expression begins with.
    let return_prefix: String = format!("{RETURN} ");
    // The expression handed back, with a return before it taken off.
    let handed: String = match trimmed.strip_prefix(return_prefix.as_str()) {
        Some(rest) => rest.trim().to_string(),
        None => trimmed.to_string(),
    };
    // The expression without its trailing semicolon.
    let expression: String = match handed.strip_suffix(';') {
        Some(rest) => rest.trim().to_string(),
        None => handed,
    };
    return call_in(expression.as_str(), parameter);
}

/// What:
///  The first parameter name a declaration writes.
/// Why:
///  A shared call must hand over the declaration's own parameter name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parameterIn({ signature }: { signature: string }): string
/// ```
pub fn parameter_in(signature: &str) -> String {
    // Where the parameter list opens.
    let open: usize = match signature.find('(') {
        Some(found) => found,
        None => return String::new(),
    };
    // Where that list closes.
    let close: usize = match signature[open..].find(')') {
        Some(offset) => open + offset,
        None => return String::new(),
    };
    // Where the first parameter ends, at its comma or at the list's own closing parent.
    let comma: Option<usize> = signature[open..]
        .find(',')
        .map(|offset| return open + offset);
    // Where the first parameter's text ends.
    let cut: usize = match comma {
        Some(at) if at <= close => at,
        _ => close,
    };
    // The first parameter's text.
    let first: &str = signature[open + 1..cut].trim();
    // Where the parameter's own name ends, at the colon that names its type.
    let colon: usize = match first.find(':') {
        Some(found) => found,
        None => return String::new(),
    };
    if colon == 0 {
        return String::new();
    }
    // The name, with the `mut` a binding may write before it taken off.
    let name: &str = first[..colon].trim();
    return match name.strip_prefix("mut ") {
        Some(rest) => rest.to_string(),
        None => name.to_string(),
    };
}

/// What:
///  Whether one signature between a declaration's line and its opening brace is that declaration's.
/// Why:
///  Text holding a semicolon,
///  a closing brace or a second fn belongs to no single declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOneSignature({ signature }: { signature: string }): boolean
/// ```
pub fn is_one_signature(signature: &str) -> bool {
    for ending in ENDS_A_SIGNATURE {
        if signature.contains(ending) {
            return false;
        }
    }
    // How many declaration keywords the signature spells.
    let count: usize = words_of(signature)
        .iter()
        .filter(|word| return word.as_str() == DECLARES)
        .count();
    return count == 1;
}

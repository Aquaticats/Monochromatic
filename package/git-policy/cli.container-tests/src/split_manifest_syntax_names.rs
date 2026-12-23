//! What:
//!  The names a `Cargo.toml` writes a table,
//!  key and inline field with.
//! Why:
//!  The dependency-table reading needs quoted path names,
//!  dotted keys and the `package` and `workspace` fields of an inline table without becoming a general TOML parser.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-names.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { fieldsOfValue, isQuoted, nameLengthOf, namesOfPath, unquoted } from './the-crate-split-rounds-left-manifest-names.ts';
//! ```

/// Import the shared ASCII name-character check.
/// What:
///  `is_name_character` is the placement reader's predicate for ASCII letters,
/// digits and `_`.
/// Why:
///  Reusing it keeps every manifest and source reader agreeing on what may stand in a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isNameCharacter } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::source_placement_text_lines::is_name_character;
/// Import serde traits so captured records compare and serialize directly.
/// What:
///  `Serialize` and `Deserialize` derive field-order-stable JSON for typed records.
/// Why:
///  Captured TypeScript records are JSON,
///  so typed Rust values compare with them without hand-written shape code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestField = { field: string; text: string };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// The prefix every package of this repository writes before its job name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_NAME_PREFIX = 'monochromatic-';
/// ```
pub const PACKAGE_NAME_PREFIX: &str = "monochromatic-";

/// The separator between names in a table path or a dotted key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEGMENT_SEPARATOR = '.';
/// ```
pub const SEGMENT_SEPARATOR: char = '.';

/// The character that separates fields of one inline table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTRY_SEPARATOR = ',';
/// ```
pub const ENTRY_SEPARATOR: char = ',';

/// One field an entry writes about the crate it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestField = { readonly field: string; readonly text: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestField {
    /// The field's own name,
    /// with its quotes removed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: string;
    /// ```
    pub field: String,
    /// The field's value text,
    /// trimmed but still quoted where the file quotes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text: string;
    /// ```
    pub text: String,
}

/// What:
/// Whether one character opens or closes a quoted name.
/// Why:
/// Both single and double quotes are accepted by the manifest grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isQuoteCharacter(character: string): boolean { return character === '"' || character === "'"; }
/// ```
fn is_quote_character(character: char) -> bool {
    return character == '"' || character == '\'';
}

/// What:
/// Whether one character may stand in a crate key or a bare name.
/// Why:
/// Crate names carry hyphens as well as the shared ASCII name characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeyCharacter({ line, index }) {
///   return line.at(index) === '-' || isNameCharacter({ line, index });
/// }
/// ```
fn is_key_character(character: char) -> bool {
    if character == '-' {
        return true;
    }
    // What: `character.is_ascii()` guards the cast to a byte.
    // Why: The shared predicate reads bytes, and non-ASCII characters are no name characters here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!character.isAscii()) return false;
    // ```
    if !character.is_ascii() {
        return false;
    }
    // What: `character as u8` narrows the ASCII character to the byte the shared predicate takes.
    // Why: The shared name predicate is byte based and every ASCII character is one byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isNameCharacter({ line: character, index: 0 });
    // ```
    return is_name_character(character as u8);
}

/// Where the name at the start of a line ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameLengthOf({ line }: { line: string }): number
/// ```
pub fn name_length_of(line: &str) -> usize {
    // Where the name ends so far.
    let mut end: usize = 0;
    for character in line.chars() {
        if !is_key_character(character) {
            break;
        }
        end += 1;
    }
    return end;
}

/// The names one table path or key writes,
/// split on dots outside quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfPath({ name }: { name: string }): readonly string[]
/// ```
pub fn names_of_path(name: &str) -> Vec<String> {
    // The names found so far.
    let mut names: Vec<String> = Vec::new();
    // Where the name being read begins.
    let mut start: usize = 0;
    // What: The quote the walk is inside, or nothing outside one.
    // Why: A dot inside quotes belongs to one name, not to a path separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let quote = '';
    // ```
    let mut quote: Option<char> = None;
    for (index, character) in name.char_indices() {
        // What: `if let Some(open) = quote` reads the current quote character.
        // Why: A matching quote ends the quoted section; any other character stays inside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (quote !== '') { if (at === quote) quote = ''; continue; }
        // ```
        if let Some(open) = quote {
            if character == open {
                quote = None;
            }
            continue;
        }
        if is_quote_character(character) {
            quote = Some(character);
            continue;
        }
        if character != SEGMENT_SEPARATOR {
            continue;
        }
        names.push(name[start..index].to_string());
        // What: `.len_utf8()` advances past the separator's bytes.
        // Why: String slices index bytes, and the separator is the ASCII dot of one byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // start = index + 1;
        // ```
        start = index + character.len_utf8();
    }
    names.push(name[start..].to_string());
    return names;
}

/// Whether one path name or key has matching quotes around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isQuoted({ name }: { name: string }): boolean
/// ```
pub fn is_quoted(name: &str) -> bool {
    let trimmed: &str = name.trim();
    // What: `match` extracts the first character of an `Option<char>`.
    // Why: `trimmed` may be empty, and an empty name is not quoted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = trimmed.charAt(0);
    // ```
    let first: char = match trimmed.chars().next() {
        Some(value) => value,
        None => return false,
    };
    if trimmed.chars().count() < 2 {
        return false;
    }
    if !is_quote_character(first) {
        return false;
    }
    return trimmed.ends_with(first);
}

/// The text inside matching quotes,
/// or the trimmed text when unquoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unquoted({ name }: { name: string }): string
/// ```
pub fn unquoted(name: &str) -> String {
    let trimmed: &str = name.trim();
    if is_quoted(trimmed) {
        return trimmed[1..trimmed.len() - 1].to_string();
    }
    return trimmed.to_string();
}

/// Where the first `=` outside a quoted name stands in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function equalsIn({ text }: { text: string }): number
/// ```
pub(crate) fn equals_outside_quotes(text: &str) -> Option<usize> {
    // What: The quote the walk is inside, or nothing outside one.
    // Why: An equals sign inside a quoted key or value is no separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let quote = '';
    // ```
    let mut quote: Option<char> = None;
    for (index, character) in text.char_indices() {
        if let Some(open) = quote {
            if character == open {
                quote = None;
            }
            continue;
        }
        if is_quote_character(character) {
            quote = Some(character);
            continue;
        }
        if character == '=' {
            return Some(index);
        }
    }
    return None;
}

/// What:
/// The field one comma-separated piece of an inline table writes.
/// Why:
/// A piece without a name and `=` is no field of the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldOf({ piece }: { piece: string }): { readonly field?: ManifestField }
/// ```
fn field_of(piece: &str) -> Option<ManifestField> {
    let equals: Option<usize> = equals_outside_quotes(piece);
    // What: `if let Some(ends) = equals` checks for a present equals position.
    // Why: A piece with no equals writes no field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ends < 1) return {};
    // ```
    if let Some(ends) = equals {
        if ends < 1 {
            return None;
        }
        let name: String = unquoted(&piece[..ends]);
        if name.is_empty() {
            return None;
        }
        return Some(ManifestField {
            field: name,
            text: piece[ends + 1..].trim().to_string(),
        });
    }
    return None;
}

/// What:
/// Record one comma-separated piece as a field when it writes one.
/// Why:
/// Both the loop and the final piece need the same trimming and field check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record({ piece }) { const { field } = fieldOf({ piece: piece.trim() }); if (field !== undefined) fields.push(field); }
/// ```
fn push_field_of(
    fields: &mut Vec<ManifestField>,
    piece: &str,
) {
    let trimmed: &str = piece.trim();
    let field: Option<ManifestField> = field_of(trimmed);
    if let Some(found) = field {
        fields.push(found);
    }
}

/// The fields an inline table value writes,
/// in file order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldsOfValue({ value }: { value: string }): readonly ManifestField[]
/// ```
pub fn fields_of_value(value: &str) -> Vec<ManifestField> {
    let trimmed: &str = value.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Vec::new();
    }
    // What: The text between the outer braces.
    // Why: Commas outside nested tables and arrays separate this table's own fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = trimmed.slice(1, -1);
    // ```
    let body: &str = &trimmed[1..trimmed.len() - 1];
    // The fields found so far.
    let mut fields: Vec<ManifestField> = Vec::new();
    // Where the field being read begins.
    let mut start: usize = 0;
    // What: The quote the walk is inside, or nothing outside one.
    // Why: A comma or brace inside quotes belongs to a text value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let quote = '';
    // ```
    let mut quote: Option<char> = None;
    // What: `nested: i32` counts open tables and arrays inside the value.
    // Why: It can fall below zero on malformed input, so an unsigned count would hide the shape;
    //       `i32` is a signed 32-bit integer, unlike `usize` or `u64`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nested = 0;
    // ```
    let mut nested: i32 = 0;
    for (index, character) in body.char_indices() {
        if let Some(open) = quote {
            if character == open {
                quote = None;
            }
            continue;
        }
        if is_quote_character(character) {
            quote = Some(character);
            continue;
        }
        if character == '{' {
            nested += 1;
            continue;
        }
        if character == '}' {
            nested -= 1;
            continue;
        }
        if character == '[' {
            nested += 1;
            continue;
        }
        if character == ']' {
            nested -= 1;
            continue;
        }
        if character != ENTRY_SEPARATOR || nested != 0 {
            continue;
        }
        push_field_of(&mut fields, &body[start..index]);
        start = index + character.len_utf8();
    }
    push_field_of(&mut fields, &body[start..]);
    return fields;
}

//! What:
//!  The restricted fields one Rust text declares,
//!  with the type each belongs to.
//! Why:
//!  A field reached through a widened value takes the visibility the type ends with,
//!  and a type that keeps a narrower visibility keeps its fields.
//!  Captured from `restrictedFieldsOf` in `native-source-folder-move-widening-the-visibility.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { restrictedFieldsOf } from './native-source-folder-move-widening-the-visibility.ts';
//! ```

/// Import the line splitter shared with the placement readers.
use crate::source_placement_text_lines::lines_of;
/// Import the restricted field record.
use crate::source_move_visibility_types::RestrictedField;
/// Import whitespace and visibility scanners.
use crate::source_move_visibility_rust_scanner::identifier_end;
/// What:
///  `narrow_visibility_end` is the end of one narrow `pub(...)` visibility at one place,
///  or none when none begins there.
///  Its sibling `whitespace_end` is the end of the whitespace after it.
/// Why:
///  a restricted field's visibility is read to decide whether a move widens it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = narrowVisibilityEnd({ text, at });
/// ```
use crate::source_move_visibility_rust_scanner::narrow_visibility_end;
/// What:
///  `whitespace_end` is the end of one or more whitespace characters at one place,
///  or none when none stands there.
///  Its sibling `narrow_visibility_end` is the end of a narrow visibility.
/// Why:
///  the field reader skips the spaces between a visibility and the field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = whitespaceEnd({ text, at });
/// ```
use crate::source_move_visibility_rust_scanner::whitespace_end;

/// One type declaration a line opens.
struct TypeDeclaration {
    /// The type's own name.
    type_name: String,
    /// The visibility the line writes,
    /// trimmed,
    /// or empty when it writes none.
    visibility: String,
}

/// The one or more leading whitespace characters a field line starts with,
/// or None when the line starts with a non-whitespace character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadingWhitespaceEnd(line: string): number | undefined
/// ```
fn leading_whitespace_end(line: &str) -> Option<usize> {
    // Where the leading whitespace run ends.
    let end: usize = whitespace_end(line, 0)?;
    return Some(end);
}

/// The type one line declares,
/// when the line opens a struct,
/// enum or union at column zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typeDeclarationOn(line: string): TypeDeclaration | undefined
/// ```
fn type_declaration_on(line: &str) -> Option<TypeDeclaration> {
    // Where the optional visibility ends and the keyword search starts.
    let mut cursor: usize = 0;
    // The visibility text the line writes, before trimming.
    let mut visibility: &str = "";
    if line.starts_with("pub(") {
        // Where the visibility's closing parenthesis stands.
        let close_offset: usize = line[4..].find(')')?;
        // One past the closing parenthesis.
        let after_visibility: usize = 4 + close_offset + 1;
        visibility = &line[..after_visibility];
        cursor = after_visibility;
    } else if line.starts_with("pub") {
        visibility = "pub";
        cursor = 3;
    }
    // Where the keyword starts after the optional visibility and its whitespace.
    let after_space: usize = if visibility.is_empty() {
        0
    } else {
        whitespace_end(line, cursor)?
    };
    // Each type keyword the line may open.
    let keywords: [&str; 3] = ["struct", "enum", "union"];
    for keyword in keywords {
        if !line[after_space..].starts_with(keyword) {
            continue;
        }
        // Where the keyword's own text ends.
        let after_keyword: usize = after_space + keyword.len();
        // Where the keyword's separating whitespace ends.
        let Some(name_start) = whitespace_end(line, after_keyword) else {
            continue;
        };
        // Where the type's own name ends.
        let Some(name_end) = identifier_end(line, name_start) else {
            continue;
        };
        return Some(TypeDeclaration {
            type_name: line[name_start..name_end].to_string(),
            visibility: visibility.trim().to_string(),
        });
    }
    return None;
}

/// The field name one line declares with a restricted visibility,
/// when the line carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restrictedFieldOn(line: string): string | undefined
/// ```
fn restricted_field_on(line: &str) -> Option<String> {
    // Where the leading indentation ends.
    let after_indent: usize = leading_whitespace_end(line)?;
    // Where the visibility's closing parenthesis stands.
    let end: usize = narrow_visibility_end(line, after_indent)?;
    // Where the separating whitespace after the visibility ends.
    let after_space: usize = whitespace_end(line, end)?;
    // Where the field's own name ends.
    let name_end: usize = identifier_end(line, after_space)?;
    // Where the whitespace before the colon ends.
    let mut before_colon: usize = name_end;
    if let Some(before_colon_space) = whitespace_end(line, before_colon) {
        before_colon = before_colon_space;
    }
    if !line[before_colon..].starts_with(':') {
        return None;
    }
    return Some(line[after_space..name_end].to_string());
}

/// Each restricted field of one text,
/// with the type whose visibility it takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restrictedFieldsOf({ text }: { text: string }): { line: number; field: string; type: string; typeVisibility: string }[]
/// ```
pub fn restricted_fields_of(text: &str) -> Vec<RestrictedField> {
    // The fields found so far.
    let mut fields: Vec<RestrictedField> = Vec::new();
    // The type the walk currently stands in.
    let mut current_type: String = String::new();
    // The visibility that type is written with.
    let mut current_visibility: String = String::new();
    for (at, line) in lines_of(text).iter().enumerate() {
        if let Some(found_type) = type_declaration_on(line) {
            current_type = found_type.type_name;
            current_visibility = found_type.visibility;
        }
        // The field the line declares, when it declares a restricted one.
        let Some(field) = restricted_field_on(line) else {
            continue;
        };
        if current_type.is_empty() {
            continue;
        }
        fields.push(RestrictedField {
            line: at + 1,
            field,
            type_name: current_type.clone(),
            type_visibility: current_visibility.clone(),
        });
    }
    return fields;
}

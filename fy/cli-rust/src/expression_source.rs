//! What:
//!     Checks caller-chosen Rust expression source before it enters generated Rust source.
//! Why:
//!     Empty or comment-only expressions would silently evaluate to `()`,
//!     an unterminated block comment would swallow the generated program's closing text,
//!     and block-body syntax must be wrapped where a match scrutinee cannot parse it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function validateExpression(expression: string): void
//! ```

/// What:
///     `CliError` carries the message the command prints when the expression is refused.
/// Why:
///     Every refused expression gets a plain message naming what to fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;

/// What:
///     `ExpressionShape` records whether the expression needs a surrounding block.
/// Why:
///     Block-body syntax such as attributes,
///     doc comments,
///     items and statements only parses inside braces,
///     while borrowed temporaries need a simple expression directly in the match scrutinee.
struct ExpressionShape {
    /// Whether rendering must wrap the expression in `{ ... }`.
    wrap_in_block: bool,
}

/// What:
///     `validate_expression` accepts a non-empty Rust expression whose comments are terminated.
/// Why:
///     The expression is inserted into generated Rust source,
///     so comments must not swallow the generated closing braces and a comment-only text must not print `()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateExpression(expression: string): void {
///   scanExpression(expression);
/// }
/// ```
pub(crate) fn validate_expression(expression: &str) -> Result<(), CliError> {
    scan_expression(expression)?;
    return Ok(());
}

/// What:
///     `expression_needs_block` says whether the renderer must wrap the expression in braces.
/// Why:
///     The renderer keeps simple expressions direct for borrowed temporaries
///     and wraps block-body syntax the first build accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expressionNeedsBlock(expression: string): boolean {
///   return scanExpression(expression).wrapInBlock;
/// }
/// ```
pub(crate) fn expression_needs_block(expression: &str) -> bool {
    return match scan_expression(expression) {
        Ok(shape) => shape.wrap_in_block,
        Err(_) => false,
    };
}

/// What:
///     `scan_expression` checks comments and finds whether the text needs a block wrapper.
/// Why:
///     One pass over the text handles comments,
///     literals,
///     Unicode whitespace and the leading syntax forms that need braces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanExpression(expression: string): ExpressionShape {
///   let hasCode = false;
///   let wrapInBlock = false;
///   // Walk comments, literals, whitespace and delimiters.
///   if (!hasCode) throw new CliError('expression cannot be empty or contain only comments');
///   return { wrapInBlock };
/// }
/// ```
fn scan_expression(expression: &str) -> Result<ExpressionShape, CliError> {
    // `as_bytes` gives the ASCII delimiters and literal starts a byte view without changing UTF-8 text.
    let bytes: &[u8] = expression.as_bytes();
    // `index` is the current byte offset in the expression text.
    let mut index: usize = 0;
    // `has_code` becomes true at the first token that is not whitespace or a comment.
    let mut has_code: bool = false;
    // `wrap_in_block` becomes true for block-body syntax the match scrutinee cannot parse directly.
    let mut wrap_in_block: bool = false;
    // `nesting` counts open braces,
    // parentheses and brackets so only a top-level `;` marks a trailing semicolon.
    let mut nesting: usize = 0;
    // `ends_with_semicolon` is true while the last top-level token is a `;`.
    let mut ends_with_semicolon: bool = false;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        // Non-ASCII text is one Unicode scalar; every Rust whitespace scalar counts as separation.
        if byte >= 128 {
            // `character` is the scalar at this UTF-8 boundary.
            let character: char = expression[index..]
                .chars()
                .next()
                .expect("a byte offset inside a string has a character");
            if character.is_whitespace() {
                index += character.len_utf8();
                continue;
            }
            has_code = true;
            index += character.len_utf8();
            continue;
        }
        // ASCII whitespace separates tokens and does not count as an expression.
        if (byte as char).is_whitespace() {
            index += 1;
            continue;
        }
        // `//` starts a line comment that runs to the newline or the end of the text.
        if bytes[index..].starts_with(b"//") {
            let is_doc_comment: bool =
                bytes[index..].starts_with(b"///") || bytes[index..].starts_with(b"//!");
            if !has_code && is_doc_comment {
                wrap_in_block = true;
            }
            index += 2;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        // `/*` starts a block comment, and Rust block comments nest.
        if bytes[index..].starts_with(b"/*") {
            let is_doc_comment: bool = (bytes[index..].starts_with(b"/**")
                && !bytes[index..].starts_with(b"/**/"))
                || bytes[index..].starts_with(b"/*!");
            if !has_code && is_doc_comment {
                wrap_in_block = true;
            }
            let next: usize = match block_comment_end(bytes, index) {
                Some(next) => next,
                None => {
                    return Err(CliError::new(
                        "expression has an unterminated block comment; close it with `*/`",
                    ));
                }
            };
            index = next;
            continue;
        }
        // Leading attributes,
        // doc comments and item keywords are block-body syntax.
        if !has_code {
            if byte == b'#' && matches!(bytes.get(index + 1), Some(b'[') | Some(b'!')) {
                wrap_in_block = true;
            }
            if (byte.is_ascii_alphabetic() || byte == b'_') && leading_block_keyword(bytes, index) {
                wrap_in_block = true;
            }
        }
        // A raw string literal is one token even when its text holds comment markers.
        if let Some(next) = raw_string_end(bytes, index) {
            has_code = true;
            ends_with_semicolon = false;
            index = next;
            continue;
        }
        // A quoted string is one token, including escaped quotes and comment markers.
        if byte == b'"' {
            has_code = true;
            ends_with_semicolon = false;
            index = quoted_string_end(bytes, index);
            continue;
        }
        // A character literal may hold a quote or slash, so its contents must not start a string or comment.
        if byte == b'\'' {
            has_code = true;
            ends_with_semicolon = false;
            index = match char_literal_end(bytes, index) {
                Some(next) => next,
                None => index + 1,
            };
            continue;
        }
        // Track delimiters and whether the last top-level token is a semicolon.
        match byte {
            b'{' | b'(' | b'[' => nesting += 1,
            b'}' | b')' | b']' => nesting = nesting.saturating_sub(1),
            _ => {}
        }
        ends_with_semicolon = byte == b';' && nesting == 0;
        // Any other non-whitespace byte is part of a Rust token.
        has_code = true;
        index += 1;
    }
    if !has_code {
        return Err(CliError::new(
            "expression cannot be empty or contain only comments",
        ));
    }
    return Ok(ExpressionShape {
        wrap_in_block: wrap_in_block || ends_with_semicolon,
    });
}

/// What:
///     `leading_block_keyword` recognizes a leading item or statement that needs a block.
/// Why:
///     Items such as `fn` or `struct` and `let` statements are block-body syntax rather than match scrutinee expressions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadingBlockKeyword(bytes: Uint8Array, index: number): boolean {
///   const word = asciiWordAt(bytes, index);
///   return ['fn', 'struct', 'enum', 'union', 'trait', 'impl', 'mod', 'use', 'type', 'const', 'static', 'extern', 'pub', 'macro_rules', 'let'].includes(word);
/// }
/// ```
fn leading_block_keyword(
    bytes: &[u8],
    index: usize,
) -> bool {
    let word: &str = ascii_word_at(bytes, index);
    match word {
        "fn" | "struct" | "enum" | "union" | "trait" | "impl" | "mod" | "use" | "type"
        | "const" | "static" | "extern" | "pub" | "macro_rules" | "let" => return true,
        "unsafe" | "async" => {
            // `unsafe fn` and `async fn` start with a modifier before the item keyword.
            let mut cursor: usize = index + word.len();
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            return ascii_word_at(bytes, cursor) == "fn";
        }
        _ => return false,
    }
}

/// What:
///     `ascii_word_at` reads an ASCII identifier word starting at `index`.
/// Why:
///     Item keyword detection needs only the first word and never slices a non-ASCII scalar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asciiWordAt(bytes: Uint8Array, index: number): string {
///   let end = index;
///   while (end < bytes.length && isWordByte(bytes[end])) end++;
///   return new TextDecoder().decode(bytes.subarray(index, end));
/// }
/// ```
fn ascii_word_at(
    bytes: &[u8],
    index: usize,
) -> &str {
    let mut end: usize = index;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    return std::str::from_utf8(&bytes[index..end]).unwrap_or_default();
}

/// What:
///     `block_comment_end` finds the closing `*/` that matches the `/*` at `start`.
/// Why:
///     Rust nest block comments,
///     so the matching close needs a depth count and an unterminated one returns `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCommentEnd(bytes: Uint8Array, start: number): number | null {
///   let depth = 1;
///   for (let i = start + 2; i < bytes.length; ) {
///     if (starts(bytes, i, '/*')) { depth++; i += 2; }
///     else if (starts(bytes, i, '*/')) { depth--; i += 2; if (depth === 0) return i; }
///     else i++;
///   }
///   return null;
/// }
/// ```
fn block_comment_end(
    bytes: &[u8],
    start: usize,
) -> Option<usize> {
    // `depth` counts how many block comments are open, starting with the comment at `start`.
    let mut depth: usize = 1;
    // `cursor` starts after the opening `/*`.
    let mut cursor: usize = start + 2;
    while cursor < bytes.len() {
        // A nested `/*` opens another comment level.
        if bytes[cursor..].starts_with(b"/*") {
            depth += 1;
            cursor += 2;
            continue;
        }
        // A `*/` closes one level, and depth zero means the original comment ended.
        if bytes[cursor..].starts_with(b"*/") {
            depth -= 1;
            cursor += 2;
            if depth == 0 {
                return Some(cursor);
            }
            continue;
        }
        cursor += 1;
    }
    return None;
}

/// What:
///     `raw_string_end` recognizes a Rust raw string starting at `start` and returns its end offset.
/// Why:
///     Raw strings do not escape quotes,
///     so comment markers inside them must not be scanned as comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawStringEnd(bytes: Uint8Array, start: number): number | null {
///   // Recognize r"..." and r#"..."#; byte and C prefixes were consumed as ordinary token bytes.
/// }
/// ```
fn raw_string_end(
    bytes: &[u8],
    start: usize,
) -> Option<usize> {
    // `cursor` walks the required `r` and then the optional hashes.
    let mut cursor: usize = start;
    if bytes.get(cursor) != Some(&b'r') {
        return None;
    }
    cursor += 1;
    // `hash_start` marks the run of `#` characters that will close the raw string.
    let hash_start: usize = cursor;
    while bytes.get(cursor) == Some(&b'#') {
        cursor += 1;
    }
    // A raw identifier such as `r#name` has hashes but no quote, so it is not a raw string.
    if bytes.get(cursor) != Some(&b'"') {
        return None;
    }
    // `hash_count` is how many `#` characters must follow the closing quote.
    let hash_count: usize = cursor - hash_start;
    cursor += 1;
    while cursor < bytes.len() {
        if bytes[cursor] == b'"' {
            // The closing quote counts only when the matching number of hashes follows it.
            let after_quote: usize = cursor + 1;
            let mut hashes_match: bool = true;
            for offset in 0..hash_count {
                if bytes.get(after_quote + offset) != Some(&b'#') {
                    hashes_match = false;
                    break;
                }
            }
            if hashes_match {
                return Some(after_quote + hash_count);
            }
        }
        cursor += 1;
    }
    return Some(bytes.len());
}

/// What:
///     `quoted_string_end` finds the end of a quoted string whose opening quote is at `start`.
/// Why:
///     Escaped quotes and backslashes must not end the string early,
///     and comment markers inside the string are text rather than comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedStringEnd(bytes: Uint8Array, start: number): number {
///   for (let i = start + 1; i < bytes.length; ) {
///     if (bytes[i] === '\\') { i += 2; continue; }
///     if (bytes[i] === '"') return i + 1;
///     i++;
///   }
///   return bytes.length;
/// }
/// ```
fn quoted_string_end(
    bytes: &[u8],
    start: usize,
) -> usize {
    // `cursor` begins after the opening quote.
    let mut cursor: usize = start + 1;
    while cursor < bytes.len() {
        // A backslash escapes the next byte, including a quote or another backslash.
        if bytes[cursor] == b'\\' {
            cursor += 2;
            continue;
        }
        // An unescaped quote closes the string.
        if bytes[cursor] == b'"' {
            return cursor + 1;
        }
        cursor += 1;
    }
    return bytes.len();
}

/// What:
///     `char_literal_end` finds the end of a one-character literal at `start`,
///     or `None` for a lifetime.
/// Why:
///     A character literal such as `'"'` or `'/'` must be consumed as one token so its contents do not start a string or comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function charLiteralEnd(bytes: Uint8Array, start: number): number | null {
///   // Recognize one Unicode scalar or one Rust escape between single quotes; else null for a lifetime.
/// }
/// ```
fn char_literal_end(
    bytes: &[u8],
    start: usize,
) -> Option<usize> {
    // `cursor` starts at the byte after the opening single quote.
    let mut cursor: usize = start + 1;
    if cursor >= bytes.len() {
        return None;
    }
    // An escaped character literal starts with a backslash.
    if bytes[cursor] == b'\\' {
        cursor += 1;
        if cursor >= bytes.len() {
            return None;
        }
        // `\'` consumes the escaped quote before the closing quote is sought.
        if bytes[cursor] == b'\'' {
            cursor += 1;
            if bytes.get(cursor) == Some(&b'\'') {
                return Some(cursor + 1);
            }
            return None;
        }
        // Other escapes such as `\n`, `\x7f` or `\u{...}` end at the next single quote.
        while cursor < bytes.len() && bytes[cursor] != b'\n' {
            if bytes[cursor] == b'\'' {
                return Some(cursor + 1);
            }
            cursor += 1;
        }
        return None;
    }
    // A plain character literal has exactly one Unicode scalar before its closing single quote.
    let rest: &str = std::str::from_utf8(&bytes[cursor..]).ok()?;
    // `chars()` yields the single scalar that a plain character literal holds.
    let mut characters = rest.chars();
    // `character` is the scalar to skip before looking for the closing quote.
    let character: char = characters.next()?;
    // `after_character` is the byte offset just after that scalar.
    let after_character: usize = cursor + character.len_utf8();
    if bytes.get(after_character) == Some(&b'\'') {
        return Some(after_character + 1);
    }
    return None;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "expression_source_tests.rs"]
mod tests;

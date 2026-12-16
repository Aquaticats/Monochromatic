//! What:
//!  Entity and character-reference coding for attribute values and text content,
//! in both directions.
//! Why:
//!  Reading an attribute must give the text the XML processor would give (references resolved,
//! literal tabs
//!  and line breaks turned into spaces),
//! and writing one must produce text that reads back unchanged.
//!  Each direction is one linear pass over the input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function decodeAttributeValue(raw: string): string;
//! export function encodeAttributeValue(text: string, quote: '"' | "'"): string;
//! ```

/// What:
/// Import the legal-character test.
/// Why:
/// Both directions reject characters XML 1.0 cannot carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isXmlChar } from './chars';
/// ```
use crate::chars::is_xml_char;
/// What:
/// Import the edit failure type.
/// Why:
/// Encoding refuses unrepresentable characters with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlEditError } from './error';
/// ```
use crate::error::XmlEditError;

/// Longest reference body (`#x10FFFF`,
/// with leading zeros) the decoder looks for before giving up.
/// A fixed bound keeps the search for `;` constant work per `&`,
/// so decoding stays linear.
const MAX_REFERENCE_BODY: usize = 32;

/// What:
///  A decoding rejection with the byte offset inside the raw text where it happened.
/// Why:
///  The parser adds the raw text's own position in the document to turn this into a positioned diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CodingError = { offset: number; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodingError {
    /// Zero-based byte offset into the raw text that was decoded.
    pub offset: usize,
    /// Explanation naming the malformed input.
    pub message: String,
}

/// What:
///  Resolve the text between `&` and `;` to a character,
/// for the five predefined entities and numeric references.
/// Why:
///  No DTD is supported,
/// so any other name is an undefined entity and the document is malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveReference(body: string): string | undefined;
/// ```
fn resolve_reference(body: &str) -> Option<char> {
    if body == "lt" {
        // What: `Some('<')` wraps the character in the present variant of `Option` (TS `T | undefined`).
        // Why: The caller needs to tell "resolved" from "not a valid reference".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '<';
        // ```
        return Some('<');
    }
    if body == "gt" {
        // What: Wrap `>` in `Some` as the present variant of `Option` (TS `'>'`).
        // Why: The caller resolves `&gt;` to this character.
        return Some('>');
    }
    if body == "amp" {
        // What: The same present variant for `&`.
        // Why: `&amp;` resolves to the ampersand character.
        return Some('&');
    }
    if body == "quot" {
        // What: The same present variant for `"`.
        // Why: `&quot;` resolves to the double quote.
        return Some('"');
    }
    if body == "apos" {
        // What: The same present variant for `'`.
        // Why: `&apos;` resolves to the single quote.
        return Some('\'');
    }
    // What: `strip_prefix` returns the text after the prefix when it matches, else `None`.
    // Why: `&#x41;` is hexadecimal and `&#65;` is decimal; only the lowercase `x` is legal XML.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hex = body.startsWith('#x') ? body.slice(2) : undefined;
    // ```
    // What: A tuple pattern binds two values: the digit slice (borrowed `&str`) and a `u32` radix.
    // `strip_prefix` returns `Some` when the prefix matched; the trailing `?` returns `None`
    // from the function when a decimal reference has no `#`.
    // Why: Hexadecimal uses base 16, decimal base 10.
    let (digits, radix): (&str, u32) = if let Some(hex) = body.strip_prefix("#x") {
        (hex, 16)
    } else {
        let decimal: &str = body.strip_prefix('#')?;
        (decimal, 10)
    };
    // What: `u32::from_str_radix` accepts a leading `+`, so the digits are checked first; `.ok()?` turns an
    //  overflow `Err` into `None` and the `?` returns that `None` from this function.
    // Why: A code point above `u32::MAX` or a sign must not slip through as a valid reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!/^[0-9a-fA-F]+$/.test(digits)) return undefined; const code = parseInt(digits, radix);
    // ```
    // What: An empty digit string is not a number.
    // Why: `&#;` and `&#x;` are malformed references.
    if digits.is_empty() {
        return None;
    }
    // What: Check every digit belongs to the radix's alphabet.
    // Why: `from_str_radix` would otherwise accept a sign or whitespace.
    for digit in digits.chars() {
        if !digit.is_digit(radix) {
            return None;
        }
    }
    // What: Parse the number; `.ok()?` turns an overflow `Err` into `None` and returns it.
    // Why: A code point outside `u32` is not a valid reference.
    let code: u32 = u32::from_str_radix(digits, radix).ok()?;
    // What: `char::from_u32` returns `Option<char>`; `?` fails on an invalid scalar value.
    // Why: Not every numeric value is a Unicode character.
    let character: char = char::from_u32(code)?;
    // What: Refuse characters XML 1.0 forbids even as references.
    // Why: Such a reference cannot make a legal document.
    if !is_xml_char(character) {
        return None;
    }
    // What: Return the resolved character as the present variant of `Option`.
    // Why: The caller substitutes it for the reference text.
    return Some(character);
}

/// What:
///  Decode raw markup text,
/// resolving references and applying the whitespace rules for the given context.
/// Why:
///  Attribute values and text content share every rule except whitespace and `]]>`,
/// so one loop serves both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeContent(raw: string, isAttribute: boolean): string;
/// ```
fn decode_content(
    raw: &str,
    is_attribute: bool,
) -> Result<String, CodingError> {
    // What: `String::with_capacity(raw.len())` allocates the output with room for the whole input.
    // Why: Decoding can only shrink the text, so one allocation suffices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output: string[] = [];
    // ```
    let mut output: String = String::with_capacity(raw.len());
    // What: `char_indices()` yields `(byte offset, char)` pairs and `.peekable()` wraps the iterator
    // so the next character can be looked at without consuming it.
    // Why: The loop needs offsets for errors and a lookahead for CRLF.
    let mut characters = raw.char_indices().peekable();
    // What: `while let Some((index, character)) = characters.next()` destructures each pair.
    // Why: Every character is checked and possibly rewritten.
    while let Some((index, character)) = characters.next() {
        if !is_xml_char(character) {
            // What: Build the directive message naming the refused code point.
            // Why: The caller needs the exact character reported.
            let message: String = format!(
                "U+{:04X} is not a character XML 1.0 allows",
                u32::from(character)
            );
            // What: `Err(CodingError { ... })` is the error variant holding a struct literal;
            // `offset: index` uses field shorthand for the local `index`.
            // Why: Position the failure at this byte.
            return Err(CodingError {
                offset: index,
                message,
            });
        }
        if character == '<' {
            // What: `.to_string()` converts the string literal into an owned `String`.
            // Why: The error message field must own its text.
            return Err(CodingError {
                offset: index,
                message: "a literal < must be written as &lt;".to_string(),
            });
        }
        if character == '&' {
            // Look at most MAX_REFERENCE_BODY + 1 bytes ahead for the closing semicolon.
            // What: `std::cmp::min` picks the smaller bound so the slice never runs past the input.
            // Why: A fixed lookahead keeps decoding linear on runs of `&`.
            let ahead_end: usize = std::cmp::min(raw.len(), index + 1 + MAX_REFERENCE_BODY + 1);
            // What: `as_bytes()` views the text as bytes, and `index + 1..ahead_end` slices a range
            // into them; `&` borrows that slice.
            // Why: References contain only ASCII delimiters, so byte scanning is exact here.
            let ahead: &[u8] = &raw.as_bytes()[index + 1..ahead_end];
            // What: `Option<usize>` starts as `None` (TS `undefined`) until `;` is seen.
            // Why: The offset of the semicolon is what lengths the reference body.
            let mut semicolon: Option<usize> = None;
            // What: `.iter().enumerate()` walks bytes by reference with their positions.
            // Why: The first `;` closes the reference.
            for (position, byte) in ahead.iter().enumerate() {
                if *byte == b';' {
                    // What: Wrap the position in `Some` and leave the loop.
                    // Why: Only the first `;` matters.
                    semicolon = Some(position);
                    break;
                }
            }
            // What: Unwrap the `Option`; the `else` branch fails when no semicolon was found.
            // Why: An unterminated reference is malformed.
            let Some(length) = semicolon else {
                // What: Borrow the fixed message, then `.to_string()` copies it into the error.
                // Why: The error struct needs an owned message.
                let message: &str =
                    "a reference starting with & has no closing ; within a reasonable length";
                return Err(CodingError {
                    offset: index,
                    message: message.to_string(),
                });
            };
            // What: Slice the reference body between `&` and `;`.
            // Why: `resolve_reference` looks up the body text.
            let body: &str = &raw[index + 1..index + 1 + length];
            // What: Resolve the body; `let Some ... else` refuses an unknown reference.
            // Why: Only predefined entities and valid numeric references are allowed.
            let Some(resolved) = resolve_reference(body) else {
                // What: `format!` builds the message with the refused body text.
                // Why: The caller needs to know which reference failed.
                let message: String =
                    format!("&{body}; is not a predefined entity or a valid character reference");
                return Err(CodingError {
                    offset: index,
                    message,
                });
            };
            output.push(resolved);
            // Skip the body and the semicolon (all ASCII, so byte offsets equal character counts).
            // What: `0..=length` is an inclusive range stepping over the body bytes and the `;`.
            // Why: The loop already consumed the `&`, so the rest must be skipped.
            for _ in 0..=length {
                characters.next();
            }
        } else if is_attribute && (character == '\t' || character == '\n') {
            // What: In an attribute, a literal tab or line feed becomes one space.
            // Why: XML attribute-value normalization requires that.
            output.push(' ');
        } else if character == '\r' {
            // CRLF is one line break; a bare CR is one too.
            // What: `peek()` looks at the next character without consuming it; the `&& let` chain
            // checks it is a line feed paired with this carriage return.
            // Why: CRLF must become one line ending, not two.
            if let Some((_, following)) = characters.peek()
                && *following == '\n'
            {
                characters.next();
            }
            // What: Emit a space in an attribute or a line feed in text.
            // Why: Both contexts normalize the line ending to their own form.
            output.push(if is_attribute { ' ' } else { '\n' });
        } else if !is_attribute && character == '>' && raw[..index].ends_with("]]") {
            // What: Refuse `>` when the two bytes before it are `]]`.
            // Why: `]]>` is forbidden in text content.
            return Err(CodingError {
                offset: index - 2,
                message: "]]> is not allowed in text content".to_string(),
            });
        } else {
            output.push(character);
        }
    }
    // What: Wrap the decoded String in `Ok`.
    // Why: The caller gets the text when every character was valid.
    return Ok(output);
}

/// What:
///  Decode the raw text between an attribute's quotes into its value.
/// Why:
///  XML 1.0 section 3.3.3:
/// a literal tab,
/// line feed or carriage return in a value becomes one space,
///  while a character reference such as `&#10;` stays the real character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeAttributeValue(raw: string): string;
/// ```
pub fn decode_attribute_value(raw: &str) -> Result<String, CodingError> {
    // What: Call the shared decoder with `true`, meaning attribute mode.
    // Why: Attribute values and text differ only in whitespace normalization.
    return decode_content(raw, true);
}

/// What:
///  Decode raw element text into its character data.
/// Why:
///  Text keeps its line breaks,
/// but CRLF and bare CR are normalized to LF as XML 1.0 section 2.11 requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeText(raw: string): string;
/// ```
pub fn decode_text(raw: &str) -> Result<String, CodingError> {
    // What: Call the shared decoder with `false`, meaning text mode.
    // Why: Element text keeps line breaks instead of folding them to spaces.
    return decode_content(raw, false);
}

/// What:
///  Encode text for an attribute written with the given quote character.
/// Why:
///  `&`,
/// `<`,
/// `>` and the quote are escaped,
/// and tab,
/// line feed and carriage return become numeric references
///  because a literal one would read back as a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeAttributeValue(text: string, quote: '"' | "'"): string;
/// ```
pub fn encode_attribute_value(
    text: &str,
    quote: char,
) -> Result<String, XmlEditError> {
    // What: Allocate an owned String with room for the input length.
    // Why: Escaping can only expand the text, and this is the common starting size.
    let mut output: String = String::with_capacity(text.len());
    // What: `.chars()` iterates the string's Unicode scalar values.
    // Why: Each character is tested and escaped individually.
    for character in text.chars() {
        if !is_xml_char(character) {
            // What: `.to_string()` creates an owned context label for the error.
            // Why: The error value must outlive this loop.
            let context: String = "attribute value".to_string();
            return Err(XmlEditError::InvalidCharacter {
                context,
                character,
            });
        }
        if character == '&' {
            // What: `push_str` appends the escaped form to the output.
            // Why: `&` starts a reference in markup.
            output.push_str("&amp;");
        } else if character == '<' {
            output.push_str("&lt;");
        } else if character == '>' {
            output.push_str("&gt;");
        } else if character == quote {
            // What: `if quote == '"' { ... } else { ... }` is a conditional expression
            // producing the escape that matches the chosen quote character.
            // Why: Only the delimiter in use needs escaping.
            output.push_str(if quote == '"' { "&quot;" } else { "&apos;" });
        } else if character == '\n' {
            output.push_str("&#10;");
        } else if character == '\r' {
            output.push_str("&#13;");
        } else if character == '\t' {
            output.push_str("&#9;");
        } else {
            // What: `push` appends one `char`.
            // Why: Ordinary characters need no escaping.
            output.push(character);
        }
    }
    // What: Wrap the finished String in `Ok`.
    // Why: Encoding only fails on an invalid character, already handled above.
    return Ok(output);
}

/// What:
///  Encode text for element content.
/// Why:
///  `&`,
/// `<` and `>` are escaped (the last so `]]>` never appears),
/// and a carriage return becomes `&#13;`
///  because a literal one would read back as a line feed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeText(text: string): string;
/// ```
pub fn encode_text(text: &str) -> Result<String, XmlEditError> {
    // What: Allocate the output String with the input's length as starting capacity.
    // Why: The escaped text replaces each character in place.
    let mut output: String = String::with_capacity(text.len());
    // What: Iterate the input's Unicode scalar values one at a time.
    // Why: Each character is checked for legality and escaped if needed.
    for character in text.chars() {
        if !is_xml_char(character) {
            // What: Create an owned context label for the error.
            // Why: The caller needs to know the refusal came from text content.
            let context: String = "text content".to_string();
            return Err(XmlEditError::InvalidCharacter {
                context,
                character,
            });
        }
        if character == '&' {
            // What: Append the escaped ampersand.
            // Why: A bare `&` would start a reference.
            output.push_str("&amp;");
        } else if character == '<' {
            output.push_str("&lt;");
        } else if character == '>' {
            output.push_str("&gt;");
        } else if character == '\r' {
            output.push_str("&#13;");
        } else {
            // What: Append an ordinary character unchanged.
            // Why: Only markup-significant characters need escapes.
            output.push(character);
        }
    }
    // What: Wrap the finished String in `Ok`.
    // Why: Encoding returns text when every character was legal.
    return Ok(output);
}

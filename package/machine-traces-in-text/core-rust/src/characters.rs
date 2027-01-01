//! What:
//!     The characters a line is read through and the words it is cut into.
//! Why:
//!     Every classifier reads shapes in tokens and asks the same character questions,
//!     so one module decides what a word is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-characters.ts
//! ```

/// What:
///     Whether a byte continues a machine's name:
///     an ASCII letter or digit.
/// Why:
///     `zz-live-onex` is a different label than `zz-live-one`,
///     while a hyphen
///     before or after a label is punctuation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// extendsALabel('x'); // true
/// ```
pub(crate) fn extends_a_label(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric();
}

/// What:
///     Whether a byte is an ASCII digit.
/// Why:
///     Address groups,
///     account numbers and line numbers all count digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAsciiDigit('7'); // true
/// ```
pub(crate) fn is_ascii_digit(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///     Whether a byte is a hexadecimal digit of either case.
/// Why:
///     Identifiers,
///     key names and address groups are written in hex.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isHexDigit('f'); // true
/// ```
pub(crate) fn is_hex_digit(byte: u8) -> bool {
    return byte.is_ascii_hexdigit();
}

/// What:
///     Whether a byte belongs to a digest or key material.
/// Why:
///     Fingerprints and public key material are base64,
///     and one digest uses colons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isBase64('A'); // true
/// ```
pub(crate) fn is_base64(byte: u8) -> bool {
    return extends_a_label(byte) || matches!(byte, b'+' | b'/' | b'=' | b':');
}

/// What:
///     Whether a byte may stand in a word of a line.
/// Why:
///     One word holds a whole URL,
///     address with its port,
///     or path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isTokenCharacter(':'); // true
/// ```
fn is_token_character(byte: u8) -> bool {
    return extends_a_label(byte) || matches!(byte, b'-' | b'_' | b':' | b'/' | b'+' | b'@' | b'.');
}

/// What:
///     One word of a line:
///     its start position in bytes and its borrowed text.
/// Why:
///     A caller compares a shape's position with the line that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TokenInLine = { readonly at: number; readonly text: string };
/// ```
pub(crate) struct Token<'a> {
    /// Where in the line the word starts.
    pub(crate) at: usize,
    /// The word itself,
    /// borrowed from the line.
    pub(crate) text: &'a str,
}

/// What:
///     Splits a line into its words.
/// Why:
///     Address,
///     identifier,
///     account and key readers all read the same words,
///     in the order they stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tokensIn('it answered on 10.0.0.5:22');
/// ```
pub(crate) fn tokens_in(line: &str) -> Vec<Token<'_>> {
    let bytes = line.as_bytes();
    let mut tokens: Vec<Token<'_>> = Vec::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if !is_token_character(bytes[index]) {
            index += 1;
            continue;
        }
        let start: usize = index;
        while index < bytes.len() && is_token_character(bytes[index]) {
            index += 1;
        }
        tokens.push(Token {
            at: start,
            text: &line[start..index],
        });
    }
    return tokens;
}

/// What:
///     Cuts the trailing periods off a word.
/// Why:
///     A sentence puts a period after an address or label,
///     and a shape cannot use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutTrailingDots(`${host}.`);
/// ```
pub(crate) fn without_trailing_dots(text: &str) -> &str {
    return text.trim_end_matches('.');
}

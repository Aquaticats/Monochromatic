//! What:
//!     Masks provider addresses,
//!     identifiers,
//!     links and account names in Beam command output,
//!     and cuts a long output to its two ends.
//! Why:
//!     No identifier or address may reach a listing row or an error sentence,
//!     and today's Beam messages quote a bounded excerpt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam-command-runner.ts: maskBeamText, and command-output-excerpt.ts
//! ```

/// Characters quoted from each end of a long command output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTED_END_CHARACTERS = 1_000;
/// ```
const QUOTED_END_CHARACTERS: usize = 1_000;

/// How many groups an IPv4 address has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IPV4_GROUP_COUNT = 4;
/// ```
const IPV4_GROUP_COUNT: usize = 4;

/// Longest one decimal group of an IPv4 address,
/// in digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IPV4_GROUP_MAX_DIGITS = 3;
/// ```
const IPV4_GROUP_MAX_DIGITS: usize = 3;

/// Shortest token treated as an address or UUID shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADDRESS_SHAPE_MIN_LENGTH = 8;
/// ```
const ADDRESS_SHAPE_MIN_LENGTH: usize = 8;

/// Fewest separators a token needs to look like an address or UUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADDRESS_SHAPE_MIN_SEPARATORS = 2;
/// ```
const ADDRESS_SHAPE_MIN_SEPARATORS: usize = 2;

/// Shortest token treated as a long provider identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTIFIER_MIN_LENGTH = 20;
/// ```
const IDENTIFIER_MIN_LENGTH: usize = 20;

/// Prefix of a Beam VM identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_IDENTIFIER_PREFIX = 'vm-';
/// ```
const VM_IDENTIFIER_PREFIX: &str = "vm-";

/// Shortest name after that prefix treated as an identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_IDENTIFIER_MIN_BODY = 8;
/// ```
const VM_IDENTIFIER_MIN_BODY: usize = 8;

/// Whether a character is a hexadecimal digit.
/// What:
///     `fn is_hex_digit(c: char) -> bool` accepts `0`-`9`,
///     `a`-`f` and `A`-`F`.
///     Its sibling is `is_decimal_digit`,
/// which accepts only `0`-`9`.
/// Why:
///     Address and identifier shapes are recognised by this alphabet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHexDigit = (c: string) => /^[0-9a-fA-F]$/.test(c);
/// ```
fn is_hex_digit(character: char) -> bool {
    return character.is_ascii_digit()
        || ('a'..='f').contains(&character)
        || ('A'..='F').contains(&character);
}

/// Whether a character belongs to an identifier's alphabet.
/// What:
///     `fn is_identifier_char(c: char) -> bool` accepts ASCII letters,
///     digits,
///     hyphen and underscore.
///     Its sibling is `is_token_separator`,
/// which ends a token.
/// Why:
///     A long token of this alphabet is masked as a provider identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isIdentifierChar = (c: string) => isHexDigit(c) || c === '-' || c === '_' || /[g-zG-Z]/.test(c);
/// ```
fn is_identifier_char(character: char) -> bool {
    return is_hex_digit(character)
        || character == '-'
        || character == '_'
        || ('g'..='z').contains(&character)
        || ('G'..='Z').contains(&character);
}

/// Whether a character separates words in Beam's output.
/// What:
///     `fn is_token_separator(c: char) -> bool` accepts whitespace and the punctuation that ends a token.
///     Its sibling is `is_identifier_char`,
/// which continues one.
/// Why:
///     Masking scans one whole token at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTokenSeparator = (c: string) => ' \t\n\r"\'(),;<>[]{}'.includes(c);
/// ```
pub(crate) fn is_token_separator(character: char) -> bool {
    return matches!(
        character,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '"'
            | '\''
            | '('
            | ')'
            | ','
            | ';'
            | '<'
            | '>'
            | '['
            | ']'
            | '{'
            | '}'
    );
}

/// Whether a character is a decimal digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDecimalDigit = (c: string) => c >= '0' && c <= '9';
/// ```
fn is_decimal_digit(character: char) -> bool {
    return character.is_ascii_digit();
}

/// Whether a token looks like an IPv4 address.
/// What:
///     `fn looks_like_an_ipv4(token: &str) -> bool` requires four dot-separated groups of one to three decimal digits.
///     Its sibling is `looks_like_an_address_or_uuid`,
/// which matches IPv6 and UUID shapes.
/// Why:
///     Such a token is masked before it can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAnIpv4 = (token) => { const groups = token.split('.'); ... };
/// ```
fn looks_like_an_ipv4(token: &str) -> bool {
    // What: the dot-separated groups of the token, collected once.
    // Why:  the count and each group's shape decide the answer.
    let groups: Vec<&str> = token.split('.').collect();
    if groups.len() != IPV4_GROUP_COUNT {
        return false;
    }
    for group in groups {
        // What: this group's length in characters.
        // Why:  an empty group or one over three digits is not an IPv4 address.
        let length: usize = group.chars().count();
        if length == 0 || length > IPV4_GROUP_MAX_DIGITS {
            return false;
        }
        for character in group.chars() {
            if !is_decimal_digit(character) {
                return false;
            }
        }
    }
    return true;
}

/// Whether a token looks like an IPv6 address or a UUID.
/// What:
///     `fn looks_like_an_address_or_uuid(token: &str) -> bool` requires at least eight characters,
///     two separators and only hexadecimal digits,
///     separators and dots.
///     Its sibling is `looks_like_an_ipv4`,
/// which matches dotted decimal groups.
/// Why:
///     Such a token is masked before it can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAddressOrUuid = (token) => { ... };
/// ```
fn looks_like_an_address_or_uuid(token: &str) -> bool {
    // What: the token's length in UTF-16 code units, as JavaScript counts it.
    // Why:  today's minimum is measured in the same units.
    let length: usize = utf16_length(token);
    if length < ADDRESS_SHAPE_MIN_LENGTH {
        return false;
    }
    // What: how many `:` or `-` characters the token holds.
    // Why:  at least two separators are required.
    let mut separators: usize = 0;
    for character in token.chars() {
        if character == ':' || character == '-' {
            separators += 1;
        }
    }
    if separators < ADDRESS_SHAPE_MIN_SEPARATORS {
        return false;
    }
    for character in token.chars() {
        if is_hex_digit(character) || character == ':' || character == '-' || character == '.' {
            continue;
        }
        return false;
    }
    return true;
}

/// Whether a token looks like a long provider identifier or secret.
/// What:
///     `fn looks_like_an_identifier(token: &str) -> bool` matches a name beginning `vm-` with a long identifier body,
///     or any identifier-shaped token of at least twenty characters holding a digit.
///     Its sibling is `looks_like_an_address_or_uuid`,
/// which matches address punctuation.
/// Why:
///     Such a token is masked before it can reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAnIdentifier = (token) => { ... };
/// ```
fn looks_like_an_identifier(token: &str) -> bool {
    if token.starts_with(VM_IDENTIFIER_PREFIX)
        && utf16_length(token) > (VM_IDENTIFIER_PREFIX.len() + VM_IDENTIFIER_MIN_BODY)
    {
        // What: the token's characters after the `vm-` prefix.
        // Why:  every one must belong to the identifier alphabet.
        let body: &str = &token[VM_IDENTIFIER_PREFIX.len()..];
        for character in body.chars() {
            if !is_identifier_char(character) {
                return false;
            }
        }
        return true;
    }
    if utf16_length(token) < IDENTIFIER_MIN_LENGTH {
        return false;
    }
    // What: whether the token carries a decimal digit.
    // Why:  today's shape requires at least one digit.
    let mut has_digit: bool = false;
    for character in token.chars() {
        if !is_identifier_char(character) {
            return false;
        }
        if is_decimal_digit(character) {
            has_digit = true;
        }
    }
    return has_digit;
}

/// Count a text's UTF-16 code units.
/// What:
///     `fn utf16_length(text: &str) -> usize` counts the units JavaScript's `string.length` counts.
///     Its sibling is `text.len()`,
/// which counts UTF-8 bytes.
/// Why:
///     Today's threshold checks and padding measure JavaScript string lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utf16Length = (text) => text.length;
/// ```
pub(crate) fn utf16_length(text: &str) -> usize {
    return text.encode_utf16().count();
}

/// Quote a long command output's two ends without exceeding today's size.
/// What:
///     `fn excerpt_of_command_output(text: &str) -> String` returns a short text unchanged,
///     or its first and last thousand UTF-16 units with the left-out byte count between.
///     Its sibling is today's `excerptOfCommandOutput`.
/// Why:
///     A huge Beam error must stay readable and bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excerptOfCommandOutput(text) { ... }
/// ```
pub(crate) fn excerpt_of_command_output(text: &str) -> String {
    // What: the text's UTF-16 units, the unit JavaScript slices count.
    // Why:  the two quoted ends are cut on the same boundaries today's code uses.
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS {
        return text.to_owned();
    }
    // What: the quoted beginning and end as text.
    // Why:  both are printed around the left-out byte count.
    let beginning: String = String::from_utf16_lossy(&units[..QUOTED_END_CHARACTERS]);
    let end: String = String::from_utf16_lossy(&units[units.len() - QUOTED_END_CHARACTERS..]);
    // What: bytes quoted at both ends and bytes in the whole text.
    // Why:  today's message states how many bytes the middle lost.
    let quoted_bytes: usize = beginning.len() + end.len();
    let total_bytes: usize = text.len();
    return format!(
        "{beginning}\n[... {} of {total_bytes} bytes left out ...]\n{end}",
        total_bytes - quoted_bytes
    );
}

/// Replace what looks like a provider's address,
/// identifier,
/// link or account in one output with `<masked>`,
/// and cut a long output to its two ends.
/// What:
///     `pub(crate) fn mask_beam_text(text: &str) -> String` scans once,
///     masks URLs whole and every token matching an address,
///     UUID,
///     email or long identifier.
///     Its sibling is today's `maskBeamText`.
/// Why:
///     No identifier or address may reach a listing line or an error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskBeamText(text: string): string { ... }
/// ```
pub(crate) fn mask_beam_text(text: &str) -> String {
    // What: the output pieces collected in order.
    // Why:  each piece is the original text or one `<masked>` marker.
    let mut output: Vec<String> = Vec::new();
    // What: where the scan stands, as a byte index in `text`.
    // Why:  every token starts and ends on character boundaries.
    let mut index: usize = 0;
    while index < text.len() {
        // What: the rest of the text from the scan cursor.
        // Why:  a URL is recognised by its leading `https://` or `http://`.
        let rest: &str = &text[index..];
        let url_start: bool = rest.starts_with("https://") || rest.starts_with("http://");
        if url_start {
            index += if rest.starts_with("https://") {
                "https://".len()
            } else {
                "http://".len()
            };
            // What: advance through every character until a token separator.
            // Why:  a URL is masked whole, including its path and query.
            while let Some(character) = text[index..].chars().next() {
                if is_token_separator(character) {
                    break;
                }
                index += character.len_utf8();
            }
            output.push(String::from("<masked>"));
            continue;
        }
        // What: the character at the scan cursor.
        // Why:  a separator stays as it is and everything else starts a token.
        let character: char = match text[index..].chars().next() {
            Some(found) => found,
            None => break,
        };
        if is_token_separator(character) {
            output.push(character.to_string());
            index += character.len_utf8();
            continue;
        }
        // What: where this token starts.
        // Why:  its slice is tested once its end is known.
        let token_start: usize = index;
        while index < text.len() {
            // What: the character now at the cursor.
            // Why:  a separator ends the token without belonging to it.
            let next_character: char = match text[index..].chars().next() {
                Some(found) => found,
                None => break,
            };
            if is_token_separator(next_character) {
                break;
            }
            index += next_character.len_utf8();
        }
        // What: the complete token.
        // Why:  its shape decides whether it is masked.
        let token: &str = &text[token_start..index];
        let masked: bool = looks_like_an_ipv4(token)
            || looks_like_an_address_or_uuid(token)
            || looks_like_an_identifier(token)
            || (token.contains('@') && token.contains('.'));
        output.push(if masked {
            String::from("<masked>")
        } else {
            token.to_owned()
        });
    }
    // What: all pieces joined into one text.
    // Why:  the excerpt judges and cuts the masked whole.
    let joined: String = output.concat();
    return excerpt_of_command_output(joined.as_str());
}

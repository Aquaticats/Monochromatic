//! What:
//!     Recognizes the two literals that only Rust has,
//!     at one position of a line.
//! Why:
//!     A raw string closes differently from every other string,
//!     and `'a'` is a character while `'a` is a lifetime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rust-literals.ts
//! ```

/// What:
///     The length of a Rust raw-string prefix and opening quote at a position,
///     together with how many `#` characters close it.
///     `Option<(usize, usize)>` is either nothing or a pair of two counts,
///     like a TS tuple or `undefined`.
/// Why:
///     `r#"..."#` has a closing marker made from the same number of `#` characters,
///     and its opening looks like other text if read one character at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustRawStringPrefix(characters: string[], at: number): [number, number] | undefined
/// ```
pub(crate) fn rust_raw_string_prefix(
    characters: &[char],
    at: usize,
) -> Option<(usize, usize)> {
    let mut index = at;
    // What:     `?` returns None from this function when the character is missing.
    // Why:      The prefix reader stops cleanly at the end of a line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = characters[index]; if (first === undefined) return undefined;
    // ```
    let first = *characters.get(index)?;
    if first == 'r' {
        index += 1;
    } else if (first == 'b' || first == 'c') && characters.get(index + 1) == Some(&'r') {
        index += 2;
    } else {
        return None;
    }
    let mut hashes: usize = 0;
    while characters.get(index) == Some(&'#') {
        hashes += 1;
        index += 1;
    }
    if characters.get(index) != Some(&'"') {
        return None;
    }
    return Some((index + 1 - at, hashes));
}

/// What:
///     The number of characters of a Rust character literal at a position,
///     or nothing when the apostrophe starts a lifetime such as `'a`.
/// Why:
///     A brace inside `'{'` is a character,
///     not a block boundary,
///     while a lifetime apostrophe must not swallow the code up to a later quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustCharLiteralLength(characters: string[], at: number): number | undefined
/// ```
pub(crate) fn rust_char_literal_length(
    characters: &[char],
    at: usize,
) -> Option<usize> {
    if characters.get(at) != Some(&'\'') {
        return None;
    }
    let first = at + 1;
    let first_character = *characters.get(first)?;
    if first_character == '\\' {
        let mut index = first + 1;
        let escaped = *characters.get(index)?;
        if escaped == 'u' && characters.get(index + 1) == Some(&'{') {
            index += 2;
            while index < characters.len() && characters[index] != '}' {
                index += 1;
            }
            if characters.get(index) != Some(&'}') {
                return None;
            }
            index += 1;
        } else if escaped == 'x' {
            index += 3;
        } else {
            index += 1;
        }
        if characters.get(index) != Some(&'\'') {
            return None;
        }
        return Some(index + 1 - at);
    }
    if first_character == '\'' || characters.get(first + 1) != Some(&'\'') {
        return None;
    }
    return Some(first + 2 - at);
}

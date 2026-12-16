//! What:
//!  Character classes from the XML 1.0 (fifth edition) grammar:
//! legal characters,
//! name characters,
//! whitespace.
//! Why:
//!  Well-formedness checking and name validation for new elements both need the same exact classes,
//!  so they live in one small module with no other logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isXmlChar(character: string): boolean;
//! export function isXmlName(text: string): boolean;
//! ```

/// What:
///  True when `character` may appear anywhere in an XML 1.0 document (the `Char` production).
/// Why:
///  Control characters other than tab,
/// line feed and carriage return,
/// and U+FFFE and U+FFFF,
/// make a document malformed even inside a comment,
/// and cannot be written as a character reference either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isXmlChar(character: string): boolean;
/// ```
pub fn is_xml_char(character: char) -> bool {
    // What: `u32::from(character)` converts a `char` into its numeric code point (sibling `as u32` casts).
    // Why: The grammar is stated as code point ranges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const codePoint = character.codePointAt(0)!;
    // ```
    let code: u32 = u32::from(character);
    // What: The three short-circuit checks accept tab, line feed and carriage return by number.
    // Why: XML lists those three control characters as legal even though most controls are not.
    if code == 0x9 || code == 0xA || code == 0xD {
        return true;
    }
    // What: Each `a..=b` is a numeric range with both ends included (a TS `code >= a && code <= b` test),
    // and `&code` lends the number to `.contains()` instead of copying it.
    // Why: XML states the remaining legal characters as three inclusive code-point ranges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (code >= 0x20 && code <= 0xD7FF) || (code >= 0xE000 && code <= 0xFFFD) || (code >= 0x10000 && code <= 0x10FFFF);
    // ```
    return (0x20..=0xD7FF).contains(&code)
        || (0xE000..=0xFFFD).contains(&code)
        || (0x10000..=0x10FFFF).contains(&code);
}

/// What:
///  True for the four whitespace bytes XML allows between markup:
/// space,
/// tab,
/// line feed,
/// carriage return.
/// Why:
///  XML whitespace is narrower than Unicode whitespace,
/// so `char::is_whitespace` would accept malformed input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isXmlSpace(byte: number): boolean { return [0x20, 0x9, 0xA, 0xD].includes(byte); }
/// ```
pub fn is_xml_space(byte: u8) -> bool {
    // What: `b' '` is a byte literal (a number, not a one-character string), and `\t`, `\n`, `\r`
    // are the escape sequences for tab, line feed and carriage return.
    // Why: The scanner works over UTF-8 bytes, so looking for one of four exact byte values is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return byte === 0x20 || byte === 0x09 || byte === 0x0A || byte === 0x0D;
    // ```
    return byte == b' ' || byte == b'\t' || byte == b'\n' || byte == b'\r';
}

/// What:
///  True when `character` may start an XML name (the `NameStartChar` production).
/// Why:
///  Element and attribute names must start with a letter-like character,
/// underscore or colon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNameStartChar(character: string): boolean;
/// ```
pub fn is_name_start_char(character: char) -> bool {
    // What: Convert the character to its numeric code point again, as in `is_xml_char`.
    // Why: The grammar gives most name-start characters as code-point ranges.
    let code: u32 = u32::from(character);
    // What: Colon, underscore and ASCII letters are the short listed cases.
    // Why: Those accepted forms are not written as ranges.
    if character == ':' || character == '_' || character.is_ascii_alphabetic() {
        return true;
    }
    // What: A chain of inclusive code-point ranges, one `||` branch per range.
    // Why: XML's NameStartChar production lists exactly these ranges.
    return (0xC0..=0xD6).contains(&code)
        || (0xD8..=0xF6).contains(&code)
        || (0xF8..=0x2FF).contains(&code)
        || (0x370..=0x37D).contains(&code)
        || (0x37F..=0x1FFF).contains(&code)
        || (0x200C..=0x200D).contains(&code)
        || (0x2070..=0x218F).contains(&code)
        || (0x2C00..=0x2FEF).contains(&code)
        || (0x3001..=0xD7FF).contains(&code)
        || (0xF900..=0xFDCF).contains(&code)
        || (0xFDF0..=0xFFFD).contains(&code)
        || (0x10000..=0xEFFFF).contains(&code);
}

/// What:
///  True when `character` may continue an XML name (the `NameChar` production).
/// Why:
///  Names also allow digits,
/// hyphen,
/// period and a few combining marks after the first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNameChar(character: string): boolean;
/// ```
pub fn is_name_char(character: char) -> bool {
    // What: Every character allowed to start a name is also allowed to continue one.
    // Why: That reuses the larger start-name grammar instead of repeating it.
    if is_name_start_char(character) {
        return true;
    }
    // What: Convert the character to a numeric code point, as above.
    // Why: The extra continuation marks are listed by number.
    let code: u32 = u32::from(character);
    // What: Hyphen, period, ASCII digits and the middle dot U+00B7 are the literal continuation cases.
    // Why: They are not part of the start-name grammar.
    if character == '-' || character == '.' || character.is_ascii_digit() || code == 0xB7 {
        return true;
    }
    // What: Two more inclusive code-point ranges cover combining marks.
    // Why: XML's NameChar production allows those marks after the first character.
    return (0x300..=0x36F).contains(&code) || (0x203F..=0x2040).contains(&code);
}

/// What:
///  True when `text` is a non-empty XML Name.
/// Why:
///  Element and attribute names a caller supplies are written into markup,
/// so they must be proven names
///  before they can break out of a tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isXmlName(text: string): boolean;
/// ```
pub fn is_xml_name(text: &str) -> bool {
    // What: `chars()` yields the string's Unicode scalar values one at a time (a `char` iterator).
    // Why: Names are defined per scalar, and the first scalar follows a different rule than the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...text];
    // ```
    let mut characters: std::str::Chars<'_> = text.chars();
    // What: `if let Some(first) = ...` runs the block only when the iterator produced a value.
    // Why: An empty string has no first character and is not a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = characters.shift(); if (first === undefined) return false;
    // ```
    // What: `characters.next()` returns the next character wrapped in `Option`
    // (present `Some` or absent `None`); `if let` enters only for `Some`.
    // Why: An empty name has no first character, so it must return false.
    if let Some(first) = characters.next() {
        // What: The first character is checked against the stricter start-name rule.
        // Why: XML names allow more characters after the first.
        if !is_name_start_char(first) {
            return false;
        }
        // What: The remaining characters arrive one at a time from the same iterator.
        // Why: Every later character only has to satisfy the continuation rule.
        for character in characters {
            if !is_name_char(character) {
                return false;
            }
        }
        // What: Falling off this block without returning false returns true.
        // Why: The first character started a name and every later character continued it.
        return true;
    }
    // What: The loop got no first character.
    // Why: An empty string is not an XML name.
    return false;
}

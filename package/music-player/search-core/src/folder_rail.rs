//! Collation key shared by the folder rail and Search.
//!
//! What:
//! `collation_key` lowercases,
//! decomposes to NFD,
//! then drops the combining marks.
//! Why:
//! the folder rail and Search order names the same way,
//! so both call this one function instead of keeping separate copies.

/// Adds the Unicode normalization iterators to strings.
use unicode_normalization::UnicodeNormalization;
/// Tests whether a character is a combining mark.
use unicode_normalization::char::is_combining_mark;

/// What:
///      `pub fn collation_key(text: &str) -> String`.
///  Lowercases,
///  decomposes to NFD,
///  then drops the combining marks.
/// Why:
///       Stands in for the Kotlin `Collator` at PRIMARY strength with canonical decomposition.
///  Accented letters then compare equal to their base letters,
///  so `Ё` sorts with `Е`.
///  Lowercasing runs first so that a character such as `İ` loses its mark too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const collationKey = (s: string) => s.toLowerCase().normalize("NFD").replace(/\p{M}/gu, "");
/// ```
pub fn collation_key(text: &str) -> String {
    let lowered = text.to_lowercase();
    let mut stripped = String::new();
    for character in lowered.nfd() {
        if !is_combining_mark(character) {
            stripped.push(character);
        }
    }
    return stripped;
}

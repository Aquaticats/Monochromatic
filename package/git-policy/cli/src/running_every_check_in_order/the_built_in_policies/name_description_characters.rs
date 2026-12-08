//! What:
//!  One character of a name,
//!  and where a word begins in a run of them:
//!  the reading the oxlint rule `no-low-information-symbol-description` makes in its own `tokenize.ts`.
//! Why:
//!  The name policy must reach the lint rule's verdict,
//!  and that verdict starts from a word count.
//!  A word ends at a separator and at a change of case,
//!  so both facts live here rather than inside the splitter that uses them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! charKind('7'); // 'digit'
//! ```

/// What:
///  `pub(crate) enum CharKind` is what one character is:
///  a digit,
///  an uppercase letter,
///  a lowercase letter,
///  or a separator (whitespace and punctuation alike).
///  An `enum` is a closed set of named alternatives;
///  `#[derive(...)]` asks the compiler to generate copying (`Clone`,
///  `Copy`),
///  debug printing (`Debug`) and `==` (`Eq`,
///  `PartialEq`).
/// Why:
///  The splitter decides where a word starts by comparing one character's kind with its neighbours',
///  so these four kinds are its whole vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CharKind = 'digit' | 'upper' | 'lower' | 'separator';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CharKind {
    /// A character from `0` to `9`.
    Digit,
    /// A letter whose uppercase form is the character itself.
    Upper,
    /// A letter whose lowercase form is the character itself.
    Lower,
    /// Anything else.
    Separator,
}

/// What:
///  `pub(crate) fn char_kind(character: char) -> CharKind` answers what one character is.
///  `char` is one Unicode scalar value,
///  the type Rust's string iteration hands out;
///  the sibling a reader might expect is `u8`,
///  which holds one byte and no character above U+00FF.
/// Why:
///  A name may hold any character its author typed,
///  and every one of them is classified once.
/// Gotcha:
///  Case is decided by comparing the character with its own uppercase and lowercase forms,
///  never by a range of code points,
///  as the rule's own `charKind` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function charKind(char: string): CharKind {
///   if (char >= '0' && char <= '9') return 'digit';
///   if (char.toLowerCase() !== char.toUpperCase()) return char === char.toUpperCase() ? 'upper' : 'lower';
///   return 'separator';
/// }
/// ```
pub(crate) fn char_kind(character: char) -> CharKind {
    if character.is_ascii_digit() {
        return CharKind::Digit;
    }
    // What: `.collect::<String>()` builds an owned `String` from what a case mapping answers;
    //       `.to_lowercase()` and `.to_uppercase()` each answer an iterator, because one character's case may be
    //       several characters (`ß` uppercases to `SS`).
    // Why:  Comparing the two whole forms is how the rule asks whether a character has case at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lower = char.toLowerCase();
    // const upper = char.toUpperCase();
    // ```
    let lower: String = character.to_lowercase().collect::<String>();
    let upper: String = character.to_uppercase().collect::<String>();
    if lower == upper {
        return CharKind::Separator;
    }
    // What: `character.to_string()` is an owned `String` holding this one character, compared with the uppercased
    //       form.
    // Why:  A character that is its own uppercase is uppercase; every other cased character is lowercase here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return char === upper ? 'upper' : 'lower';
    // ```
    if character.to_string() == upper {
        return CharKind::Upper;
    }
    return CharKind::Lower;
}

/// What:
///  `fn char_kind_at(characters: &[char], index: isize) -> CharKind` answers the kind of the character at one
///  position,
///  and `CharKind::Separator` for a position outside the name.
///  `&[char]` is a borrowed,
///  read-only list;
///  the sibling `&str` would hold the same text but would be re-walked for every position.
///  `isize` is a signed index type wide enough for any list;
///  the siblings a reader might expect are `usize`,
///  which cannot hold `-1`,
///  and `i64`.
/// Why:
///  A word boundary is found by looking one position back and one forward,
///  and at either end of the name there is no neighbour to read.
/// Gotcha:
///  `isize` and not `usize`,
///  because `index - 1` at the first position is asked and must be answerable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function charKindAt(text: string, index: number): CharKind {
///   if (index < 0 || index >= text.length) return 'separator';
///   return charKind(text.charAt(index));
/// }
/// ```
fn char_kind_at(
    characters: &[char],
    index: isize,
) -> CharKind {
    // What: `usize::try_from(index)` turns the signed index into a list index, or answers nothing for a negative
    //       one; `let Ok(...) else { ... }` unwraps it or returns.
    // Why:  A negative position is outside every name, and `.get` answers `None` past the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (index < 0) return 'separator';
    // ```
    let Ok(position) = usize::try_from(index) else {
        return CharKind::Separator;
    };
    // What: `.get(position)` answers `Option<&char>`: the character there, or nothing.
    // Why:  A position past the last character has no kind of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const character = text[position];
    // if (character === undefined) return 'separator';
    // ```
    let Some(character) = characters.get(position) else {
        return CharKind::Separator;
    };
    // `*character` reads the `char` the borrowed one points at, because `CharKind` is taken by value.
    return char_kind(*character);
}

/// What:
///  `pub(crate) fn is_word_boundary(characters: &[char], index: isize) -> bool` answers whether the character at `index`
///  begins a new word inside a run of non-separators.
///  `bool` is true or false.
/// Why:
///  Two case changes begin a word:
///  a lowercase or digit character followed by an uppercase one
///  (`runWith`,
///  `e2eSlice`),
///  and the last letter of an acronym run when a lowercase letter follows it
///  (`HTTPRequest`).
///  Without them a camel-case name would count as one word and the rule's count would differ from the policy's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWordBoundary(text: string, index: number): boolean {
///   const previous = charKindAt(text, index - 1);
///   const kind = charKindAt(text, index);
///   const next = charKindAt(text, index + 1);
///   return ((previous === 'lower' || previous === 'digit') && kind === 'upper')
///     || (previous === 'upper' && kind === 'upper' && next === 'lower');
/// }
/// ```
pub(crate) fn is_word_boundary(
    characters: &[char],
    index: isize,
) -> bool {
    // What: Three kinds, one per position the boundary reads.
    // Why:  Each comparison below needs one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previous = charKindAt(text, index - 1);
    // ```
    let previous: CharKind = char_kind_at(characters, index - 1);
    let kind: CharKind = char_kind_at(characters, index);
    let next: CharKind = char_kind_at(characters, index + 1);
    // What: A lowercase or digit character followed by an uppercase one.
    // Why:  `runWith` and `e2eSlice` cut a word before the capital.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lowerOrDigitToUpper = (previous === 'lower' || previous === 'digit') && kind === 'upper';
    // ```
    let lower_or_digit_to_upper: bool = ((previous == CharKind::Lower)
        || (previous == CharKind::Digit))
        && (kind == CharKind::Upper);
    // What: An uppercase run that ends where a lowercase letter follows.
    // Why:  `HTTPRequest` is `HTTP` and `Request`, not one word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acronymToWord = previous === 'upper' && kind === 'upper' && next === 'lower';
    // ```
    let acronym_to_word: bool =
        (previous == CharKind::Upper) && (kind == CharKind::Upper) && (next == CharKind::Lower);
    return lower_or_digit_to_upper || acronym_to_word;
}

/// One character's kind,
/// and where a word begins.
#[cfg(test)]
#[path = "name_description_characters_tests.rs"]
mod tests;

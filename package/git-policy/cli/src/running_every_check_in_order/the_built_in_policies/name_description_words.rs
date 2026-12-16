//! What:
//!  Splitting a branch or worktree name into its words,
//!  and the lowercase copies another check compares.
//!  The splitting is the oxlint rule `no-low-information-symbol-description`'s (`tokenize.ts`).
//! Why:
//!  The name policy must reach the rule's verdict,
//!  and the verdict is a fact about words:
//!  how many a name has and which of them are different.
//!  A second splitter,
//!  however careful,
//!  would answer differently on one name and the policy would stop following the rule.
//! Gotcha:
//!  A separator ends a word,
//!  and so does a change of case inside a run of letters:
//!  `runWithContext` is three words,
//!  which a reader who expects hyphen splitting alone would not guess.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! splitDescriptionWords('feat/ccc-push'); // ['feat', 'ccc', 'push']
//! ```

use crate::running_every_check_in_order::the_built_in_policies::name_description_characters::{
    CharKind,
    char_kind,
    is_word_boundary,
};

/// What:
///  `pub(crate) fn split_description_words(description: &str) -> Vec<String>` splits a name into its words.
///  `&str` borrows the name;
///  `Vec<String>` is an owned,
///  growable list of owned words,
///  whose siblings are `&[String]` (borrowed) and `[String; N]` (fixed length).
/// Why:
///  The verdict counts these words and compares them,
///  and the caller keeps them past the borrowed name.
/// Gotcha:
///  Casing is kept,
///  because one check reads it (`STATE IS UNKNOWN` is refused for it);
///  {@link lower_words} makes the copies another check compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitDescriptionWords(description: string): string[];
/// ```
pub(crate) fn split_description_words(description: &str) -> Vec<String> {
    // What: `.chars().collect::<Vec<char>>()` walks the name once and keeps its characters,
    // so a neighbour can be read at any position.
    // Why: The splitter looks one position back and forward, which a one-pass iterator cannot do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...description];
    // ```
    let characters: Vec<char> = description.chars().collect::<Vec<char>>();
    // What: `Vec::<String>::new()` is an empty list the loop fills; `mut` allows `push`.
    // Why: It holds the words in the order they appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = [];
    // ```
    let mut words: Vec<String> = Vec::<String>::new();
    // What: `String::new()` is the word being assembled, empty at the start of each one.
    // Why: A word is pushed only when it is complete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = '';
    // ```
    let mut current: String = String::new();
    // What: `.enumerate()` visits each character with its position; `position as isize` is the signed index the
    // boundary reader takes.
    // Why: Every character is a separator, a word start, or part of the word being built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, character] of characters.entries()) { /* ... */ }
    // ```
    for (position, character) in characters.iter().enumerate() {
        let index: isize = position as isize;
        if char_kind(*character) == CharKind::Separator {
            if !current.is_empty() {
                // What: `core::mem::take(&mut current)` moves the finished word out of `current` and leaves an empty
                // `String` there; `.push(...)` puts the moved word in the list.
                // Why: The word ended at this separator, and the next one starts empty.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // words.push(current);
                // current = '';
                // ```
                words.push(core::mem::take(&mut current));
            }
            continue;
        }
        if (!current.is_empty()) && is_word_boundary(characters.as_slice(), index) {
            // The same move: a case change ends the word before it, and the next word starts empty.
            words.push(core::mem::take(&mut current));
        }
        // What: `.push(*character)` appends the character to the word being built.
        // Why: `String` grows one character at a time here, which is what assembling a word means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current += character;
        // ```
        current.push(*character);
    }
    if !current.is_empty() {
        words.push(current);
    }
    return words;
}

/// What:
///  `pub(crate) fn lower_words(words: &[String]) -> Vec<String>` answers the lowercase copy of every word.
///  `&[String]` borrows the words;
///  `Vec<String>` owns the copies.
/// Why:
///  Two checks compare words without regard to case,
///  and the original casing stays for the check that reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lowerWords(words: string[]): string[] {
/// return words.map((word) => word.toLowerCase());
/// }
/// ```
pub(crate) fn lower_words(words: &[String]) -> Vec<String> {
    // What: `Vec::<String>::with_capacity(words.len())` is an empty list with room for every copy;
    // its siblings are `Vec::new()`, which grows as it goes, and `Vec::with_capacity` on a guessed size.
    // Why: The length is known, so no copy resizes the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lowered: string[] = [];
    // ```
    let mut lowered: Vec<String> = Vec::<String>::with_capacity(words.len());
    for word in words {
        // `.to_lowercase()` answers the lowercased copy of the borrowed word.
        lowered.push(word.to_lowercase());
    }
    return lowered;
}

///  Splitting a name into words,
///  and their lowercase copies.
#[cfg(test)]
#[path = "name_description_words_tests.rs"]
mod tests;

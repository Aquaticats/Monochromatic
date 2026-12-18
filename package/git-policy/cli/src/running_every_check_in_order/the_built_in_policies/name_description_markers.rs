//! What:
//!  The structural marks that make a name specific,
//!  and the two shape questions the verdict asks,
//!  read as the oxlint rule `no-low-information-symbol-description` reads them
//!  (`markers.ts` and the casing part of `repetition.ts` of that rule).
//! Why:
//!  Every one of these answers is one branch of the rule's verdict:
//!  an uppercase letter,
//!  a digit,
//!  a dot,
//!  an underscore or a long word with no vowel is a mark that lets a short name read as a fact rather than a label;
//!  a bare camel-case identifier reads like code and not like a name;
//!  a name written all in capitals reads like a constant;
//!  and a three-word name must end like an event.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! hasSpecificityMarker({ description: 'fix/gh009', words: ['fix', 'gh009'] }); // true
//! ```

use crate::running_every_check_in_order::the_built_in_policies::name_description_thresholds::{
    CONTINUOUS_SUFFIX,
    MIN_NO_VOWEL_WORD_LENGTH,
    MIN_WORD_COUNT,
    PAST_TENSE_SUFFIX,
    SPECIFICITY_MARKER_DOT,
    SPECIFICITY_MARKER_UNDERSCORE,
    VOWEL_CHARACTERS,
};

/// What:
///  `pub(crate) fn has_uppercase({ description }) -> bool` answers whether a name holds a capital letter.
///  `&str` borrows the name;
///  `bool` is true or false.
/// Why:
///  An uppercase letter is a specificity mark,
///  and a name with no lowercase letter at all is refused as a constant's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasUppercase({ description }): boolean {
/// return description !== description.toLowerCase();
/// }
/// ```
pub(crate) fn has_uppercase(description: &str) -> bool {
    // What: `.to_lowercase()` answers an owned copy with every letter lowered; `!=` compares it with the original.
    // Why: One differing character proves a capital letter is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return description !== description.toLowerCase();
    // ```
    return description.to_lowercase() != description;
}

/// What:
///  `pub(crate) fn has_digit({ description }) -> bool` answers whether a name holds a digit.
/// Why:
///  `fix/gh009` and `merge-review7` are specific because of the number in them,
///  which a label without one cannot claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasDigit({ description }): boolean {
/// return DIGIT_CHARACTERS.some((digit) => description.includes(digit));
/// }
/// ```
pub(crate) fn has_digit(description: &str) -> bool {
    // What: `.any(is_ascii_digit)` asks the character iterator whether any character is `0` to `9`.
    // Why: A digit anywhere in the name is the mark; its position does not matter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...description].some((character) => character >= '0' && character <= '9');
    // ```
    for character in description.chars() {
        if character.is_ascii_digit() {
            return true;
        }
    }
    return false;
}

/// What:
///  `fn word_has_vowel({ word }) -> bool` answers whether a word holds one of `VOWEL_CHARACTERS`.
/// Why:
///  A long word with no vowel is a token a reader cannot read as prose,
///  which is why it counts as a mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordHasVowel({ word }): boolean {
/// const lower = word.toLowerCase();
/// return VOWEL_CHARACTERS.some((vowel) => lower.includes(vowel));
/// }
/// ```
fn word_has_vowel(word: &str) -> bool {
    // What: `.any(|vowel| ...)` asks each vowel in `VOWEL_CHARACTERS` in turn whether the lowercased word holds it.
    // `|vowel|` is a closure, a function written in place.
    // Why: The answer is "any of the five is in the word".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return VOWEL_CHARACTERS.some((vowel) => lower.includes(vowel));
    // ```
    let lower: String = word.to_lowercase();
    for vowel in VOWEL_CHARACTERS.iter() {
        if lower.contains(*vowel) {
            return true;
        }
    }
    return false;
}

/// What:
///  `fn has_long_no_vowel_word({ words }) -> bool` answers whether any word is at least
///  `MIN_NO_VOWEL_WORD_LENGTH` characters long and holds no vowel.
/// Why:
///  Such a word (`jsonl`,
///  `mkdirp`) is a technical token,
///  and a technical token is a specificity mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasLongNoVowelWord({ words }): boolean {
/// return words.some((word) => word.length >= MIN_NO_VOWEL_WORD_LENGTH && !wordHasVowel({ word }));
/// }
/// ```
fn has_long_no_vowel_word(words: &[String]) -> bool {
    // What: `.char_indices().count()` counts characters, not bytes, which is the length the rule's own `.length`
    // means for the text it holds.
    // Why: A byte count would read a word of non-ASCII letters as longer than it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words.some((word) => [...word].length >= MIN_NO_VOWEL_WORD_LENGTH && !wordHasVowel({ word }));
    // ```
    for word in words {
        if (word.chars().count() >= MIN_NO_VOWEL_WORD_LENGTH)
            && (!word_has_vowel(word.as_str()))
        {
            return true;
        }
    }
    return false;
}

/// What:
///  `pub(crate) fn has_specificity_marker({ description, words }) -> bool` answers whether a name carries any
///  structural mark.
///  `&[String]` borrows the words the splitter answered.
/// Why:
///  Three of the rule's branches are gated on this one answer:
///  `no ...` and `not ...` need a mark,
///  and a three-word phrase needs one unless it ends like an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasSpecificityMarker({ description, words }): boolean {
/// return hasUppercase({ description }) || hasDigit({ description })
/// || description.includes('.') || description.includes('_') || hasLongNoVowelWord({ words });
/// }
/// ```
pub(crate) fn has_specificity_marker(
    description: &str,
    words: &[String],
) -> bool {
    return has_uppercase(description)
        || has_digit(description)
        || description.contains(SPECIFICITY_MARKER_DOT)
        || description.contains(SPECIFICITY_MARKER_UNDERSCORE)
        || has_long_no_vowel_word(words);
}

/// What:
///  `pub(crate) fn is_bare_camel_identifier({ description, words }) -> bool` answers whether a name is one
///  camel-case or Pascal-case identifier with no separators,
///  such as `runWithContext`.
/// Why:
///  Such a name reads like a function a reader must go and find,
///  which is the rule's own reason for refusing it.
/// Gotcha:
///  "No separators" is read from the splitter:
///  when joining the words gives back the name exactly,
///  every character of the name belonged to a word,
///  so no separator stood between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBareCamelIdentifier({ description, words }): boolean {
/// return words.join('') === description && hasUppercase({ description }) && words.length >= MIN_WORD_COUNT;
/// }
/// ```
pub(crate) fn is_bare_camel_identifier(
    description: &str,
    words: &[String],
) -> bool {
    // What: `.concat()` joins the words into one owned `String` with nothing between them.
    // Why: Comparing that with the name proves no separator stood between the words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = words.join('');
    // ```
    let joined: String = words.concat();
    return (joined == description)
        && has_uppercase(description)
        && (words.len() >= MIN_WORD_COUNT);
}

/// What:
///  `pub(crate) fn ends_verb_like({ word }) -> bool` answers whether a word ends like a verb in `ed` or `ing`.
/// Why:
///  A three-word name ending that way reads as an event (`request pending`),
///  which is a fact and not a label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsVerbLike({ word }): boolean {
/// const lower = word.toLowerCase();
/// return lower.endsWith('ed') || lower.endsWith('ing');
/// }
/// ```
pub(crate) fn ends_verb_like(word: &str) -> bool {
    // What: `.to_lowercase()` answers the lowercased copy, and `.ends_with(text)` asks whether it ends with `text`.
    // Why: `Pending` and `pending` are the same event ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lower.endsWith(PAST_TENSE_SUFFIX) || lower.endsWith(CONTINUOUS_SUFFIX);
    // ```
    return word.to_lowercase().ends_with(PAST_TENSE_SUFFIX)
        || word.to_lowercase().ends_with(CONTINUOUS_SUFFIX);
}

/// What:
///  `fn word_has_letter({ word }) -> bool` answers whether a word holds at least one cased letter.
/// Why:
///  A word of digits (`304`) says nothing about case,
///  so it is left out of the all-capitals question rather than counted as lowercase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordHasLetter({ word }): boolean {
/// return word.toLowerCase() !== word.toUpperCase();
/// }
/// ```
fn word_has_letter(word: &str) -> bool {
    return word.to_lowercase() != word.to_uppercase();
}

/// What:
///  `pub(crate) fn all_alphabetic_words_uppercase({ words }) -> bool` answers whether every word holding a letter
///  is written in capitals,
///  with at least one such word there.
///  `&[String]` borrows the words.
/// Why:
///  `NO_REFS` and `VALUE IS MISSING` are constant names,
///  not names a reader can place in the work,
///  and the rule refuses them for that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allAlphabeticWordsUppercase({ words }): boolean {
/// const lettered = words.filter((word) => wordHasLetter({ word }));
/// if (lettered.length === 0) return false;
/// return lettered.every((word) => word === word.toUpperCase());
/// }
/// ```
pub(crate) fn all_alphabetic_words_uppercase(words: &[String]) -> bool {
    // What: A count of the words that hold a letter, and whether one of them is not all capitals.
    // `mut` allows both to change in the loop.
    // Why: An empty list of lettered words must answer false, and one lowercase letter must too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lettered = 0;
    // let everyUpper = true;
    // ```
    let mut lettered: usize = 0;
    let mut every_upper: bool = true;
    for word in words {
        if !word_has_letter(word.as_str()) {
            continue;
        }
        lettered += 1;
        // What: `word.as_str()` borrows the word, and `to_uppercase()` answers its capital form, compared with the
        // word itself.
        // Why: One word that is not all capitals settles the question for the whole name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (word !== word.toUpperCase()) everyUpper = false;
        // ```
        if word.as_str() != word.to_uppercase() {
            every_upper = false;
        }
    }
    return (lettered > 0) && every_upper;
}

///  The structural marks and the two shape questions.
#[cfg(test)]
#[path = "name_description_markers_tests.rs"]
mod tests;

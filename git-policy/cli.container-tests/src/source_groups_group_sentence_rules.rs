//! What:
//!  The rules one row's `what_it_holds` sentence must meet.
//! Why:
//!  The row writes the first line of a target folder's new index,
//!  so it must be one sentence of one line,
//!  name no placeholder,
//!  and add words beyond the folder's own name.
//!  Captured from `the-group-of-each-target-folder-the-sentence-a-row-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { beginsAsAPlaceholder, isOneSentence, onlyRepeatsTheFolderName } from './the-group-of-each-target-folder-the-sentence-a-row-holds.ts';
//! ```

/// The words that carry no subject of their own.
const WORDS_THAT_CARRY_NO_SUBJECT: &[&str] = &[
    "a", "an", "and", "as", "at", "by", "for", "from", "in", "into", "is", "it", "its", "of", "on",
    "or", "that", "the", "their", "these", "they", "this", "to", "with",
];

/// The endings longest first that a word's stem comparison takes off.
const ENDINGS_A_NOUN_OR_VERB_TAKES: &[&str] = &["ing", "ed", "es", "s"];

/// The consonants an ending may double before itself.
const CONSONANTS_AN_ENDING_DOUBLES: &str = "bdfglmnprt";

/// The length a word must pass before a last `e` is taken off.
const SHORTEST_WORD_WITH_A_STEM: usize = 4;

/// The words a placeholder sentence begins with.
const WORDS_A_PLACEHOLDER_SENTENCE_BEGINS_WITH: &[&str] = &["to", "be", "named"];

/// The lowercase ASCII words of one text,
/// in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsOf({ text }): readonly string[] { const lower = text.toLowerCase(); ... }
/// ```
fn words_of(text: &str) -> Vec<String> {
    // The text in the letters words are compared in.
    let lowered: String = text.to_lowercase();
    // The words read so far.
    let mut words: Vec<String> = Vec::new();
    // The letters of the word being read.
    let mut current: String = String::new();
    for character in lowered.chars() {
        let is_letter = character.is_ascii_lowercase();
        let is_digit = character.is_ascii_digit();
        if is_letter || is_digit {
            current.push(character);
            continue;
        }
        if !current.is_empty() {
            words.push(current.clone());
            current.clear();
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    return words;
}

/// The stem of one lowercase word,
/// so forms such as `moves` and `moving` meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stemOf({ word }): string { ... }
/// ```
fn stem_of(word: &str) -> String {
    for ending in ENDINGS_A_NOUN_OR_VERB_TAKES {
        let shortest: usize = ending.len() + 2;
        if word.len() <= shortest || !word.ends_with(ending) {
            continue;
        }
        // The word without its ending.
        let mut stem: String = word[..word.len() - ending.len()].to_string();
        let stem_bytes: &[u8] = stem.as_bytes();
        let last: u8 = stem_bytes.last().copied().unwrap_or(b'\0');
        let before: u8 = if stem_bytes.len() >= 2 {
            stem_bytes[stem_bytes.len() - 2]
        } else {
            b'\0'
        };
        if last == before && CONSONANTS_AN_ENDING_DOUBLES.contains(last as char) {
            stem.pop();
        }
        if stem.len() >= SHORTEST_WORD_WITH_A_STEM && stem.ends_with('e') {
            stem.pop();
        }
        return stem;
    }
    if word.len() >= SHORTEST_WORD_WITH_A_STEM && word.ends_with('e') {
        return word[..word.len() - 1].to_string();
    }
    return word.to_string();
}

/// Whether a text is one sentence of one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isOneSentence('The row says one thing.')
/// ```
pub fn is_one_sentence(text: &str) -> bool {
    if text.is_empty() || text != text.trim() {
        return false;
    }
    if text.contains('\n') || text.contains('\r') {
        return false;
    }
    if !text.ends_with('.') {
        return false;
    }
    // The sentence without its full stop.
    let body: &str = &text[..text.len() - 1];
    if body.contains('!') || body.contains('?') {
        return false;
    }
    let characters: Vec<char> = body.chars().collect();
    for (index, character) in characters.iter().enumerate() {
        if *character != '.' {
            continue;
        }
        let next: Option<char> = characters.get(index + 1).copied();
        if next == Some(' ') || next == Some('\t') {
            return false;
        }
    }
    return true;
}

/// Whether a sentence opens with the placeholder words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beginsAsAPlaceholder({ sentence: 'To be named: ...' })
/// ```
pub fn begins_as_placeholder(sentence: &str) -> bool {
    let words: Vec<String> = words_of(sentence);
    for (index, word) in WORDS_A_PLACEHOLDER_SENTENCE_BEGINS_WITH.iter().enumerate() {
        if words.get(index).map(String::as_str) != Some(*word) {
            return false;
        }
    }
    return true;
}

/// Whether a sentence only repeats the folder's own name in other words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// onlyRepeatsTheFolderName({ sentence: 'The second folder.', folder: 'the_second_folder' })
/// ```
pub fn only_repeats_the_folder_name(
    sentence: &str,
    folder: &str,
) -> bool {
    // Every word of the folder name and each stem.
    let mut named: Vec<String> = Vec::new();
    for word in words_of(&folder.replace('_', " ")) {
        if !named.contains(&word) {
            named.push(word.clone());
        }
        let stem: String = stem_of(&word);
        if !named.contains(&stem) {
            named.push(stem);
        }
    }
    for word in words_of(sentence) {
        if WORDS_THAT_CARRY_NO_SUBJECT.contains(&word.as_str()) {
            continue;
        }
        let stem: String = stem_of(&word);
        if named.contains(&word) || named.contains(&stem) {
            continue;
        }
        return false;
    }
    return true;
}

//! What:
//!  The notes a message writes when a line or a folder name holds a character a reader cannot see,
//!  and the sentence each such character earns.
//! Why:
//!  A quoted line has to say which character printed as nothing and where it stands,
//!  or the reader edits the wrong character and the line stays broken,
//!  so the notes are one file the shapes,
//!  the reading and the dead-line findings quote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function unseenCharacterNote(text: string, column: number): string;
//! function quoteOf(text: string, column: number): [string, string];
//! ```

/// Import the finding shapes that name and spell a character a reader cannot see.
use crate::layout_finding::{
    characters_beside_the_first,
    first_unseen_character,
    prints_as_nothing,
    spelled_unreadable,
    unseen_character_count,
    unseen_character_phrase,
};
/// Import the byte range a folder name stands in.
use std::ops::Range;

/// What:
///  Whether this character is whitespace other than a space.
/// Why:
///  A space is visible between two words,
///  so only another whitespace character needs its code point named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNonSpaceWhitespace(letter: string): boolean {
///   return /\s/u.test(letter) && letter !== ' ';
/// }
/// ```
fn is_non_space_whitespace(letter: &char) -> bool {
    return letter.is_whitespace() && *letter != ' ';
}

/// What:
///  The plain name of the whitespace character a folder name holds,
///  with its code point.
/// Why:
///  A tab or a no-break space prints as nothing in a terminal,
///  so a sentence that called it "a whitespace character" would leave its reader no way to tell it from a space.
///  The first character that is not a space is the one named,
///  because a space is the one whitespace a reader can see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whitespaceName = (name: string) => {
///   const letter = [...name].find((one) => /\s/.test(one) && one !== ' ')
///   if (!letter) return 'a whitespace character'
///   return `${plainName(letter)} (\u{${letter.codePointAt(0)!.toString(16)}})`
/// }
/// ```
pub(crate) fn whitespace_character_description(name: &str) -> String {
    // What: the first whitespace character that is not a space, or nothing when the name holds none.
    // Why: a space is visible between two words, so only another whitespace character needs its code point.
    let Some(letter) = name.chars().find(is_non_space_whitespace) else {
        return String::from("a whitespace character");
    };
    // What: the plain name of that character.
    // Why: a reader who is told `\u{9}` alone still has to look the code point up.
    let named: &str = match letter {
        '\t' => "a tab",
        '\u{a0}' => "a no-break space",
        '\u{202f}' => "a narrow no-break space",
        '\u{3000}' => "an ideographic space",
        '\u{2000}'..='\u{200a}' => "a typographic space",
        '\u{1680}' => "an ogham space mark",
        '\u{205f}' => "a medium mathematical space",
        '\u{2028}' => "a line separator",
        '\u{2029}' => "a paragraph separator",
        '\u{85}' => "a next-line character",
        '\u{b}' => "a vertical tab",
        '\u{c}' => "a form feed",
        '\r' => "a carriage return",
        _ => "a whitespace character",
    };
    // What: the character's code point, in the spelling every message of this rule uses.
    // Why: the name above is worth little without the exact character the line holds.
    let code_point: u32 = letter as u32;
    return format!("{named} (`\\u{{{code_point:x}}}`)");
}

/// What:
///  The sentence a refusal adds about a character a reader cannot see,
///  or nothing when the line holds none,
///  with the edit its reader can make for each character the line itself carries.
/// Why:
///  A refusal stops the whole rule,
///  so it is the message a reader most needs to act on,
///  and a character that prints as nothing is the hardest fault to find:
///  the line looks right.
///  The place counts characters from the line's first one rather than the entry's,
///  because the reader trims the indent away and a person counting what the file holds starts at its first character.
///  The sentence says how many characters the line holds,
///  because a person told of the first and left to find the second on the next run learns nothing from it.
///  The edit offered is both the one that works when the character stands in a word and the one that works when it stands where a separator belongs:
///  the reader does not treat it as whitespace either way,
///  and which of the two it is depends on where it stands.
///  A character that stands in the folder's own name is no character the line can take out,
///  because the name it would spell is another folder's:
///  that one is taken out by the rename the refusal asks for,
///  and the sentence says so beside the edit for the characters outside the name.
///  The edit is named for the characters the line carries outside the folder's name and for no others,
///  because a sentence that says to take each of them out sends its reader to a line the next run refuses for its word count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unseenNote = (text, column) => noteOf(text, column, undefined)
/// ```
pub(crate) fn unseen_character_note(
    text: &str,
    column: usize,
) -> String {
    return note_of_an_unseen_character(text, column, None);
}

/// What:
///  The sentence a refusal adds about a character a reader cannot see
///  when one or more of them stand in the name of the folder the refusal names.
/// Why:
///  Taking such a character out of the folder's name would name another folder,
///  and the refusal already asks its reader to rename that folder:
///  the rename is what takes those characters out,
///  so the note names that one edit for them
///  and the take-out edit for the characters the line carries elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unseenNoteInFolder = (text, column, span) => noteOf(text, column, span)
/// ```
pub(crate) fn unseen_character_note_in_a_folder_name(
    text: &str,
    column: usize,
    folder: Range<usize>,
) -> String {
    return note_of_an_unseen_character(text, column, Some(folder));
}

/// What:
///  The sentence a refusal adds about the first character of the line a reader cannot see,
///  how many the line holds beside it,
///  which of them stand in the word-named folder's own name,
///  and the edit its reader can make for each one outside that name.
/// Why:
///  One character is enough for the sentence,
///  and its place is what the reader has to find;
///  the count is what says the line holds more,
///  which the next run would otherwise name;
///  and the edit depends on where each one stands,
///  because a character the line wrote as part of a folder's name is no character to take out.
///  The question is asked of every character and not of the first alone:
///  a line whose first character stands within the name and whose second stands outside it was told to take both out,
///  and the next run answered the edited line with a word count and named no folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteOf = (text, column, folder) => {
///   const first = firstUnseen(text)
///   const place = column + first[1] - 1
///   const more = besideTheFirst(unseenCount(text))
///   const inside = folder === undefined ? 0 : unseenInSpan(text, column, folder)
///   ...
/// }
/// ```
fn note_of_an_unseen_character(
    text: &str,
    column: usize,
    folder: Option<Range<usize>>,
) -> String {
    // What: the first character of the line a reader cannot see, with its place among the entry's characters.
    // Why: one character is enough for the sentence, and its place is what the reader has to find.
    let Some((letter, position)) = first_unseen_character(text) else {
        return String::new();
    };
    // What: the plain name of that character, or a phrase that still names it by its code point.
    // Why: a reader who is told only that a character cannot be seen has nothing to look for.
    let name: String = unseen_character_phrase(letter);
    let place: usize = column + position - 1;
    // What: how many characters of the line a reader cannot see, and the clause that says how many stand beside the first.
    // Why: an edit that takes one out leaves the other, and the next run names it again.
    let count: usize = unseen_character_count(text);
    let more: String = characters_beside_the_first(count);
    // What: how many of them stand inside the words the refusal names the folder with.
    // Why: each of those is taken out by renaming the folder, and each of the others by the edit the line can take out itself.
    let inside: usize = match folder.as_ref() {
        Some(span) => unseen_characters_in_span(text, column, span.clone()),
        None => 0,
    };
    // What: the edit for a refusal that names no folder, where the sentence cannot say which character stands in a folder's own name.
    // Why: a sentence that said to take each of them out sent its reader to a line the next run refused for its word count,
    // so it names the edit for the one character it placed, says how many stand beside it, and says what a folder's own character needs instead.
    if folder.is_none() {
        let edit: &str = if count == 1 {
            "the reader does not treat it as whitespace, so take it out, or write a whitespace character where it stood if it stood where one belongs"
        } else {
            "the reader does not treat it as whitespace, so take that character out, and write a whitespace character where it stood if it stood where one belongs"
        };
        return format!(
            " The line also holds {name} at character {place} of the line, where a reader cannot see it{more}: {edit}. A character that stands in the name of a real folder is part of that name, and renaming that folder is the edit that takes it out."
        );
    }
    // What: the edit for characters every one of which stands outside the folder the refusal names.
    // Why: with the folder known and no character of its name among them, the take-out edit is the one every character there needs.
    if inside == 0 {
        let edit: &str = if count == 1 {
            "the reader does not treat it as whitespace, so take it out, or write a whitespace character where it stood if it stood where one belongs"
        } else {
            "the reader does not treat them as whitespace, so take each of them out, and write a whitespace character where one stood if it stood where one belongs"
        };
        return format!(
            " The line also holds {name} at character {place} of the line, where a reader cannot see it{more}: {edit}."
        );
    }
    let outside: usize = count - inside;
    // What: the edit every character outside the folder's name needs, counted when there is more than one.
    // Why: the sentence splices this in through `{take_out}`,
    // so the count must be a formatted string: a plain literal would print the placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const takeOut = outside === 1
    //   ? "take out the one outside the folder's name, ..."
    //   : `take out the ${outside} outside the folder's name, ...`;
    // ```
    let take_out: String = if outside == 1 {
        String::from(
            "take out the one outside the folder's name, and write a whitespace character where it stood if it stood where one belongs",
        )
    } else {
        format!(
            "take out the {outside} outside the folder's name, and write a whitespace character where one stood if it stood where one belongs"
        )
    };
    // What: which characters the rename takes out, said as a group so the clause never points at `that character` after a count.
    // Why: a sentence whose `that character` follows `2 more characters` reads as the wrong one of them.
    let in_the_folder: String = match (inside, count - inside) {
        (1, 0) => String::from("that character stands in the name of the folder above"),
        (1, _) => String::from("one of them stands in the name of the folder above"),
        (_, 0) => String::from("every one of them stands in the name of the folder above"),
        (_, _) => format!("{inside} of them stand in the name of the folder above"),
    };
    let them: &str = if inside == 1 { "it" } else { "them" };
    if count == inside {
        return format!(
            " The line also holds {name} at character {place} of the line, where a reader cannot see it{more}, and {in_the_folder}: renaming that folder is the edit that takes {them} out."
        );
    }
    return format!(
        " The line also holds {name} at character {place} of the line, where a reader cannot see it{more}, and {in_the_folder}, so renaming that folder takes {them} out: {take_out}."
    );
}

/// What:
///  How many characters of a line a reader cannot see that stand inside a span of it.
/// Why:
///  A message names a character by its place in the whole line and the folder's words are a span of the entry,
///  and the edit a character needs depends on which of the two it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unseenInSpan = (text, column, span) =>
///   [...text].filter((one, at) => printsAsNothing(one) && placeStandsIn(column + at, column, text, span)).length
/// ```
fn unseen_characters_in_span(
    text: &str,
    column: usize,
    span: Range<usize>,
) -> usize {
    // What: how many characters of the line that print as nothing stand inside the span.
    // Why: each of them is a character the rename takes out, and each one outside it is left for the line's own edit.
    let mut inside: usize = 0;
    for (index, letter) in text.chars().enumerate() {
        if prints_as_nothing(letter) && place_stands_in(column + index, column, text, span.clone())
        {
            inside += 1;
        }
    }
    return inside;
}

/// What:
///  Whether the character at a place among a line's characters stands inside the words a span of the entry covers.
/// Why:
///  A message names a character by its place in the whole line and a folder's words are a span of the entry,
///  and the two have to be compared in one count:
///  the line's characters.
///  The span is the words the line itself holds,
///  so a folder whose gap is a tab,
///  a no-break space or a doubled space answers here,
///  where a search for the folder's own text answered nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeStandsIn = (place, column, text, span) => {
///   const first = column + [...text.slice(0, span[0])].length
///   const last = first + [...text.slice(span[0], span[1])].length - 1
///   return place >= first && place <= last
/// }
/// ```
fn place_stands_in(
    place: usize,
    column: usize,
    text: &str,
    span: Range<usize>,
) -> bool {
    // What: the place of the span's first character in the line, counted as the message counts it.
    // Why: the places the message gives and the places this count gives must be one count, or the two sentences disagree.
    let first: usize = column + text[..span.start].chars().count();
    // What: the place of the span's last character in the line.
    // Why: a place between the two is inside the name, and one outside them is not.
    let last: usize = first + text[span.clone()].chars().count().saturating_sub(1);
    return (first..=last).contains(&place);
}

/// What:
///  How many words a count of words says,
///  with a noun that agrees with it.
/// Why:
///  "this line is 1 words" is a sentence its reader stops trusting,
///  and a line of one word is exactly what a half-written entry is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countedWords = (count) => count === 1 ? 'one word' : `${count} words`
/// ```
pub(crate) fn counted_words(count: usize) -> String {
    return if count == 1 {
        String::from("one word")
    } else {
        format!("{count} words")
    };
}

/// What:
///  The line as a refusal quotes it,
///  and the sentence about a character a reader cannot see.
/// Why:
///  One spelling serves every refusal of the reader,
///  and a line that reads pays for neither:
///  a list of many thousands of keys would otherwise build a sentence it never prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quoteOf = (text, column) => [spelledUnreadable(text), unseenCharacterNote(text, column)]
/// ```
pub(crate) fn quote_of(
    text: &str,
    column: usize,
) -> (String, String) {
    return (
        spelled_unreadable(text),
        unseen_character_note(text, column),
    );
}

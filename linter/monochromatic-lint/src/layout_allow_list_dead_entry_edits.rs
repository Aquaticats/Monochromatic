//! What:
//!  What a dead line would read as if one edit took out the part its reader cannot see,
//!  and the words and runs that reading is built from.
//! Why:
//!  A dead line is deleted by its reader unless the line says what a repair would make of it,
//!  so the reading is worked out once,
//!  beside the run reader it needs,
//!  and the finding and its sentences both quote it.
//!  It also holds the shared checks a dead key line's reading answers:
//!  an empty slot,
//!  whether the reading stands alone,
//!  and which other dead lines its edit also gives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type DeadEdit = { kind: 'none' } | { kind: 'rename'; text: string } | { kind: 'respaced'; text: string };
//! function whatTheLineWouldReadAs(entry: AllowEntry, package: PackageFolder): DeadEdit | undefined;
//! ```

/// Import the package folder an edited line is read against.
use crate::layout_allow_entries::PackageFolder;
/// Import the list and the entry shapes a dead line is read as.
use crate::layout_allow_list::{
    AllowEntry,
    AllowKind,
    AllowList,
};
/// Import the spellings and the counts a repair sentence quotes.
use crate::layout_finding::{
    prints_as_nothing,
    spelled_unreadable,
    the_characters_as_spaces,
    the_characters_named,
    unseen_character_count,
};
/// Import the map that counts the lines one edit gives.
use std::collections::BTreeMap;

/// What:
///  What a dead key line's own edit would leave,
///  when the reader reads that text as a line of a use shape.
/// Why:
///  The sentence about the edit names what the line would read,
///  and the line the edit would leave is also what tells two dead lines whose edits give one line apart from two whose edits give two:
///  both questions read the one reading this line's edit has,
///  and reading it twice cost the reader's second pass over the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading = { sentence: string; identity?: string };
/// ```
pub(crate) struct Reading {
    /// The sentence that says what the edit leaves,
    /// such as `With that character out, the line reads as a `uses` line.`.
    pub(crate) sentence: String,
    /// The edit itself,
    /// named so a sentence beside it can say what the edit does without repeating the sentence above it.
    pub(crate) edit: String,
    /// The line the edit leaves,
    /// in the words a list writes an entry,
    /// when it leaves a line of a use shape.
    pub(crate) identity: Option<String>,
}

/// What:
///  What the edit a dead line needs changes:
///  the finding's key,
///  or a file name the folder's modules do not hold.
/// Why:
///  The two edits differ:
///  a character standing where a separator belongs is taken out and a whitespace character written in its place,
///  while a character inside a file name is taken out and the name the rule prints is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeadEdit = 'key' | 'file-name';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DeadEdit {
    /// The line was read as one finding's key.
    Key,
    /// The line was read as its shape,
    /// with a file name no module of the folder holds.
    FileName,
}

/// What:
///  Where each whitespace-separated word of a text begins,
///  counted in characters from the text's first one.
/// Why:
///  A place in a line is counted from its first character,
///  and a name's own position inside itself is not that place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordStarts = (text) => {
///   const starts = []
///   let afterASeparator = true
///   for (const [at, letter] of [...text].entries()) {
///     if (/\s/u.test(letter)) { afterASeparator = true; continue }
///     if (afterASeparator) { starts.push(at); afterASeparator = false }
///   }
///   return starts
/// }
/// ```
pub(crate) fn word_starts(text: &str) -> Vec<usize> {
    // What: where each word begins so far.
    // Why: the caller asks for one word's place by its index.
    let mut starts: Vec<usize> = Vec::<usize>::new();
    // What: whether the character before this one was a separator, so this one begins a word.
    // Why: a word begins at the line's first character and after any whitespace run.
    let mut after_a_separator: bool = true;
    for (index, letter) in text.chars().enumerate() {
        if letter.is_whitespace() {
            after_a_separator = true;
            continue;
        }
        if after_a_separator {
            starts.push(index);
            after_a_separator = false;
        }
    }
    return starts;
}

/// What:
///  What the line would be once each character a reader cannot see is taken out,
///  or replaced by a space,
///  as a sentence a dead line's reader can act on,
///  and the line the edit leaves,
///  or nothing when the reader that reads the list would not read it as a line of a use shape.
/// Why:
///  The sentence that takes such characters out has to say what the line becomes,
///  and the word it names must be the line's own:
///  a `file-uses` line told that its first word is not `uses` is told about a word the line never held.
///  The answer is the same reader the list is read with,
///  asked about the edited text,
///  so a sentence that says the line would read is never said about a line the next run refuses:
///  an absolute folder,
///  a backslash and a repeat are refused there,
///  and only a reader that asks is not fooled by them.
///  Replacing the character by a space answers the case the removal cannot:
///  a mark written where the separator belongs leaves one word when it is taken out alone.
///  The sentence names every character it edits,
///  because it edits them all:
///  one that named the first promised a line only the edit of every one gives.
///  The line the edit leaves is answered with the sentence,
///  because the collision of two dead lines' edits is that line and nothing of the sentence.
///  The repeat is asked of the list's own index,
///  which holds every line once,
///  where a scan for it cost the square of the list's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatItWouldReadAs = (text, asSpace, package, list, at) => {
///   const count = unseenCharacters(text).length
///   const edit = asSpace ? `With ${asSpaces(count)}, the line` : `With ${named(count)} out, the line`
///   const trimmed = [...text].map((one) => printsAsNothing(one) ? (asSpace ? ' ' : '') : one).join('').trim()
///   if (trimmed === '') return { sentence: `${edit} carries nothing.` }
///   if (trimmed.startsWith('#')) return { sentence: `${edit} is a comment.` }
///   const entry = entryOf(1, 1, trimmed, package)
///   if (entry === undefined || entry.kind === 'key') return undefined
///   if (list.identityIsHeldByAnother(entry.identity(), at)) return undefined
///   return { sentence: `${edit} reads as a \`${word(entry)}\` line.`, identity: entry.identity() }
/// }
/// ```
pub(crate) fn what_the_line_would_read_as(
    text: &str,
    as_a_space: bool,
    package: &PackageFolder<'_>,
    list: &AllowList,
    entry_at: usize,
) -> Option<Reading> {
    // What: the line with each character a reader cannot see taken out or written as a space.
    // Why: the sentence is about the line the reader would then read, not about the one it read.
    let mut without: String = String::new();
    for letter in text.chars() {
        match (prints_as_nothing(letter), as_a_space) {
            (false, _) => without.push(letter),
            (true, true) => without.push(' '),
            (true, false) => {}
        }
    }
    // What: the part of that line a reader would see, without the whitespace the list reader trims.
    // Why: a line holding only such a character and spaces would read as blank, which carries nothing.
    let trimmed: &str = without.trim();
    // What: how many characters of the line the reading edits.
    // Why: the sentence names what the edit does to each of them, and one of two is not one.
    let count: usize = unseen_character_count(text);
    // What: which edit the sentence offers, which is the one this reading applied.
    // Why: a reader told to take the character out of a separator's place would leave one word, and a line holding two such characters needs both edits.
    let edit: String = if as_a_space {
        format!("With {}", the_characters_as_spaces(count))
    } else {
        format!("With {} out", the_characters_named(count))
    };
    // What: the same edit named as something to do, which a sentence beside this one can name.
    // Why: a line whose edit another dead line's edit repeats is not told the line reads, and its sentence names the edit it shares instead.
    let doing: String = if as_a_space {
        format!("writing {}", the_characters_as_spaces(count))
    } else {
        format!("taking {} out", the_characters_named(count))
    };
    if trimmed.is_empty() {
        return Some(Reading {
            sentence: format!("{edit}, the line carries nothing."),
            edit: doing,
            identity: None,
        });
    }
    if trimmed.starts_with('#') {
        return Some(Reading {
            sentence: format!("{edit}, the line is a comment."),
            edit: doing,
            identity: None,
        });
    }
    // What: the entry the reader makes of the edited text, or nothing when the reader refuses it.
    // Why: the reader that decides what a line is decides the sentence too, so the sentence says only what reads.
    let read: AllowEntry = crate::layout_allow_entries::entry_of(1, 1, trimmed, package).ok()?;
    // What: the word the edited line reads with, when it reads as one of the list's use shapes.
    // Why: a key line is no use shape, and the sentence is about a use the edited line would stand for.
    let word: &str = match &read.kind {
        AllowKind::FolderUse {
            ..
        } => crate::layout_allow_entries::FOLDER_USE_WORD,
        AllowKind::FileUse {
            ..
        } => crate::layout_allow_entries::FILE_USE_WORD,
        AllowKind::Key(_) => return None,
    };
    // What: the line this edit leaves, in the words a list writes an entry.
    // Why: two dead lines whose edits give one line are refused as a repeat once both are written.
    let identity: String = read.identity();
    // What: whether a line of the list already holds what this edit would make.
    // Why: a line the list refuses as a repeat reads as a use line and is no line its reader can keep.
    if list.identity_is_held_by_another(identity.as_str(), entry_at) {
        return None;
    }
    return Some(Reading {
        sentence: format!("{edit}, the line reads as a `{word}` line."),
        edit: doing,
        identity: Some(identity),
    });
}

/// What:
///  The run of whitespace a text begins with,
///  or nothing when it begins with another character.
/// Why:
///  A name the reader kept begins with the characters a doubled gap left,
///  and the sentence names all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leading = (text) => /^\s+/u.exec(text)?.[0]
/// ```
pub(crate) fn leading_whitespace(text: &str) -> &str {
    return &text[..text.len() - text.trim_start().len()];
}

/// What:
///  The run of whitespace a text ends with,
///  or nothing when it ends with another character.
/// Why:
///  A name the reader kept can end with the characters a doubled gap left before the arrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trailing = (text) => /\s+$/u.exec(text)?.[0]
/// ```
pub(crate) fn trailing_whitespace(text: &str) -> &str {
    return &text[text.trim_end().len()..];
}

/// What:
///  The phrase that names one run of whitespace a dead line kept and where it stands,
///  or nothing when the run is empty.
/// Why:
///  A gap of one character needs one removal and a gap of three needs two,
///  so the sentence counts the characters and spells each of them:
///  a reader told "remove that character" leaves a gap of three dead and reads the same help again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptRun = (run, place) => {
///   if (run === '') return undefined
///   const spelled = [...run].map((one) => `\`${spelled(one)}\``)
///   return spelled.length === 1
///     ? `${spelled[0]} ${place}`
///     : `${spelled.length} whitespace characters (${spelled.join(' and ')}) ${place}`
/// }
/// ```
pub(crate) fn kept_run(
    run: &str,
    place: &str,
) -> Option<String> {
    if run.is_empty() {
        return None;
    }
    // What: each character of the run, spelled so a tab and a no-break space read as what they are.
    // Why: the reader has to find these characters in the line, and half of them print as nothing.
    let mut spelled: Vec<String> = Vec::<String>::new();
    for letter in run.chars() {
        spelled.push(format!(
            "`{}`",
            spelled_unreadable(letter.to_string().as_str())
        ));
    }
    if let [one] = spelled.as_slice() {
        return Some(format!("{one} {place}"));
    }
    return Some(format!(
        "{} whitespace characters ({}) {place}",
        spelled.len(),
        spelled.join(" and ")
    ));
}

/// What:
///  A dead edit paired with the first character it changes,
///  when one is found.
/// Why:
///  The finding names which edit it is and the character and place it changes,
///  and the reader answers neither part when it found no character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deadEditFrom(what: DeadEdit, found: [string, number] | undefined): [DeadEdit, string, number] | undefined {
///   return found === undefined ? undefined : [what, found[0], found[1]];
/// }
/// ```
pub(crate) fn dead_edit_from(
    what: DeadEdit,
    found: Option<(char, usize)>,
) -> Option<(DeadEdit, char, usize)> {
    // What: the character and its place, or nothing when the reader found none.
    // Why: a line with no such character has no edit this finding can name.
    let (letter, position) = found?;
    return Some((what, letter, position));
}

/// What:
///  An empty reading slot for `resize_with`,
///  which fills every line's slot at once.
/// Why:
///  `Reading` holds no clone,
///  so a slot starts as nothing rather than by copying another slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noReading(): Reading | undefined { return undefined; }
/// ```
pub(crate) fn no_reading() -> Option<Reading> {
    return None;
}

/// What:
///  Whether this reading is the only dead line whose edit gives its line.
/// Why:
///  A text another line's edit also gives is refused as the repeat it is once both are written,
///  so a sentence may promise the line reads only when no other dead line shares the reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readingStandsAlone(reading: Reading, edits: Map<string, number[]>): boolean {
///   if (reading.identity === undefined) return true;
///   const lines = edits.get(reading.identity);
///   return lines === undefined || lines.length === 1;
/// }
/// ```
pub(crate) fn reading_stands_alone(
    reading: &Reading,
    edits: &BTreeMap<String, Vec<usize>>,
) -> bool {
    // What: a reading with no identity gives no line other edits can repeat.
    // Why: only an edit that leaves a key line has a line to share.
    let Some(identity) = reading.identity.as_ref() else {
        return true;
    };
    // What: the dead lines whose edits give this identity, or nothing when none other does.
    // Why: no entry means this reading is the only one.
    let Some(lines) = edits.get(identity) else {
        return true;
    };
    // What: a single line means no other dead line gives the same line.
    // Why: two or more mean the repeat refusal would fire once both are written.
    return lines.len() == 1;
}

/// What:
///  The other dead key lines whose own edit gives the same line as this one's.
/// Why:
///  Following each line's own edit is refused as a repeat,
///  so a sentence names every other dead line a reader could keep in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherLinesWithTheSameEdit(readings: (Reading | undefined)[], edits: Map<string, number[]>, index: number): number[] {
///   const identity = readings[index]?.identity;
///   if (identity === undefined) return [];
///   const lines = edits.get(identity);
///   if (lines === undefined) return [];
///   return lines.filter((other) => other !== index);
/// }
/// ```
pub(crate) fn other_lines_with_the_same_edit(
    readings: &[Option<Reading>],
    edits: &BTreeMap<String, Vec<usize>>,
    index: usize,
) -> Vec<usize> {
    // What: this line's own reading, when its edit left a line with an identity.
    // Why: a reading without an identity names no line another edit can give.
    let Some(reading) = readings[index].as_ref() else {
        return Vec::new();
    };
    let Some(identity) = reading.identity.as_ref() else {
        return Vec::new();
    };
    // What: every dead line whose edit gives that identity.
    // Why: one of them is this line itself.
    let Some(lines) = edits.get(identity) else {
        return Vec::new();
    };
    // What: the lines other than this one.
    // Why: the sentence names the others a reader could keep instead of this line.
    let mut others: Vec<usize> = Vec::<usize>::new();
    for other in lines {
        if *other != index {
            others.push(*other);
        }
    }
    return others;
}

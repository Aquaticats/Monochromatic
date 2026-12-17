//! What:
//!  The words that spell each shape of an allow-list line,
//!  and the reading of a `file-uses` line whose folder name holds a space.
//! Why:
//!  A shape is written one way and read back exactly as the rule prints it,
//!  so the words live beside the reading that matches the arrow they set off with whitespace,
//!  and the file that holds every shape keeps them with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ARROW = '->'; const SET_OFF_ARROW = ' -> ';
//! function spacedFileUseFolder(text: string, words: string[], package: PackageFolder): SpacedFolder | undefined;
//! ```

/// Import the package folder a spaced name is read against.
use super::layout_allow_entries_package_folder::PackageFolder;
/// Import the counters the controls read,
/// which only a test build carries.
#[cfg(test)]
use super::layout_allow_entries_package_folder::counted_work;
/// Import the byte range a folder name stands in.
use std::ops::Range;
/// The word that starts an entry tolerating one use between two folders.
pub(crate) const FOLDER_USE_WORD: &str = "uses";

/// The word that starts an entry tolerating one use between two files of a folder.
pub(crate) const FILE_USE_WORD: &str = "file-uses";

/// The text that joins the two ends of a tolerated use.
pub(crate) const ARROW: &str = "->";

/// The arrow as a printed line writes it,
///  with the one space that sets it off on each side.
/// Why:
///  A line may set its arrow off with any whitespace character,
///  and this spelling is the one every key and every message quotes,
///  so it is what a shape of a name is named by.
pub(crate) const SET_OFF_ARROW: &str = " -> ";

/// What:
///  The folder a six-word `file-uses` line names,
///  and where the words that name it stand in the line.
/// Why:
///  The refusal names that folder,
///  and a character a reader cannot see that stands inside those words is part of the folder's own name
///  and no character to take out of the line.
///  The words are the line's own,
///  so the place answers where the gap is a tab,
///  a no-break space or a doubled space,
///  which a search for the folder's text answers nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpacedFolder = { name: string; span: [number, number] };
/// ```
pub(crate) struct SpacedFolder {
    /// The folder a directory of the package is called,
    /// as the reader reads it.
    pub(crate) name: String,
    /// The bytes of the line that hold the words naming that folder.
    pub(crate) span: Range<usize>,
}

/// What:
///  The folder a `file-uses` line names,
///  and the words that name it,
///  when its words are more than the shape has and the ones in the folder's place hold whitespace.
/// Why:
///  The shape is five words set off with one whitespace character each,
///  so a folder whose name holds a space,
///  a tab,
///  a no-break space or a doubled space makes six
///  and the line cannot be read at all.
///  The five-word sentence alone would send its reader back to a line that already reads as the shape it names,
///  so the refusal names the folder and the whitespace in its name instead.
///  A file name never holds whitespace in a tree the rules accept (that is `space-in-file-name`),
///  so the raw text between the word and the file before the arrow is the folder's own name.
///  That raw text is read first rather than the words joined with one space,
///  because joining them would name a folder the package does not hold for every whitespace character but a space,
///  and a tree can hold both `src/c<TAB>d` and `src/c d`.
///  The text a doubled gap left beside the name is taken off next,
///  because that character is what a re-spaced line would remove,
///  and the name it leaves is the one the reader meant.
///  The run before the file is taken off whole,
///  because no folder name a tree the rules accept holds ends in whitespace;
///  at the start the run is taken off one character at a time,
///  because a folder name may begin with whitespace and only the name the tree holds can say how much of that run is its own.
///  The words joined with one space are read last,
///  because a folder name whose whitespace is a tab or a no-break space is no text any folder holds,
///  and a reader who wrote such a line meant the folder those characters stand for.
///  Those words are the folder's own only while they name one:
///  a third file name and a doubled arrow make six words whose middle ones are no folder,
///  and telling that reader to rename a folder that is fine sends them to the wrong place.
///  Only a folder of the tree can hold the whitespace,
///  so the package folder the words are read from is the caller's.
///  The line's own arrow is the last one whitespace sets off:
///  a file name is one word and can hold no whitespace,
///  so no arrow of a file name follows it,
///  while the folder before it may hold an arrow word of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spacedFolder = (text: string, words: string[], package: PackageFolder): SpacedFolder | undefined => {
///   if (words.length < 6 || words[words.length - 2] !== '->') return undefined
///   const afterWord = text.slice('file-uses'.length).replace(/^\s/, '')
///   const arrow = lastArrowBetweenWhitespace(afterWord)
///   if (arrow === undefined) return undefined
///   const beforeArrow = afterWord.slice(0, arrow).replace(/\s+$/, '')
///   const file = words[words.length - 3]
///   const written = beforeArrow.endsWith(file) ? beforeArrow.slice(0, -file.length).replace(/\s$/, '') : undefined
///   const found = firstReading(written, package.longestName, (one) => /\s/.test(one) && isDirectory(package.path + one))
///   if (found) return { name: found.name, span: [namesBegin + found.offset, namesBegin + found.offset + found.name.length] }
///   const joined = words.slice(1, -3).join(' ')
///   if (/\s/.test(joined) && isDirectory(package.path + joined)) return { name: joined, span: spanOfWords(words, text, 1, words.length - 3) }
///   return undefined
/// }
/// ```
pub(crate) fn spaced_file_use_folder(
    text: &str,
    words: &[&str],
    package: &PackageFolder<'_>,
) -> Option<SpacedFolder> {
    // What: whether the arrow stands where the shape puts it, with one file name after it.
    // Why: a line whose arrow stands anywhere else is a misspelling of the shape and not a spaced folder.
    if words.len() < 6 || words[words.len() - 2] != ARROW {
        return None;
    }
    // What: the one file name the shape puts just before the arrow.
    // Why: the folder is the raw text between the word that starts the line and that file.
    let file: &str = words[words.len() - 3];
    // What: the line after the word `file-uses`, with the one whitespace character that sets the folder off.
    // Why: exactly one character is the separator, and a whitespace character beside the name is part of the name.
    let after_the_word: &str = text
        .strip_prefix(FILE_USE_WORD)?
        .strip_prefix(char::is_whitespace)?;
    // What: where the words that name the folder begin in the line.
    // Why: a span the message compares a character's place with is counted in the line, and these words begin one character after the line's own word.
    let names_begin: usize = text.len() - after_the_word.len();
    // What: where the line's own arrow begins, which is the last one whitespace sets off on both sides.
    // Why: a folder name before it may hold an arrow word of its own, while a file name is one word and holds none.
    let arrow: usize = last_arrow_between_whitespace(after_the_word)?;
    // What: everything before that arrow, without the whitespace run that sets it off.
    // Why: a doubled gap between the file and the arrow is no part of any name the line can carry, and the folder before the file is still the one it writes.
    let before_arrow: &str = after_the_word[..arrow].trim_end_matches(char::is_whitespace);
    // What: the longest name the package folder holds, which is the longest first folder a name beside the gap can have.
    // Why: a first folder longer than every name there is no folder of the package, so a name that would need one is no name to ask about.
    let longest_name: Option<usize> = package.longest_name();
    // What: the first name the written text spells that a folder of the package is called, offered one at a time and never kept.
    // Why: the text the line writes is the folder its reader meant whenever the tree holds it, and each name the gap left beside it answers one reading of that text.
    if let Some(before_file) = before_arrow.strip_suffix(file)
        && let Some(written) = before_file.strip_suffix(char::is_whitespace)
        && let Some((offset, found)) =
            first_reading_a_folder_holds(written, longest_name, package)
    {
        return Some(SpacedFolder {
            name: String::from(found),
            span: names_begin + offset..names_begin + offset + found.len(),
        });
    }
    // What: the words between the word and that file, joined with one space.
    // Why: a folder whose name holds a tab or a no-break space is no text any folder holds, and its line names the folder those characters stand for.
    let joined: String = words[1..words.len() - 3].join(" ");
    #[cfg(test)]
    counted_work::note_offered_name();
    #[cfg(test)]
    counted_work::note_candidate_name();
    // What: whether those words name a folder of the package that holds whitespace, which is the one reason the shape's five words become six.
    // Why: a name with no whitespace in it leaves the line readable as the shape has it, and a name no tree holds is no folder the message can send its reader to.
    if joined.chars().any(char::is_whitespace) && package.path().join(joined.as_str()).is_dir() {
        // What: where those words stand in the line.
        // Why: the joined name is no text the line holds, so the place a character's own is compared with is the words it was joined from.
        let starts: Vec<usize> = word_offsets(text);
        let first_word: usize = *starts.get(1)?;
        let last_word: &str = words.get(words.len() - 4)?;
        let last_end: usize = *starts.get(words.len() - 4)? + last_word.len();
        return Some(SpacedFolder {
            name: joined,
            span: first_word..last_end,
        });
    }
    return None;
}

/// What:
///  Where each whitespace-separated word of a text begins,
///  in bytes.
/// Why:
///  The words a line names its folder with are the line's own,
///  and their span is what says whether a character a message names stands inside the folder's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordOffsets = (text) => {
///   const starts: number[] = []
///   let afterASeparator = true
///   for (const [at, letter] of [...text].entries()) {
///     if (/\s/u.test(letter)) { afterASeparator = true; continue }
///     if (afterASeparator) { starts.push(at); afterASeparator = false }
///   }
///   return starts
/// }
/// ```
fn word_offsets(text: &str) -> Vec<usize> {
    // What: where each word begins so far.
    // Why: the caller asks for one word's place by its index.
    let mut starts: Vec<usize> = Vec::<usize>::new();
    // What: whether the character before this one was a separator, so this one begins a word.
    // Why: a word begins at the text's first character and after any whitespace run.
    let mut after_a_separator: bool = true;
    for (offset, letter) in text.char_indices() {
        if letter.is_whitespace() {
            after_a_separator = true;
            continue;
        }
        if after_a_separator {
            starts.push(offset);
            after_a_separator = false;
        }
    }
    return starts;
}

/// What:
///  The names a written folder text may have been meant as,
///  the text itself first and then the same text with the whitespace a doubled gap left beside it taken off one character at a time,
///  offered to a caller one at a time and never kept,
///  and a name whose first folder is longer than every name the package folder holds offered to no one.
/// Why:
///  The reader takes exactly one whitespace character as the separator at each end of a name,
///  so a gap of two characters or more leaves one beside the name on either side.
///  A folder name a tree the rules accept holds never ends in whitespace,
///  so the whole run before the file came from that gap and is taken off whole.
///  At the start the run is taken off one character at a time,
///  because a folder name may begin with whitespace and only the name a tree holds says how much of the run is its own,
///  and the name that keeps the most of the run is the one offered first.
///  Nothing more is read away than a doubled gap put there:
///  a name that the line did not write is named only by the reading of the words joined with one space.
///  No name is kept and the whole run costs one pass over the text:
///  a reader that built one name per character of the gap,
///  each as long as the line,
///  cost the square of the gap in time and in memory (0.25 s and 166 MiB at 16,000 characters,
///  3.3 s and 2,171 MiB at 64,000,
///  measured on 2026-11-27 against 0.00 s and 11 MiB of the release before),
///  while the list reader accepts a file of four mebibytes.
///  The names a folder of the tree can begin with bound the run:
///  a name whose first folder is longer than the longest name the package folder holds is no folder of the package,
///  so the caller is asked about the few names near the end of the run and about nothing else.
///
/// What:
///  Whether this name is one a folder of the package is called.
/// Why:
///  A name with no whitespace in it leaves the line readable as the shape has it,
///  and a name no tree holds is no folder the message can send its reader to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderOfThePackageIsCalled(package: PackageFolder, name: string): boolean {
///   return [...name].some((one) => /\s/u.test(one)) && isDirectory(pathJoin(package.path(), name));
/// }
/// ```
fn a_folder_of_the_package_is_called(
    package: &PackageFolder<'_>,
    name: &str,
) -> bool {
    // What: one name this read asks the file system about, which a control counts.
    // Why: a read that asked about one name per character of the gap cost the square of the gap, and the count is what holds that.
    #[cfg(test)]
    counted_work::note_candidate_name();
    // What: whether this name holds whitespace and is a folder the package holds.
    // Why: a name with no whitespace in it leaves the line readable as the shape has it, and a name no tree holds is no folder the message can send its reader to.
    return name.chars().any(char::is_whitespace) && package.path().join(name).is_dir();
}

/// In TS you'd write (pseudocode):
/// ```ts
/// const firstReading = (written, longestName, accepts) => {
///   const withoutTrailing = written.replace(/\s+$/u, '')
///   if (written !== withoutTrailing && accepts(written)) return { offset: 0, name: written }
///   const leading = [...withoutTrailing].findIndex((one) => !/\s/u.test(one))
///   const slash = withoutTrailing.indexOf('/')
///   for (let removed = 0; removed <= leading; removed++) {
///     const name = [...withoutTrailing].slice(removed).join('')
///     const first = (slash === -1 ? name.length : slash - [...withoutTrailing].slice(0, removed).join('').length)
///     if (removed < leading && longestName !== undefined && first > longestName) continue
///     if (accepts(name)) return { offset: [...withoutTrailing].slice(0, removed).join('').length, name }
///   }
///   return undefined
/// }
/// ```
fn first_reading_a_folder_holds<'text>(
    written: &'text str,
    longest_name: Option<usize>,
    package: &PackageFolder<'_>,
) -> Option<(usize, &'text str)> {
    // What: the text with the whitespace run at its end taken off.
    // Why: no folder name a tree the rules accept holds ends in whitespace, so everything at that end came from the gap before the file.
    let without_trailing: &str = written.trim_end_matches(char::is_whitespace);
    // What: the text as the line writes it, offered first when the end it writes holds whitespace of its own.
    // Why: the name the line writes is the one its reader meant whenever the tree holds it.
    if written != without_trailing && a_folder_of_the_package_is_called(package, written) {
        return Some((0, written));
    }
    // What: where the text's leading whitespace run ends, which is where the name's own first character stands.
    // Why: the loop below takes the run off one character at a time, so each name a tree could hold is offered once.
    let leading_end: usize = without_trailing.len()
        - without_trailing
            .trim_start_matches(char::is_whitespace)
            .len();
    // What: where the text's first folder name ends, or nothing when the text is one folder name.
    // Why: a leading run is added to that first folder, so its length is what a name the package folder holds bounds.
    let first_folder_end: Option<usize> = without_trailing.find('/');
    // What: how many bytes of the leading run have been taken off, which is where the walk starts.
    // Why: each step removes one character, so the next name begins where this one's first character ends,
    // and every offset before the first name the folder could hold names a first folder longer than any name it holds,
    // so offering each of them would build the gap's worth of names and ask about none of them.
    // Gotcha: the offset must stand on a character boundary, because the name offered is a slice of the text.
    let mut offset: usize = 0;
    if let (Some(end), Some(longest)) = (first_folder_end, longest_name)
        && end > longest
    {
        offset = end - longest;
        while offset > 0 && !without_trailing.is_char_boundary(offset) {
            offset -= 1;
        }
        offset = offset.min(leading_end);
    }
    while offset <= leading_end {
        let name: &str = &without_trailing[offset..];
        // What: one name this reading built, which a control counts.
        // Why: a reading that built a name for every character of the gap copied the square of the gap, and the count is what holds that.
        #[cfg(test)]
        counted_work::note_offered_name();
        // What: whether this name still begins with the gap's whitespace, so its first folder is that run followed by one.
        // Why: only then does the length of a name the package folder holds say anything about it.
        let keeps_whitespace: bool = offset < leading_end;
        // What: how long that first folder would be, in bytes, which is the length the file system counts.
        // Why: a run of whitespace longer than every name in the package folder names no folder it holds.
        let first_folder: usize = match first_folder_end {
            Some(end) => end - offset,
            None => name.len(),
        };
        // What: whether a folder of the package could be called this name at all.
        // Why: a name beginning with no whitespace is one the line wrote whole, and its length says nothing about where it is.
        let a_folder_could_be_called_this: bool = if !keeps_whitespace {
            true
        } else {
            match longest_name {
                Some(longest) => first_folder <= longest,
                None => true,
            }
        };
        if a_folder_could_be_called_this && a_folder_of_the_package_is_called(package, name) {
            return Some((offset, name));
        }
        if offset >= leading_end {
            return None;
        }
        // What: one character of the leading run, which is one step of the removal the reader takes.
        // Why: the run is counted in characters, so a tab, a no-break space and a space are one step each.
        offset += without_trailing[offset..]
            .chars()
            .next()
            .map_or(1, char::len_utf8);
    }
    return None;
}

/// What:
///  Whether the `->` at a position is set off with one whitespace character on each side.
/// Why:
///  A `uses` or `file-uses` line sets its arrow off that way,
///  and both the arrow search and the doubled-arrow check must read the same rule,
///  or a line one of them refuses would be a line the other reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setOff = (text: string, at: number) =>
///   /\s/.test(text[at - 1] ?? '') && /\s/.test(text[at + 2] ?? '')
/// ```
fn set_off_by_whitespace(
    text: &str,
    at: usize,
) -> bool {
    // What: the character before this `->`, or nothing when the text begins with it.
    // Why: a name's own `->` has no whitespace in front of it, so it is never taken for the arrow.
    let before: Option<char> = text[..at].chars().next_back();
    // What: the character after this `->`, or nothing when the text ends with it.
    // Why: an arrow at the end of a line names nothing, so the line holds no such arrow.
    let after: Option<char> = text[at + ARROW.len()..].chars().next();
    // What: whether whitespace stands on both sides, which is what sets an arrow off.
    // Why: that is the shape a printed line writes and a reader takes as its own arrow.
    return before.is_some_and(char::is_whitespace) && after.is_some_and(char::is_whitespace);
}

/// What:
///  Where the first `->` a text sets off with one whitespace character on each side begins,
///  or nothing when it sets none off that way.
/// Why:
///  A `uses` line sets its arrow off with whitespace,
///  and that whitespace may be a tab or a no-break space as well as a space,
///  so the arrow is found by the characters around it and never by a literal spelling.
///  A folder name in front of the arrow holds no arrow word (no line could name such a folder),
///  so the first `->` set off this way is the line's own arrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arrowBetweenWhitespace = (text) => {
///   const at = text.indexOf('->')
///   return at !== -1 && isWhitespace(text[at - 1]) && isWhitespace(text[at + 2]) ? at : undefined
/// }
/// ```
pub(crate) fn arrow_between_whitespace(text: &str) -> Option<usize> {
    for (index, _found) in text.match_indices(ARROW) {
        if set_off_by_whitespace(text, index) {
            return Some(index);
        }
    }
    return None;
}

/// What:
///  Where the last `->` a text sets off with one whitespace character on each side begins,
///  or nothing when it sets none off that way.
/// Why:
///  In a `file-uses` line the line's own arrow is the last one set off that way:
///  a file name is one word and holds no whitespace,
///  so no arrow of a file name can follow it,
///  while the folder before it may hold an arrow word of its own.
///  The folder's arrow is read first by `arrow_between_whitespace`,
///  which is what a `uses` line needs,
///  and a `file-uses` line needs this one so a name such as `src/x -> y` stays part of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastArrowBetweenWhitespace = (text) => {
///   let found = undefined
///   for (let at = text.indexOf('->'); at !== -1; at = text.indexOf('->', at + 1))
///     if (isWhitespace(text[at - 1]) && isWhitespace(text[at + 2])) found = at
///   return found
/// }
/// ```
fn last_arrow_between_whitespace(text: &str) -> Option<usize> {
    // What: where the last set-off arrow found so far begins, or nothing when none is.
    // Why: the loop keeps the latest answer rather than stopping at the first.
    let mut found: Option<usize> = None;
    for (index, _arrow) in text.match_indices(ARROW) {
        if set_off_by_whitespace(text, index) {
            found = Some(index);
        }
    }
    return found;
}

/// What:
///  How many `->` a text sets off with one whitespace character on each side.
/// Why:
///  A `file-uses` line holds one arrow only,
///  and a line of six words is either a doubled arrow or an extra word:
///  counting the arrows is what tells its reader which of the two mistakes it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arrowsSetOff = (text) => [...text.matchAll(/->/g)].filter((one) => setOff(text, one.index!)).length
/// ```
pub(crate) fn arrows_between_whitespace(text: &str) -> usize {
    // What: the number of arrows set off on both sides found so far.
    // Why: the caller compares it with one, so it counts rather than stops at the first.
    let mut count: usize = 0;
    for (index, _found) in text.match_indices(ARROW) {
        if set_off_by_whitespace(text, index) {
            count += 1;
        }
    }
    return count;
}

/// What:
///  The two names of a `uses` line,
///  each with the one whitespace character that sets it off from the arrow taken away.
/// Why:
///  The line is read from the two sides of its arrow,
///  and exactly one whitespace character on each side is the separator:
///  a second one beside a name belongs to that name,
///  because a folder name may start with one and a hand-aligned line is read rather than refused.
///  Neither side can be missing,
///  because the arrow was found with whitespace on both of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arrowSides = (text) => {
///   const at = arrowBetweenWhitespace(text)
///   return at === undefined ? undefined : [text.slice(0, at - 1), text.slice(at + 3)]
/// }
/// ```
pub(crate) fn arrow_sides(text: &str) -> Option<(&str, &str)> {
    // What: where the line's own arrow begins, or nothing when it sets none off with whitespace.
    // Why: the arrow is the one word a folder name in front of it cannot be mistaken for.
    let arrow: usize = arrow_between_whitespace(text)?;
    // What: the name before the arrow and the name after it.
    // Why: the whitespace the arrow was found with is the separator, and what stands beside it is the name.
    // Gotcha: neither `?` can give nothing here: `arrow_between_whitespace` answered only where a whitespace character stands on both sides of the arrow, so the two strips below always find one.
    let before: &str = text[..arrow].strip_suffix(char::is_whitespace)?;
    let after: &str = text[arrow + ARROW.len()..].strip_prefix(char::is_whitespace)?;
    return Some((before, after));
}

//! What:
//!  One line of a layout rule's allow list:
//!  the shape it reads as,
//!  the words that spell each shape,
//!  and the one way each shape is written.
//! Why:
//!  A line is the unit a person edits,
//!  and a line that reads as no shape must fail the run rather than pass for an entry,
//!  because a silently ignored line would let a finding through.
//!  The list that holds the entries is `layout_allow_list.rs`;
//!  it reads them from here and never walks a line itself.
//!  A `uses` line is read back exactly as the rule prints its key:
//!  the four words the shape is written with,
//!  or,
//!  when a folder name holds a space,
//!  the two sides of the arrow the line holds,
//!  so a name the rule prints is a name the reader reads.
//!  A listed path is then read back against the package folder,
//!  so a line that climbs out with `..` and comes back in names the folder every key names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type AllowEntry = { line: number; text: string; kind: AllowKind };
//! function parseEntries(text: string, base: Path): AllowEntry[];
//! ```

/// Import the words and the arrow reading a shape is written with.
use super::layout_allow_entries_arrows::{
    arrow_between_whitespace,
    arrow_sides,
    arrows_between_whitespace,
    spaced_file_use_folder,
};
/// Import the notes a message writes for a character a reader cannot see,
///  and the count of names a sentence quotes.
use super::layout_allow_entries_unseen_character_notes::{
    counted_words,
    quote_of,
    unseen_character_note,
    unseen_character_note_in_a_folder_name,
    whitespace_character_description,
};
/// Import the spelling of a finding's key,
///  and the one spelling of a listed path.
use crate::{
    layout_finding::{
        key_path,
        spelled_unreadable,
    },
    markdown_lfs_target::lexical_normal,
};
/// Import the set that keeps one line from repeating another,
///  and native paths.
use std::{
    collections::BTreeSet,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  What one entry of a list tolerates.
/// Why:
///  A use is suppressed before loops are found;
///  a finding key is matched against the findings that were produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowKind = { kind: 'folder-use'; from: Path; to: Path }
///   | { kind: 'file-use'; folder: Path; from: string; to: string }
///   | { kind: 'key'; key: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AllowKind {
    /// One use between two folders of the package.
    FolderUse {
        /// The folder whose code uses.
        from: PathBuf,
        /// The folder it uses.
        to: PathBuf,
    },
    /// One use between two files of one folder.
    FileUse {
        /// The folder both files are in.
        folder: PathBuf,
        /// The file whose code uses.
        from: String,
        /// The file it uses.
        to: String,
    },
    /// The exact key one finding reports.
    Key(
        /// The key text,
        /// as `--debug` prints it.
        String,
    ),
}

/// What:
///  One line of a list,
/// as written and as read.
/// Why:
///  A finding about a dead entry points at that line,
///  and its message quotes the line so the reader can find it.
///  The message also says where a character it names stands,
///  counted in characters from the line's first one,
///  so the entry keeps the column it starts at:
///  the reader trims the whitespace around a line,
///  and counting from the trimmed text would be off by the indent.
///  A character is a Unicode scalar value,
///  so a tab,
///  a no-break space and an ideographic space are one each,
///  though an editor may draw them as several cells or write one as more than one byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowEntry = { line: number; column: number; text: string; kind: AllowKind };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllowEntry {
    /// One-based line of the list file.
    pub line: usize,
    /// One-based column of the entry's first character in that line,
    ///  one past the whitespace the reader trims.
    pub column: usize,
    /// The line as written,
    /// without surrounding spaces.
    pub text: String,
    /// What the line tolerates.
    pub kind: AllowKind,
}

/// What:
///  What one entry tolerates,
///  written the one way every spelling of it reads.
/// Why:
///  No line may repeat another,
///  and `uses ./src/a/ -> src/b` repeats `uses src/a -> src/b`:
///  a `.` segment and a trailing separator name the same folder,
///  so the list must say so rather than hold two lines for one use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entryIdentity(entry): string
/// ```
impl AllowEntry {
    /// The entry's kind in the words the list writes it.
    pub fn identity(&self) -> String {
        return match &self.kind {
            AllowKind::FolderUse {
                from,
                to,
            } => format!(
                "{FOLDER_USE_WORD} {} {ARROW} {}",
                from.display(),
                to.display()
            ),
            AllowKind::FileUse {
                folder,
                from,
                to,
            } => format!("{FILE_USE_WORD} {} {from} {ARROW} {to}", folder.display()),
            AllowKind::Key(key) => key.clone(),
        };
    }
}

/// What:
///  Why a path an entry names may not be used,
///  or nothing when it may.
/// Why:
///  A finding shows paths relative to the package,
///  and an absolute path would mean a different file on every machine.
///  A relative path may climb out of the package with `..`,
///  because a module a `#[path]` names elsewhere is a folder of the package's tree
///  and every key about it writes that walk from the package folder;
///  a key the rule prints and the reader refuses would be the rule contradicting itself.
///  Keys hold `/` between segments on every platform,
///  so an entry written with a backslash would name a path no key matches,
///  and a folder whose name holds a backslash cannot be listed at all:
///  saying so is better than a line that tolerates nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unusableReason(path: string): string | undefined;
/// ```
fn unusable_reason(path: &str) -> Option<&'static str> {
    if path.is_empty() {
        return Some("names no folder");
    }
    if path.contains('\\') {
        return Some("holds a backslash, and every path is written with `/` on every machine");
    }
    if Path::new(path).is_absolute() {
        return Some("is absolute");
    }
    return None;
}

/// What:
///  One path as an entry names it:
///  with `.` segments,
///  a trailing separator and the folders a `..` reads back over gone,
///  so `./src/a` and `src/a/` name the folder a finding names.
/// Why:
///  A use is counted from the path the code makes,
///  while an entry is read from its own words,
///  so a spelling difference between them would make a line that records a use tolerate nothing.
///  A `.` on its own names the package folder itself,
///  which is how a key writes it,
///  and `./` is the same folder.
///  A `..` that names nothing before it stays,
///  because a folder a `#[path]` names outside the package is written by that walk from the package folder:
///  `../outside` is the folder of a module declared `#[path = "../../outside/mod.rs"]`,
///  and reading it away would name a folder inside the package instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listedPath = (text) => {
///   const normal = lexicalNormalKeepingARisingDotDot(text)
///   return normal === '' && text !== '' ? '.' : normal
/// }
/// ```
fn listed_path(text: &str) -> PathBuf {
    let mut path: PathBuf = PathBuf::new();
    for part in text.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            // What: whether this `..` reads back over the folder before it, or names one above the package.
            // Why: a `..` with no folder before it is the walk out of the package, and reading it away would rename the folder.
            let over_a_folder: bool = matches!(
                path.components().next_back(),
                Some(std::path::Component::Normal(_))
            );
            if over_a_folder {
                path.pop();
            } else {
                path.push(part);
            }
            continue;
        }
        path.push(part);
    }
    // What: the spelling a key uses for the package folder, kept instead of being read away.
    // Why: an entry about the package folder must compare equal to the key that names it.
    if path.as_os_str().is_empty() && !text.is_empty() {
        return PathBuf::from(".");
    }
    return path;
}

/// What:
///  Read one line as an entry,
///  or say why it names nothing.
/// Why:
///  A line that is a misspelling must fail the run,
///  because a silently ignored line would let a finding through.
///  The package folder reads every listed path back into the one spelling a key writes,
///  so what a line names and what a finding names meet in one place.
///  Every sentence quotes the line with the characters a reader cannot see spelled,
///  because a line a copied page led with a mark looks like a line that reads.
///
/// The package folder is passed as one reader of it,
///  so a list whose lines ask how long the longest name it holds is asks a folder that is listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryOf(line: number, column: number, text: string, package: PackageFolder): AllowEntry;
/// ```
pub(crate) fn entry_of(
    line: usize,
    column: usize,
    text: &str,
    package: &PackageFolder<'_>,
) -> Result<AllowEntry, String> {
    // What: the folder every listed path is read back against.
    // Why: a path in an entry is relative to the package folder, and a key writes that walk.
    let base: &Path = package.path();
    let words: Vec<&str> = text.split_whitespace().collect::<Vec<&str>>();
    let kind: AllowKind = if words.first() == Some(&FOLDER_USE_WORD) {
        let (from, to): (&str, &str) = use_ends(line, column, text)?;
        for path in [from, to] {
            if let Some(reason) = unusable_reason(path) {
                let (spelled, note): (String, String) = quote_of(text, column);
                return Err(format!(
                    "Line {line} reads `{spelled}`. It names a folder that {reason}. A path is relative to the package folder, as findings show it.{note}"
                ));
            }
        }
        AllowKind::FolderUse {
            from: spelled_path(base, &listed_path(from)),
            to: spelled_path(base, &listed_path(to)),
        }
    } else if words.first() == Some(&FILE_USE_WORD) {
        // What: whether the first word of the folder's place is a path this shape cannot carry.
        // Why: an absolute path or a backslash is a cause no rename for a space mends,
        // and a line of more than five words is read for that cause as a five-word one is.
        if words.len() > 5
            && let Some(reason) = unusable_reason(words[1])
        {
            let (spelled, note): (String, String) = quote_of(text, column);
            return Err(format!(
                "Line {line} reads `{spelled}`. It names a folder that {reason}. A path is relative to the package folder, as findings show it.{note}"
            ));
        }
        if let Some(folder) = spaced_file_use_folder(text, words.as_slice(), package) {
            // What: the folder's name with every character a reader cannot see spelled, so the message names the folder that is there.
            // Why: a tab or a no-break space prints as nothing, and a reader shown `src/cd` would look for a folder the package may well hold.
            let spelled_folder: String = spelled_unreadable(folder.name.as_str());
            // What: whether every whitespace character in the name is a space.
            // Why: a space is the one whitespace character a reader can see, so only another one needs its name and code point.
            let mut holds_only_spaces: bool = true;
            for letter in folder.name.chars() {
                if letter.is_whitespace() && letter != ' ' {
                    holds_only_spaces = false;
                    break;
                }
            }
            // What: what the name holds, and what renaming must give.
            // Why: a name holding a tab is fixed by a rename that also keeps spaces, and the sentence must not send its reader to the wrong place.
            let (holds, fix): (String, &str) = if holds_only_spaces {
                (String::from("which holds a space"), "space")
            } else {
                (
                    format!(
                        "which holds {}",
                        whitespace_character_description(folder.name.as_str())
                    ),
                    "whitespace character",
                )
            };
            let (spelled, _note): (String, String) = quote_of(text, column);
            // What: whether the folder holds a module file, which is what a loop of files inside it is made of.
            // Why: a folder that holds none has no loop to untangle, and sending its reader to untangle one sends them to something that is not there.
            let holds_a_module: bool =
                package.holds_a_module_file(base.join(folder.name.as_str()).as_path());
            // What: the edit open to the line's reader, which is the rename either way and the untangling only while the folder holds files to untangle.
            // Why: the two edits are the only two ways a loop through such a folder stops needing a line.
            let remedy: String = if holds_a_module {
                format!(
                    "Rename the folder so its name holds no {fix}, or untangle the loop of files inside it."
                )
            } else {
                format!(
                    "Rename the folder so its name holds no {fix}: it holds no module file, so no loop of files inside it needs such a line."
                )
            };
            // What: the sentence about a character the line holds that a reader cannot see.
            // Why: a character in the folder's own name is no character its reader can take out, and the rename above is the edit.
            let note: String = unseen_character_note_in_a_folder_name(text, column, folder.span);
            return Err(format!(
                "Line {line} reads `{spelled}`. It names the folder `{spelled_folder}`, {holds}: a `file-uses` line sets its five words off with one whitespace character each, so it cannot carry a name that holds one. {remedy}{note}"
            ));
        }
        if words.len() != 5 || words[3] != ARROW {
            let (spelled, note): (String, String) = quote_of(text, column);
            // What: whether the line sets more than one arrow off with whitespace, which is one way its five words become more.
            // Why: a doubled arrow is a different mistake from an extra word, and its reader has to know which one is theirs.
            if arrows_between_whitespace(text) > 1 {
                return Err(format!(
                    "Line {line} reads `{spelled}`. A use between two files is written `file-uses <folder> <file> {ARROW} <file>`, and it holds one `{ARROW}` only: two `{ARROW}` are set off by whitespace.{note}"
                ));
            }
            // What: whether the line holds the shape's five words with another word in the arrow's place.
            // Why: a misspelt or misplaced arrow is the likeliest typo, and a count of five words the line already has names no cause.
            if words.len() == 5 {
                return Err(format!(
                    "Line {line} reads `{spelled}`. A use between two files is written `file-uses <folder> <file> {ARROW} <file>`, which is five words, and the fourth word must be `{ARROW}`: this line's fourth word is `{}`.{note}",
                    spelled_unreadable(words[3])
                ));
            }
            return Err(format!(
                "Line {line} reads `{spelled}`. A use between two files is written `file-uses <folder> <file> {ARROW} <file>`, which is five words; this line is {}.{note}",
                counted_words(words.len())
            ));
        }
        if let Some(reason) = unusable_reason(words[1]) {
            let (spelled, note): (String, String) = quote_of(text, column);
            return Err(format!(
                "Line {line} reads `{spelled}`. It names a folder that {reason}. A path is relative to the package folder, as findings show it.{note}"
            ));
        }
        AllowKind::FileUse {
            folder: spelled_path(base, &listed_path(words[1])),
            from: String::from(words[2]),
            to: String::from(words[4]),
        }
    } else {
        AllowKind::Key(String::from(text))
    };
    return Ok(AllowEntry {
        line,
        column,
        text: String::from(text),
        kind,
    });
}

/// What:
///  One listed path written the way a finding's key writes that folder:
///  read back against the package folder,
///  then shown from it.
/// Why:
///  A line may climb out of the package with `..` and come back into it:
///  with the package folder named `p`,
///  `uses ../p/src/a -> src/b` names the use `src/a -> src/b`,
///  which is the spelling every key prints.
///  Reading every listed path into that spelling once,
///  as the list is read,
///  gives tolerance,
///  death and the repeat check one answer for one use,
///  where the listed spelling and the key's disagreed:
///  a repeat written two ways stayed unreported,
///  and a `file-uses` folder the walk names one way tolerated nothing when the line spelled it the other.
///  A line's own text stays as written,
///  because a dead entry quotes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spelled = (base: Path, listed: string) => keyPath(lexicalNormal(base.join(listed)), base)
/// ```
fn spelled_path(
    base: &Path,
    listed: &Path,
) -> PathBuf {
    return PathBuf::from(key_path(&lexical_normal(&base.join(listed)), base).as_str());
}

/// What:
///  Whether a folder name,
///  written into a `uses` line,
///  would hold an arrow word of its own.
/// Why:
///  Such a line would not say which of its arrows is the line's own,
///  so its reader would take the name for another pair of folders.
///  The test is the line itself rather than a pattern over the name,
///  so the check cannot drift from what the reader reads:
///  the name is written where a printed line writes it,
///  between the word and its arrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameHoldsAnArrowWord = (name) => arrowBetweenWhitespace(`uses ${name} `) !== undefined
/// ```
pub(crate) fn name_holds_an_arrow_word(name: &str) -> bool {
    return arrow_between_whitespace(format!("{FOLDER_USE_WORD} {name} ").as_str()).is_some();
}

/// What:
///  The two folders one `uses` line names.
/// Why:
///  The shape is four words,
///  and a folder name may hold a space,
///  so the words alone cannot say where one name ends:
///  the arrow the line holds is the one word a name in front of it cannot be mistaken for,
///  and the rule prints a key in exactly this shape,
///  so what a run prints is what the next run reads.
///  The four words are read when the line sets them off with one whitespace character each;
///  every other line is read from the two sides of its arrow,
///  with exactly the one whitespace character on each side taken off,
///  whatever that character is,
///  because a folder name may start with one and the space a line sets its words off with must never be read as part of a name or the other way round.
///  One rule therefore holds for both sides of the arrow and for the space after the word:
///  a second whitespace character beside a name is part of that name and not a separator.
///  No folder name a tree the rules accept can hold ends in whitespace,
///  so a line that leaves one before the arrow names no folder of any tree and is reported dead,
///  which costs its own line and not the rule's whole report.
///  A name that holds the arrow itself is refused before any check,
///  because the line would not say which folder the one used is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useEnds(line: number, text: string): [string, string];
/// ```
fn use_ends(
    line: usize,
    column: usize,
    text: &str,
) -> Result<(&str, &str), String> {
    // What: the line as every sentence below quotes it, and the sentence about a character a reader cannot see.
    // Why: a refusal that printed such a character would show a line other than the one the file holds, and only a line that holds one pays for the note.
    let spelled: String = spelled_unreadable(text);
    let note: String = unseen_character_note(text, column);
    // What: the two names the line sets off from its arrow, or nothing when it sets no arrow off with whitespace.
    // Why: one rule reads every spelling, so a tab or a no-break space beside a name is read as a space is.
    let Some((before_arrow, after_arrow)) = arrow_sides(text) else {
        return Err(format!(
            "Line {line} reads `{spelled}`. A use between two folders is written `uses <folder> {ARROW} <folder>`, with one whitespace character after the word `uses`, one before the arrow and one after it, and a folder name on each side.{note}"
        ));
    };
    // What: whether the name after the arrow holds an arrow word of its own.
    // Why: the reader takes the first arrow as the line's own, so a second one names a folder no tree holds.
    if arrow_between_whitespace(after_arrow).is_some() {
        return Err(format!(
            "Line {line} reads `{spelled}`. A use between two folders is written `uses <folder> {ARROW} <folder>`, and no folder name holds an arrow word: two `{ARROW}` are set off by whitespace.{note}"
        ));
    }
    // What: the line before the arrow, which begins with the word every `uses` line starts with.
    // Why: the caller dispatched on that word, so only the name and its separator can be missing here.
    let Some(after_the_word) = before_arrow.strip_prefix(FOLDER_USE_WORD) else {
        // What: a refusal no line reaches: the caller dispatched on this word as the line's first word.
        // Why: it stays a sentence rather than a panic, so a caller that one day does not dispatch still fails with an answer instead of a crash.
        return Err(format!(
            "Line {line} reads `{spelled}`. A use between two folders is written `uses <folder> {ARROW} <folder>`.{note}"
        ));
    };
    // What: the name before the arrow, with the one whitespace character that sets it off the word taken away.
    // Why: what stands between the word and the arrow is the name, so no whitespace there means no name.
    // Gotcha: `uses -> src/b` reaches the default, because the arrow's own whitespace is all that follows the word.
    let from: &str = after_the_word
        .strip_prefix(char::is_whitespace)
        .unwrap_or_default();
    // What: a line that sets its word and its arrow off with two whitespace characters, which leaves no name at all.
    // Why: the reader takes exactly one character as the separator, so what stands between them is the name, and nothing is no folder.
    if from.is_empty() {
        return Err(format!(
            "Line {line} reads `{spelled}`. No folder name stands before the arrow: a use between two folders is written `uses <folder> {ARROW} <folder>`.{note}"
        ));
    }
    return Ok((from, after_arrow));
}

/// What:
///  Read every line of a list from its text.
/// Why:
///  A blank line and a line that starts with `#` carry nothing;
///  every other line must read as one entry,
///  and no line may repeat another,
///  because a list that names one thing twice is not a list of distinct findings.
///  A repeat is one use however it is spelled,
///  so the two spellings a `..` walk allows are caught here,
///  where every listed path already stands in the spelling a key writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseEntries(text: string, base: Path): AllowEntry[];
/// ```
pub fn parse_entries(
    text: &str,
    base: &Path,
) -> Result<Vec<AllowEntry>, String> {
    let mut entries: Vec<AllowEntry> = Vec::<AllowEntry>::new();
    let mut seen: BTreeSet<String> = BTreeSet::<String>::new();
    // What: the package folder every line is read against, listed at most once however many lines ask.
    // Why: a line's folder is read back against the package folder, and a six-word line asks how long its longest name is.
    let package: PackageFolder<'_> = PackageFolder::at(base);
    for (index, raw) in text.lines().enumerate() {
        let line: usize = index + 1;
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // What: the column the entry starts at, counted in characters from the line's first one.
        // Why: the reader trims the whitespace around a line, and counting from the trimmed text would be off by the indent.
        let column: usize = raw.chars().count() - raw.trim_start().chars().count() + 1;
        let entry: AllowEntry = entry_of(line, column, trimmed, &package)?;
        if !seen.insert(entry.identity()) {
            // What: the repeated line as the sentence quotes it, with every character a reader cannot see spelled.
            // Why: a line copied from another file can hold a mark that prints as nothing, and the quote would look like the line above it.
            let spelled: String = spelled_unreadable(entry.text.as_str());
            return Err(format!(
                "Line {line} repeats the entry `{spelled}` that an earlier line already holds.{}",
                unseen_character_note(entry.text.as_str(), column)
            ));
        }
        entries.push(entry);
    }
    return Ok(entries);
}

/// Import the words and the arrow reading a shape is written with,
///  so a caller asks this file for every spelling of a line.
pub(crate) use crate::layout_allow_entries_arrows::{
    ARROW,
    FILE_USE_WORD,
    FOLDER_USE_WORD,
    SET_OFF_ARROW,
};
/// Import the package folder a line is read against,
///  which keeps one answer per folder however many lines ask.
pub(crate) use crate::layout_allow_entries_package_folder::PackageFolder;
/// Import the counters the cost controls read,
/// which the folder file carries.
#[cfg(test)]
pub(crate) use crate::layout_allow_entries_package_folder::counted_work;

//! What:
//!  The sentences a dead line earns:
//!  the file name advice,
//!  the count of names the rule prints,
//!  and the characters a repair takes out.
//! Why:
//!  A finding must name the affected line and say plainly what a repair does,
//!  so the words live together and the finding reads them,
//!  and the reading of an edited line stands beside them without being the finding itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function fileNamesTheRulePrints(count: number): string;
//! function takeOutWhatAReaderCannotSee(count: number): string;
//! ```

/// Import the words one edited line is read through.
use super::layout_allow_list_dead_entry_edits::word_starts;
/// Import the reading of a line one edit would leave,
///  and the whitespace the two ends of that reading are cut at.
use super::layout_allow_list_dead_entry_edits::{
    kept_run,
    leading_whitespace,
    trailing_whitespace,
};
/// Import the entry shapes a dead line is read as.
use crate::layout_allow_list::{
    AllowEntry,
    AllowKind,
};
/// Import the character spellings a sentence quotes.
use crate::layout_finding::{
    first_unseen_character,
    spelled_unreadable,
    the_characters_named,
    unseen_character_count,
};
/// Import the one spelling of a listed path.
use crate::markdown_lfs_target::lexical_normal;
/// Import native paths and the set of a package's module files.
use std::{
    collections::BTreeSet,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  The line numbers of the other dead lines whose edit gives the same line,
///  written the way a sentence lists them.
/// Why:
///  A sentence that names one line says `line 2`,
///  two say `lines 2 and 5`,
///  and three say `lines 2, 5 and 9`:
///  a list of numbers with no word between them is no sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesListed = (lines) => lines.length === 1
///   ? `line ${lines[0]}`
///   : `lines ${lines.slice(0, -1).join(', ')} and ${lines[lines.length - 1]}`
/// ```
pub(crate) fn lines_listed(lines: &[usize]) -> String {
    // What: one line is named on its own, and two or more are a list.
    // Why: `lines 2` is wrong and `line 2 and 5` is wrong, so the two shapes need two spellings.
    let Some((last, others)) = lines.split_last() else {
        return String::new();
    };
    if others.is_empty() {
        return format!("line {last}");
    }
    // What: the numbers before the last one, set off from each other by a comma.
    // Why: the last one joins the list with `and`, which is how a sentence names a list of lines.
    let mut listed: String = String::new();
    for (at, line) in others.iter().enumerate() {
        if at > 0 {
            listed.push_str(", ");
        }
        listed.push_str(format!("{line}").as_str());
    }
    return format!("lines {listed} and {last}");
}

/// What:
///  The first character of a dead `file-uses` line's file names that a reader cannot see,
///  with its place among the entry's characters,
///  when no module of the folder is called that file name.
/// Why:
///  A line that spells a real module file's own name is dead because its use is gone,
///  and the name the finding prints is the one the line already holds:
///  taking the character out would name a file the folder does not have.
///  The folder's own name is no file name,
///  so a character there earns no such advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileNameAdvice = (entry, moduleFiles, base) => {
///   const { folder, from, to } = entry.kind
///   const words = entry.text.split(/\s+/u)
///   const starts = wordStarts(entry.text)
///   for (const [at, name] of [[2, from], [4, to]]) {
///     const first = [...name].findIndex(printsAsNothing)
///     if (first === -1 || words[at] !== name) continue
///     if (moduleFiles.has(join(base, folder, name))) continue
///     return [name[first], starts[at] + first + 1]
///   }
///   return undefined
/// }
/// ```
pub(crate) fn file_name_advice(
    entry: &AllowEntry,
    module_files: &BTreeSet<PathBuf>,
    base: &Path,
) -> Option<(char, usize)> {
    let AllowKind::FileUse {
        folder,
        from,
        to,
    } = &entry.kind
    else {
        return None;
    };
    // What: the line's words, so a name is answered only where the shape puts it.
    // Why: a file name that happens to appear inside the folder's text is no file word of this line.
    let words: Vec<&str> = entry.text.split_whitespace().collect::<Vec<&str>>();
    // What: where each word begins, counted in characters from the line's first one.
    // Why: the message gives a place in the line, and a name's own position is not that place.
    let starts: Vec<usize> = word_starts(entry.text.as_str());
    for (index, name) in [(2_usize, from), (4_usize, to)] {
        // What: the first character of this file name a reader cannot see, with its place inside the name.
        // Why: a file name that holds none needs no edit.
        let Some((letter, position)) = first_unseen_character(name.as_str()) else {
            continue;
        };
        if words.get(index) != Some(&name.as_str()) {
            continue;
        }
        // What: the path this name would have in the folder, in the spelling the walk gives the file it read.
        // Why: a module the folder holds is a name the line already spells, and its dead line is deleted,
        // and the tree writes a file outside the package as the walk from the package folder, so the line's own `..` must be read back before the two spellings meet.
        let path: PathBuf = lexical_normal(&base.join(folder).join(name));
        if module_files.contains(&path) {
            continue;
        }
        let Some(start) = starts.get(index) else {
            continue;
        };
        return Some((letter, start + position));
    }
    return None;
}

/// What:
///  How many characters of a dead `file-uses` line's file names the advice changes,
///  and how many file names hold them.
/// Why:
///  A file name's edit takes such a character out of the names the advice names and out of nothing else,
///  so the count a sentence about that edit gives is theirs alone:
///  a character of the folder's own name is part of a name the package holds,
///  and a character of a real module's own name is part of the name the rule prints,
///  which the same sentence goes on to ask its reader to write.
///  The number of names chooses the noun,
///  so two characters in one name still speak of one file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changedByTheFileNameEdit = (entry, moduleFiles, base) => {
///   let characters = 0, names = 0
///   for (const name of [entry.from, entry.to]) {
///     const held = unseenCharacters(name).length
///     if (held === 0) continue
///     if (moduleFiles.has(normalise(join(base, entry.folder, name)))) continue
///     characters += held; names += 1
///   }
///   return [characters, names]
/// }
/// ```
pub(crate) fn unseen_characters_the_file_name_edit_changes(
    entry: &AllowEntry,
    module_files: &BTreeSet<PathBuf>,
    base: &Path,
) -> (usize, usize) {
    // What: the two file names of the line, or nothing when it is of another shape.
    // Why: a key line and a folder use name no file.
    let AllowKind::FileUse {
        folder,
        from,
        to,
        ..
    } = &entry.kind
    else {
        return (0, 0);
    };
    // What: the characters the advice changes and the names that hold them.
    // Why: the sentence counts characters and names the noun after the names.
    let mut characters: usize = 0;
    let mut names: usize = 0;
    for name in [from, to] {
        // What: how many characters of this name a reader cannot see.
        // Why: a name that holds none needs no edit and is no name the sentence speaks of.
        let held: usize = unseen_character_count(name.as_str());
        if held == 0 {
            continue;
        }
        // What: the path this name would have in the folder, in the spelling the walk gives the file it read.
        // Why: a module the folder holds is a name the line already spells, and its dead line is deleted,
        // so the advice leaves the name the rule prints where it is.
        if module_files.contains(&lexical_normal(&base.join(folder).join(name.as_str()))) {
            continue;
        }
        characters += held;
        names += 1;
    }
    return (characters, names);
}

/// What:
///  The words that name how many file names the rule prints:
///  one,
///  or more than one.
/// Why:
///  A line whose two file names hold such a character takes the character out of both,
///  and a sentence that spoke of "the file name" over two of them sent its reader to one name.
///  The noun follows the number of names the edit changes,
///  so two characters inside one file name still speak of that one file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printedNames = (count) => (count === 1 ? 'file name' : 'file names');
/// ```
pub(crate) fn file_names_the_rule_prints(count: usize) -> &'static str {
    return match count {
        0 | 1 => "file name",
        _ => "file names",
    };
}

/// What:
///  The edit a dead key line takes when the characters a reader cannot see stand in its words.
/// Why:
///  Such a character is not whitespace,
///  so nothing on the line sets it off as a separator
///  and the reader makes it part of the word beside it:
///  taking it out is the one edit,
///  and a whitespace character goes where it stood only if it stood where one belongs.
///  A line holding two of them takes both edits,
///  and a sentence naming one would leave the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeOut = (count) => `Take ${named(count)} out of the line, and write a whitespace character where ${count === 1 ? 'it' : 'each'} stood if ${count === 1 ? 'it' : 'it'} stood where one belongs.`
/// ```
pub(crate) fn take_out_what_a_reader_cannot_see(count: usize) -> String {
    if count == 1 {
        return String::from(
            "Take that character out of the line, and write a whitespace character where it stood if it stood where one belongs.",
        );
    }
    return format!(
        "Take {} out of the line, and write a whitespace character where each of them stood if it stood where one belongs.",
        the_characters_named(count)
    );
}

/// What:
///  Every whitespace character a dead `uses` line read as part of a name,
///  with where it stands,
///  one phrase per run of them.
/// Why:
///  One whitespace character on each side of a name is the separator and every character beside it belongs to the name,
///  so a reader whose line is dead has to remove that run and leave one separator,
///  and a help that named only the first character would leave a gap of three characters dead after one edit,
///  with the same help again.
///  A `file-uses` line has no such character,
///  because its folder is one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptCharacters = (entry) => {
///   if (entry.kind !== 'folder-use') return []
///   const kept: string[] = []
///   const leading = /^\s+/u.exec(entry.from)?.[0]
///   const trailing = /\s+$/u.exec(entry.from)?.[0]
///   const secondLeading = /^\s+/u.exec(entry.to)?.[0]
///   if (leading) kept.push(run(leading, `after the word \`uses\`, before \`${entry.from.trim()}\``))
///   if (trailing) kept.push(run(trailing, `after \`${entry.from.trim()}\`, before \`->\``))
///   if (secondLeading) kept.push(run(secondLeading, `after \`->\`, before \`${entry.to.trim()}\``))
///   return kept
/// }
/// ```
pub(crate) fn the_characters_a_dead_line_kept(entry: &AllowEntry) -> Vec<String> {
    // What: the two names of a folder use, or nothing when the line is of another shape.
    // Why: only a `uses` line sets two folder names off with whitespace.
    let AllowKind::FolderUse {
        from,
        to,
    } = &entry.kind
    else {
        return Vec::new();
    };
    // What: the two names as the reader read them, whitespace included.
    // Why: the whitespace at either end is the character the line kept, and its place says which one to remove.
    let from_text: String = from.display().to_string();
    let to_text: String = to.display().to_string();
    // What: the part of each name a reader sees, which is the folder the line was trying to name,
    // with every character a reader cannot see spelled.
    // Why: the sentence names that folder so its reader knows which of two identical spaces the phrase is about,
    // and the sentence that follows it says the same name holds that character, which a raw name would print as nothing.
    let from_name: String = spelled_unreadable(from_text.trim());
    let to_name: String = spelled_unreadable(to_text.trim());
    // What: the run of whitespace at each place a separator belongs, and the phrase that names it.
    // Why: a line can keep a run on each side of the arrow, and each run needs its own edit.
    let mut kept: Vec<String> = Vec::<String>::new();
    for (run, place) in [
        (
            leading_whitespace(from_text.as_str()),
            format!("after the word `uses`, before `{from_name}`"),
        ),
        (
            trailing_whitespace(from_text.as_str()),
            format!("after `{from_name}`, before `->`"),
        ),
        (
            leading_whitespace(to_text.as_str()),
            format!("after `->`, before `{to_name}`"),
        ),
    ] {
        if let Some(phrase) = kept_run(run, place.as_str()) {
            kept.push(phrase);
        }
    }
    return kept;
}

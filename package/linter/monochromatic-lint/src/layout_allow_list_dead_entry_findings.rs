//! What:
//!  The findings for the entries of a list that tolerated nothing.
//! Why:
//!  A dead line is the sign the list has not shrunk after the work that made it dead,
//!  and the run must say so on the line itself.
//!  A `uses` or `file-uses` line that names a folder no source folder of the package is called
//!  says which folder it read and that no source folder has that name:
//!  that is what a hand-aligned or mistyped line looks like,
//!  and it is the only thing that tells its reader to re-space the line rather than delete it.
//!  The sentence speaks of source folders rather than of folders,
//!  because the set it is judged against is the module tree's:
//!  a folder on disk that holds no module file (a `docs` folder holding a `README.md`) is no source folder,
//!  and telling its reader that the package holds no such folder would be false.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function deadEntryFindings(list: AllowList, used: Set<number>, folders: Set<Path>, base: Path): LayoutFinding[];
//! ```

/// Import the reading of a line one edit would leave,
///  which a dead line quotes as the answer a repair gives,
///  and the shared slot and line-sharing checks beside it.
use crate::layout_allow_list_dead_entry_edits::{
    DeadEdit,
    Reading,
    no_reading,
    other_lines_with_the_same_edit,
    reading_stands_alone,
    what_the_line_would_read_as,
};
/// Import the sentences a dead line earns,
///  each of which the finding writes.
use crate::layout_allow_list_dead_entry_messages::{
    file_name_advice,
    file_names_the_rule_prints,
    lines_listed,
    take_out_what_a_reader_cannot_see,
    the_characters_a_dead_line_kept,
    unseen_characters_the_file_name_edit_changes,
};
/// Import the list and the entry shapes it holds,
///  the finding shape,
///  the spelling of the names in it,
///  the characters a reader cannot see,
///  and the reading that removes the `.` segments and the folders a `..` reads back over.
use crate::{
    layout_allow_entries::PackageFolder,
    layout_allow_list::{
        AllowKind,
        AllowList,
    },
    layout_finding::{
        LayoutFinding,
        characters_beside_the_first,
        first_unseen_character,
        key_path,
        shown,
        spelled_unreadable,
        the_characters_named,
        unseen_character_count,
        unseen_character_phrase,
    },
};
/// Import the map that counts the lines one edit gives,
/// ordered collections and native paths.
use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  The findings for the entries that tolerated nothing.
/// Why:
///  A dead line is the sign the list has not shrunk after the work that made it dead,
///  and the run must say so on the line itself.
///  A `uses` or `file-uses` line that names a folder no source folder of the package is called
///  says which folder it read and that no source folder has that name:
///  that is what a hand-aligned or mistyped line looks like,
///  and it is the only thing that tells its reader to re-space the line rather than delete it.
///  The sentence speaks of source folders rather than of folders,
///  because the set it is judged against is the module tree's:
///  a folder on disk that holds no module file (a `docs` folder holding a `README.md`) is no source folder,
///  and telling its reader that the package holds no such folder would be false.
///  Every dead key line's edit is read once,
///  before any message is written,
///  because the sentence about the edit and the check that no other dead line's edit gives the same line are one reading:
///  reading it once per line per question cost the square of the list's length,
///  and a scan of the list for a repeated line cost the same square again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deadEntryFindings(list: AllowList, used: Set<number>, folders: Set<Path>, moduleFiles: Set<Path>, base: Path): LayoutFinding[];
/// ```
pub fn dead_entry_findings(
    list: &AllowList,
    used: &BTreeSet<usize>,
    folders: &BTreeSet<PathBuf>,
    module_files: &BTreeSet<PathBuf>,
    base: &Path,
) -> Vec<LayoutFinding> {
    // What: the folders of the package in the spelling a list line writes them.
    // Why: an entry names its folder that way, so the two spellings must meet before a name can be called absent.
    let mut known: BTreeSet<PathBuf> = BTreeSet::<PathBuf>::new();
    for folder in folders {
        known.insert(PathBuf::from(key_path(folder, base)));
    }
    // What: the package folder the lines are read against, listed at most once however many lines ask about its names.
    // Why: a dead key line's edited text is read as any line is, and one such text asks how long the longest name the folder holds is.
    let package: PackageFolder<'_> = PackageFolder::at(base);
    // What: what each dead key line's own edit would leave, one entry per line of the list.
    // Why: the message pass and the collision check both read it, and reading it twice per line is work the square of the list does not need.
    let mut readings: Vec<Option<Reading>> = Vec::<Option<Reading>>::new();
    readings.resize_with(list.entries().len(), no_reading);
    // What: the dead key lines whose own edit gives each line, one list per line the edits give.
    // Why: a list refuses two lines that hold one thing, so two edits that give one line cannot both be written,
    // and a sentence that names the edit of one such line has to say which others give the same line.
    let mut edits: BTreeMap<String, Vec<usize>> = BTreeMap::<String, Vec<usize>>::new();
    for (index, entry) in list.entries().iter().enumerate() {
        // What: only a line no finding used, of the shape that is one finding's key, has an edit a sentence can describe.
        // Why: a `uses` or `file-uses` line that tolerated nothing names a use that is gone, which is no edit of its text.
        if used.contains(&index) || !matches!(entry.kind, AllowKind::Key(_)) {
            continue;
        }
        // What: the text this line's edit leaves, by the removal of each such character first and by a space in its place second.
        // Why: the sentence names the edit a person would make first, and a mark where a separator belongs reads only once a space stands there.
        let edit: Option<Reading> = match what_the_line_would_read_as(
            entry.text.as_str(),
            false,
            &package,
            list,
            index,
        ) {
            Some(reading) => Some(reading),
            None => what_the_line_would_read_as(entry.text.as_str(), true, &package, list, index),
        };
        let Some(reading) = edit else {
            continue;
        };
        if let Some(identity) = &reading.identity {
            edits.entry(identity.clone()).or_default().push(index);
        }
        readings[index] = Some(reading);
    }
    let mut findings: Vec<LayoutFinding> = Vec::<LayoutFinding>::new();
    for (index, entry) in list.entries().iter().enumerate() {
        if used.contains(&index) {
            continue;
        }
        // What: the folders this entry names that no folder of the package is called.
        // Why: a name that is not there is a misspelling or a hand-aligned line, and naming it is what tells its reader apart from a use that is simply gone.
        let mut absent: Vec<String> = Vec::<String>::new();
        match &entry.kind {
            AllowKind::FolderUse {
                from,
                to,
            } => {
                for path in [from, to] {
                    if known.contains(path) {
                        continue;
                    }
                    // What: the folder as the message spells it, with every character a reader cannot see written out.
                    // Why: a tab or a no-break space beside a name is invisible, so `src/a` would be shown for a folder the package does hold.
                    absent.push(format!(
                        "`{}`",
                        spelled_unreadable(path.display().to_string().as_str())
                    ));
                }
            }
            AllowKind::FileUse {
                folder,
                ..
            } => {
                if !known.contains(folder) {
                    absent.push(format!(
                        "`{}`",
                        spelled_unreadable(folder.display().to_string().as_str())
                    ));
                }
            }
            AllowKind::Key(_) => {}
        }
        let (message, help): (String, String) = if absent.is_empty() {
            // What: the line as the message quotes it, with every character a reader cannot see spelled.
            // Why: a byte order mark or a zero-width space prints as nothing, so the quoted line would look like a line that reads.
            let spelled_text: String = spelled_unreadable(entry.text.as_str());
            // What: this line's own reading, while no other dead line's edit gives the same line.
            // Why: a text another line's edit also gives is refused as the repeat it is once both are written, so the sentence may not promise the line reads.
            let reading: Option<&Reading> = match readings[index].as_ref() {
                Some(one) if reading_stands_alone(one, &edits) => Some(one),
                _ => None,
            };
            // What: the character the edit would be about, what the edit changes, and its place among the entry's characters.
            // Why: taking a character out is the edit only where the edited name is one the tree does not hold,
            // and a line that spells a real module file's own name is dead for another reason.
            let edit: Option<(DeadEdit, char, usize)> = if reading.is_some() {
                match first_unseen_character(entry.text.as_str()) {
                    Some((letter, position)) => Some((DeadEdit::Key, letter, position)),
                    None => None,
                }
            } else {
                match file_name_advice(entry, module_files, base) {
                    Some((letter, position)) => Some((DeadEdit::FileName, letter, position)),
                    None => None,
                }
            };
            if let Some((what, letter, position)) = edit {
                // What: the plain name of that character, or one that still names it by its code point.
                // Why: two of them read the same to a person, and the edits differ.
                let name: String = unseen_character_phrase(letter);
                // What: where that character stands in the line, counted in characters from the line's first one.
                // Why: the entry the reader keeps starts past the indent, and the quote shows the character spelled.
                let place: usize = entry.column + position - 1;
                // What: every character of the line the edit this sentence names takes out, and how many names it changes.
                // Why: a key's edit takes out every such character of the line,
                // and a file name's takes out those of the file names the advice changes and of no other name:
                // a character of a real folder's name is part of that folder's name, and a character of a real module's own name is part of the name the rule prints.
                let (unseen, names): (usize, usize) = match what {
                    DeadEdit::Key => (unseen_character_count(entry.text.as_str()), 0),
                    DeadEdit::FileName => {
                        unseen_characters_the_file_name_edit_changes(entry, module_files, base)
                    }
                };
                // What: the characters this line holds beside the one the sentence names, when it holds more than one.
                // Why: a reader told of one character where two stand looks for one and leaves the other, and the next run names it again.
                let more: String = characters_beside_the_first(unseen);
                // What: what the line was read as before its edit, the sentence about what the edit leaves, and the help that says how to make it.
                // Why: a key line was read as a key, and a file-use line as its shape with the name the character made,
                // and the two edits differ because one removes a separator's stand-in and the other a name's extra character.
                let (read_as, sentence, edit_sentence, help): (&str, &str, String, String) =
                    match what {
                        DeadEdit::Key => {
                            // What: this line's own reading sentence, or no sentence when it has no reading.
                            // Why: a key line was read as a key, and a reading without one prints no sentence.
                            let sentence: &str = match reading {
                                Some(one) => one.sentence.as_str(),
                                None => "",
                            };
                            (
                                "the reader took it as part of the word beside it and the line was read as one finding's key; no finding of the rule prints that key, so the entry tolerates nothing any more.",
                                sentence,
                                take_out_what_a_reader_cannot_see(unseen),
                                take_out_what_a_reader_cannot_see(unseen),
                            )
                        },
                        DeadEdit::FileName => (
                            "a file name is read exactly as the line writes it, and no module of this folder is called the name it holds, so the entry tolerates nothing any more.",
                            "",
                            format!(
                                "Take {} out of the line, then write the {} the rule prints; the entry is live again only if the use still exists.",
                                the_characters_named(unseen),
                                file_names_the_rule_prints(names)
                            ),
                            format!(
                                "Take {} out of the line, then write the {} the rule prints: a character a reader cannot see makes a file name of its own.",
                                the_characters_named(unseen),
                                file_names_the_rule_prints(names)
                            ),
                        ),
                    };
                // What: the space and the sentence about the reading, which a file name's edit does not have.
                // Why: a sentence run into the one before it is no sentence: `any more.With` is what a missing space prints.
                let what_the_edit_leaves: String = if sentence.is_empty() {
                    String::new()
                } else {
                    format!(" {sentence}")
                };
                (
                    format!(
                        "The allow-list entry `{spelled_text}` in {} holds {name} at character {place} of the line, where a reader cannot see it{more}: {read_as}{what_the_edit_leaves} {edit_sentence}",
                        shown(list.source(), base)
                    ),
                    help,
                )
            } else {
                // What: the character a line that needs no edit still holds, with its place and how many stand beside it.
                // Why: the quote spells it, and a reader who cannot see it still has to find which character the spelling stands for.
                let note: String = match first_unseen_character(entry.text.as_str()) {
                    Some((letter, position)) => format!(
                        " The line also holds {} at character {} of the line, where a reader cannot see it{}.",
                        unseen_character_phrase(letter),
                        entry.column + position - 1,
                        characters_beside_the_first(unseen_character_count(entry.text.as_str()))
                    ),
                    None => String::new(),
                };
                // What: the other dead key lines whose own edit gives the same line as this one's, and the edit they share.
                // Why: following each line's own edit is refused as a repeat, so the sentence has to say that one of them may be kept
                // and that the edit is made there; deleting every one of them leaves none, and the next run says nothing of the one that could have stayed.
                let others: Vec<usize> = other_lines_with_the_same_edit(&readings, &edits, index);
                let shared: String = if others.is_empty() {
                    String::new()
                } else {
                    match readings[index].as_ref() {
                        Some(shared_reading) => {
                            // What: the source line numbers of those other dead lines, in edit order.
                            // Why: the sentence names them so a reader can find the line to keep.
                            let mut listed: Vec<usize> = Vec::<usize>::new();
                            for other in &others {
                                listed.push(list.entries()[*other].line);
                            }
                            format!(
                                " The line's own edit, {}, gives the same line as {}: making that edit on one of them and deleting the rest keeps one of them.",
                                shared_reading.edit,
                                lines_listed(&listed)
                            )
                        }
                        None => String::new(),
                    }
                };
                (
                    format!(
                        "The allow-list entry `{spelled_text}` in {} tolerates nothing any more. Delete the line so the list keeps shrinking.{note}{shared}",
                        shown(list.source(), base)
                    ),
                    String::from(
                        "Delete this line. The list holds today's findings only, and a line that matches none of them must not wait for a later round.",
                    ),
                )
            }
        } else {
            // What: the word that makes the sentence agree with how many folders are absent.
            // Why: most dead lines name one absent folder, and only a line never read names two.
            let names: &str = if absent.len() == 1 {
                "the folder"
            } else {
                "the folders"
            };
            // What: each whitespace character the line read as part of a name, with where it stands.
            // Why: the line already reads as the shape it spells, so its reader has to know which of two characters to remove.
            let kept: Vec<String> = the_characters_a_dead_line_kept(entry);
            // What: the line as the message quotes it, with every character a reader cannot see spelled.
            // Why: a name holding a zero-width space prints as a name the package does hold, and the reader would look for it in vain.
            let spelled_text: String = spelled_unreadable(entry.text.as_str());
            // What: the sentence about the one edit, which names the character kept and the one taken off.
            // Why: a reader told only that a doubled space is part of a name has to work out which of the two to delete.
            let mut help: String = if kept.is_empty() {
                String::from(
                    "Write the folder name the rule prints, or delete the line if the use is gone: a doubled space, or a tab beside a name, is read as part of that name.",
                )
            } else {
                format!(
                    "Write the folder name the rule prints, or delete the line if the use is gone. One whitespace character sets each word off: the reader took the character nearest the word `uses` or the arrow as the separator and read every character beside the name as part of it. It kept {}; remove every character listed there and leave the one nearest the word or the arrow in place.",
                    kept.join(", and ")
                )
            };
            if let Some((letter, position)) = first_unseen_character(entry.text.as_str()) {
                // What: the plain name of that character, or one that still names it by its code point.
                // Why: the name above is spelled, and its reader still has to find the character inside it.
                let name: String = unseen_character_phrase(letter);
                let place: usize = entry.column + position - 1;
                // What: how many such characters the line holds, and the clause that says so.
                // Why: a help that named the first left the second for the next run to name.
                let count: usize = unseen_character_count(entry.text.as_str());
                let more: String = characters_beside_the_first(count);
                // What: the edit, in the words that agree with how many characters it changes.
                // Why: "take that character out" about two of them leaves one behind.
                let edit: &str = if count == 1 {
                    "take that character out"
                } else {
                    "take each of them out"
                };
                help.push_str(
                    format!(
                        " The name above also holds {name} at character {place} of the line, where a reader cannot see it{more}: {edit}."
                    )
                    .as_str(),
                );
            }
            (
                format!(
                    "The allow-list entry `{spelled_text}` in {} names {} {}. No source folder of this package has that name, so the entry tolerates nothing any more. Check the line's spelling and the spacing between its words.",
                    shown(list.source(), base),
                    names,
                    absent.join(" and ")
                ),
                help,
            )
        };
        findings.push(LayoutFinding {
            file: list.source().to_path_buf(),
            line: entry.line,
            message,
            help: Some(help),
            key: String::new(),
        });
    }
    return findings;
}

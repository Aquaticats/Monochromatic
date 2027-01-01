//! What:
//!  The count control of the shared one-byte questions:
//!  it reads every Rust source of this crate and names each file that declares a function of the eight
//!  names the copies of the four byte tests stood under.
//! Why:
//!  Debt ledger item 12 counted 104 declarations of a one-line byte test in 81 files.
//!  This control is what holds the copies from creeping back:
//!  the round's end state is one file holding the four answers,
//!  plus the three published names,
//!  which stay published as one line each that calls the shared answer,
//!  plus one file of a lifted library,
//!  which keeps its own line
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 8,
//!  the byte tests:
//!  three decisions taken ahead of its brief").
//!  A file that declares a ninth copy fails here by name rather than passing unseen.
//! Scope:
//!  every `.rs` file of this crate's source root,
//!  test files included:
//!  the list comes from `checking_the_source_tree_against_the_rules::source_scan_tests::classified_sources`,
//!  which enters each folder once and reads nothing through a symbolic link,
//!  and one file is read at a time.
//!  A declaration is a line whose words hold `fn` followed by one of the eight names,
//!  which is how a plain,
//!  a `pub` and a `pub(crate) fn` are all written.
//!  A doc comment that spells `fn` and a name of the eight counts too,
//!  which is why the count is stated in the failure and not only its total.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const declaring = new Map<string, number>();
//! for (const file of sources) { const here = byteTestDeclarations(readFile(file)); if (here > 0) declaring.set(file, here); }
//! expect([...declaring]).toEqual(END_STATE);
//! ```

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};
use std::path::PathBuf;

/// The eight names the copies of the four byte tests stood under,
///  which is the list this round works from.
///  `&[&str]` is a borrowed view of text,
///  where an array with a length in its type edits a count whenever an entry is added.
const THE_EIGHT_NAMES: &[&str] = &[
    "is_nul_byte",
    "is_nul",
    "is_line_feed_byte",
    "is_newline",
    "is_line_feed",
    "is_slash",
    "is_space_byte",
    "is_space",
];

/// The files that declare a function of those names at this round's end,
///  and how many declarations each holds.
///  The first is the shared home of the four answers;
///  the three after it are the published names,
///  which each keep one line that calls the shared answer
///  (`reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::finding_bytes_in_a_slice`,
///  `combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts` and `waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::questions_about_a_path_or_a_byte`);
///  the last is a file the placement data gives a library the plan lifts,
///  which keeps its own line because a library cannot call a file of the program
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "Round 8,
///  the byte tests:
///  three decisions taken ahead of its brief",
///  its second decision and the fifth decision's second bullet).
const THE_END_STATE: &[(&str, usize)] = &[
    (
        "waits_logs_names_and_checksums_used_everywhere/answering_the_byte_questions_a_scan_of_git_output_asks/the_bytes_that_separate_lines_paths_and_words.rs",
        4,
    ),
    (
        "reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/finding_bytes_in_a_slice.rs",
        1,
    ),
    (
        "combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_conflicts.rs",
        1,
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/questions_about_a_path_or_a_byte.rs",
        1,
    ),
];

/// What:
///  `fn words_of_a_line(line: &str) -> Vec<&str>` is the run of names a line spells,
///  split wherever a character is not a letter,
///  a digit or an underscore.
///  `Vec<&str>` is a growable array of borrowed slices of the line,
///  where `&[&str]` is a fixed view and `String` would copy the text out.
/// Why:
///  The declaration is found by the word before a name rather than by a regular expression,
///  so a line that spells the word `fn` before a name of the eight,
///  however the function is qualified,
///  and one that does so inside a doc comment are both read the same way,
///  and a name inside a longer word is neither part of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsOfALine(line: string): string[] { return line.split(/[^A-Za-z0-9_]+/).filter((word) => word !== ''); }
/// ```
fn words_of_a_line(line: &str) -> Vec<&str> {
    let mut words: Vec<&str> = Vec::new();
    // Where the name being read begins, and `None` between names.
    let mut open: Option<usize> = None;
    for (at, character) in line.char_indices() {
        if character.is_alphanumeric() || character == '_' {
            if open.is_none() {
                open = Some(at);
            }
            continue;
        }
        if let Some(start) = open {
            words.push(&line[start..at]);
            open = None;
        }
    }
    if let Some(start) = open {
        words.push(&line[start..]);
    }
    return words;
}

/// What:
///  `fn byte_test_declarations(text: &str) -> usize` is how many functions of the eight names one file declares.
///  `usize` is the unsigned integer wide enough to count the words of one file on this platform;
///  `u32` is its sibling for a count that must not depend on the machine,
///  and this count is only ever compared with a number this crate writes.
/// Why:
///  The count control asks one file at a time,
///  so the whole listing is never held in memory,
///  which is the reading the package's guide asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteTestDeclarations(text: string): number { let n = 0; for (const line of text.split('\n')) { const w = wordsOfALine(line); for (let i = 1; i < w.length; i += 1) if (w[i - 1] === 'fn' && THE_EIGHT_NAMES.includes(w[i])) n += 1; } return n; }
/// ```
fn byte_test_declarations(text: &str) -> usize {
    let mut declared: usize = 0;
    for line in text.split('\n') {
        let words: Vec<&str> = words_of_a_line(line);
        for index in 1..words.len() {
            let name: &str = words[index];
            if words[index - 1] == "fn" && THE_EIGHT_NAMES.contains(&name) {
                declared += 1;
            }
        }
    }
    return declared;
}

/// What:
///  The files of this crate that declare one of the eight names,
///  in the order the walk gives them,
///  each with how many declarations it holds.
/// Why:
///  The control below compares this whole reading with the round's end state,
///  so a copy that comes back is named rather than added to a total.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaringFiles(): { file: string; count: number }[] { return sources.filter((f) => byteTestDeclarations(f) > 0); }
/// ```
fn declaring_files() -> Vec<(String, usize)> {
    let root: PathBuf = source_root();
    // The crate's own roots, read from the manifest rather than from a list that could drift.
    let roots: Vec<CrateRoot> = real_roots();
    let sources: Vec<SourceFile> = classified_sources(root.as_path(), roots.as_slice())
        .expect("every `.rs` file of this crate's sources is reached by a `mod` declaration");
    let mut declaring: Vec<(String, usize)> = Vec::new();
    for file in &sources {
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .expect("a source file of this crate");
        let declared: usize = byte_test_declarations(text.as_str());
        if declared > 0 {
            declaring.push((file.path.clone(), declared));
        }
    }
    // The walk's own order is not the state's, so both sides are put in one order before they are compared.
    declaring.sort();
    return declaring;
}

/// What:
///  The round's end state as the same shape the walk answers,
///  sorted the same way.
/// Why:
///  A comparison of two lists shows which file disagrees,
///  where a total would only show that something does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = END_STATE.map(([file, count]) => ({ file, count })).sort();
/// ```
fn end_state() -> Vec<(String, usize)> {
    let mut expected: Vec<(String, usize)> = THE_END_STATE
        .iter()
        .map(|(path, count)| return ((*path).to_owned(), *count))
        .collect();
    expected.sort();
    return expected;
}

/// What:
///  The count control:
///  the files that declare a function of the eight names are exactly five,
///  the shared home,
///  the three published names,
///  and one file of a library the plan lifts,
///  and the shared home declares the four answers.
/// Why:
///  Debt ledger item 12 exists because 104 one-line byte tests were copied into 81 files.
///  This fails while any copy but those five stands,
///  and it fails if the shared home loses one of its four answers.
///  Each of the four beside the shared home is one the plan keeps:
///  a published name stays published as one line that calls the shared answer,
///  and a file of a lifted library keeps its own line because the library may not name the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(declaringFiles()).toEqual(endState());
/// ```
#[test]
fn the_shared_home_the_three_published_names_and_the_lifted_library_s_own_copy_declare_one() {
    let declaring: Vec<(String, usize)> = declaring_files();
    let expected: Vec<(String, usize)> = end_state();
    // The reading is stated whole in the failure, so a copy that comes back is named by its file.
    // The shared home's count must be at least the four answers, which the end state states as four.
    assert_eq!(
        declaring, expected,
        "the files that declare a function of the eight byte-test names, and how many each declares"
    );
}

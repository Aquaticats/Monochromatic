//! What:
//!  The guard that this folder's top doc lists its files in dependency order,
//!  every listed file using only files the list names before it,
//!  and the control that the folder's door lists the file the relay moved into.
//! Why:
//!  `AGENTS.md` rule `LYF` decides it:
//!  files inside one folder never use each other in a loop,
//!  and the folder's top doc lists them in dependency order.
//!  The relay's code left the index for a file of its own,
//!  so the list has to name that file after the files it uses,
//!  and a green reading of the list is what says the move kept the order.
//! Gotcha:
//!  The reading follows every `name::` a code line writes for a sibling module,
//!  and no name a macro expands to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(theOrderFindings()).toEqual([])
//! ```

use crate::source_guard::source_scan_tests::source_text;

/// What:
/// The folder whose top doc is read,
/// as a path under `src`.
/// Why:
///  the index and every file it lists are read by this one name,
/// so a moved folder changes one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_FOLDER = 'invocation/typed_network_command_relay';
/// ```
const THIS_FOLDER: &str = "invocation/typed_network_command_relay";

/// What:
/// The file the relay's own lines moved into.
/// Why:
///  the control is red until the top doc lists it,
/// which is the arrangement this round builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RELAY_FILE = 'the_relay_for_a_typed_network_command.rs';
/// ```
const THE_RELAY_FILE: &str = "the_relay_for_a_typed_network_command.rs";

/// What:
/// The package that a listed file's name ends with.
const RUST_FILE_ENDING: &str = ".rs";

/// What:
/// The two characters a top doc's list entry writes its file's name between.
const A_BACKTICK: char = '`';

/// What:
/// The two characters a top doc's list entry opens with.
const A_LIST_ENTRY_OPENS: &str = "//! - ";

/// What:
/// The two characters a comment line opens with,
/// which no use of a sibling is read from.
const A_COMMENT_OPENS: &str = "//";

/// What:
/// The two characters a module path separates its segments with.
const A_MODULE_SEPARATOR: &str = "::";

/// What:
///  Every file the top doc of this folder's index lists,
///  in the order the list gives them.
/// Why:
///  The list is the folder's own statement of its order,
///  so the answer is read from it and nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedFiles(index: string): string[]
/// ```
fn listed_files(index: &str) -> Vec<String> {
    // What: `files` is the answer, in list order.
    let mut files: Vec<String> = Vec::new();
    for line in index.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.starts_with(A_LIST_ENTRY_OPENS) {
            continue;
        }
        // What: `opening` is where the entry's first backtick stands.
        let Some(opening) = trimmed.find(A_BACKTICK) else {
            continue;
        };
        let rest: &str = &trimmed[(opening + A_BACKTICK.len_utf8())..];
        // What: `closing` is where the entry's second backtick stands.
        let Some(closing) = rest.find(A_BACKTICK) else {
            continue;
        };
        let name: &str = &rest[..closing];
        if name.ends_with(RUST_FILE_ENDING) {
            files.push(String::from(name));
        }
    }
    return files;
}

/// What:
///  Every sibling module a file's own code names,
///  found by `<sibling>::` on a code line.
/// Why:
///  A file may use only files the list names before it,
///  and the sibling's name is how its use is written,
///  in a `use` line,
///  in a `super::` path or in a full path inside a body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function siblingsNamedIn(text: string, siblings: string[]): string[]
/// ```
fn siblings_named_in(
    text: &str,
    siblings: &[String],
) -> Vec<String> {
    // What: `named` is the answer, each sibling once, in the order its first use is read.
    let mut named: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with(A_COMMENT_OPENS) {
            continue;
        }
        for sibling in siblings {
            let use_here: String = format!("{sibling}{A_MODULE_SEPARATOR}");
            if trimmed.contains(use_here.as_str()) && !named.contains(sibling) {
                named.push(sibling.clone());
            }
        }
    }
    return named;
}

/// What:
///  One finding for each file that uses a sibling the top doc lists after it.
/// Why:
///  A finding names the file the use stands in,
///  the sibling,
///  and the list's own answer,
///  so a reader moves the entry or changes the use without opening the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function the_order_findings(files: string[]): string[]
/// ```
fn the_order_findings(files: &[String]) -> Vec<String> {
    // What: `findings` is the answer, one sentence per use that runs backwards.
    let mut findings: Vec<String> = Vec::new();
    for (position, file) in files.iter().enumerate() {
        // What: `text` is the file's own source, read one file at a time.
        let text: String = source_text(format!("{THIS_FOLDER}/{file}").as_str());
        for sibling in siblings_named_in(text.as_str(), files) {
            if sibling == *file {
                continue;
            }
            // What: `where_the_sibling_is` is the list's position for the sibling, or nothing when no entry names it.
            let where_the_sibling_is: Option<usize> = files
                .iter()
                .position(|candidate| return candidate == &sibling);
            if where_the_sibling_is
                .is_some_and(|sibling_position| return sibling_position < position)
            {
                continue;
            }
            findings.push(format!(
                "{file} uses {sibling}, which the top doc of {THIS_FOLDER}/mod.rs does not list before it"
            ));
        }
    }
    return findings;
}

/// This folder's top doc lists every file of the folder in dependency order.
#[test]
fn this_folder_s_top_doc_lists_its_files_in_dependency_order() {
    // What: `index` is the folder's door, whose top doc holds the list.
    let index: String = source_text(format!("{THIS_FOLDER}/mod.rs").as_str());
    let files: Vec<String> = listed_files(index.as_str());
    assert!(
        !files.is_empty(),
        "the top doc of {THIS_FOLDER}/mod.rs lists no file"
    );
    let findings: Vec<String> = the_order_findings(files.as_slice());
    assert!(
        findings.is_empty(),
        "the folder's files use each other against the order its top doc gives:
{}",
        findings.join("\n")
    );
}

/// The top doc names the file the relay moved into,
/// after the files that file uses.
#[test]
fn the_top_doc_lists_the_relay_s_own_file() {
    let index: String = source_text(format!("{THIS_FOLDER}/mod.rs").as_str());
    let files: Vec<String> = listed_files(index.as_str());
    assert!(
        files.iter().any(|file| return file == THE_RELAY_FILE),
        "the top doc of {THIS_FOLDER}/mod.rs does not list {THE_RELAY_FILE}"
    );
}

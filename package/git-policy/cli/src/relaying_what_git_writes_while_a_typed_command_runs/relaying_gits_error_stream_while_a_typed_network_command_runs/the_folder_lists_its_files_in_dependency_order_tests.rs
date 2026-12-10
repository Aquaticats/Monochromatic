//! What:
//!  The guard that this folder's top doc lists its files in dependency order,
//!  every listed file using only files the list names before it,
//!  the controls that run the same reading over fixture folders of the thread's own
//!  (one listed against its uses and one listed in dependency order),
//!  and the control that the folder's door lists the file the relay moved into.
//! Why:
//!  `AGENTS.md` rule `LYF` decides it:
//!  files inside one folder never use each other in a loop,
//!  and the folder's top doc lists them in dependency order.
//!  The relay's code left the index for a file of its own,
//!  so the list has to name that file after the files it uses,
//!  and a green reading of the list is what says the move kept the order.
//!  A guard nothing makes red is read by every later round as evidence,
//!  so the two fixtures say the reading refuses a list that runs against its uses.
//! Gotcha:
//!  The reading follows every `<stem>::` a code line writes for a sibling module,
//!  in a `use` line,
//!  in a `super::` path,
//!  or in a full path inside a body,
//!  and no name a macro expands to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(theOrderFindings()).toEqual([])
//! ```

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    source_root,
    source_text,
    write_tree,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The folder whose top doc is read,
/// as a path under `src`.
/// Why:
///  the index and every file it lists are read by this one name,
/// so a moved folder changes one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_FOLDER = 'relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs';
/// ```
const THIS_FOLDER: &str = "relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs";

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
/// The name the index of a folder has,
/// which a folder's top doc stands in.
const THE_INDEX_NAME: &str = "mod.rs";

/// What:
///  The stem of a listed file's name:
///  its name with the `.rs` ending taken off.
/// Why:
///  A use of a sibling writes the module's stem and then `::`,
///  never the file's own name,
///  so the stem is the text the reading looks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stemOf = (name: string): string => name.endsWith('.rs') ? name.slice(0, -3) : name;
/// ```
fn stem_of(name: &str) -> &str {
    // What: `without_the_ending` is the name without its `.rs`, or nothing when it does not end with one.
    let without_the_ending: Option<&str> = name.strip_suffix(RUST_FILE_ENDING);
    // What: `unwrap_or` takes the stripped name, and the whole name when no ending was taken off.
    return without_the_ending.unwrap_or(name);
}

/// What:
/// Each fixture file that names a sibling,
/// with the sibling it names.
/// Why:
///  One pair for each of the three forms a use of a sibling is written in,
///  so the control says the reading sees every form,
///  and the count of pairs is the count of findings it expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIXTURES_USES: [string, string][] = [
///   ['uses_a_super_path', 'named_by_a_super_path'],
///   ['uses_a_full_path', 'named_by_a_full_path'],
///   ['uses_a_bare_name_after_a_use', 'named_by_a_use_declaration'],
/// ];
/// ```
const THE_FIXTURE_S_USES: &[(&str, &str)] = &[
    ("uses_a_super_path", "named_by_a_super_path"),
    ("uses_a_full_path", "named_by_a_full_path"),
    ("uses_a_bare_name_after_a_use", "named_by_a_use_declaration"),
];

/// What:
/// The text of every file both fixture folders hold:
/// one file that names a sibling and the file it names,
/// for each of the three forms.
/// Why:
///  The reading is over files,
///  so a control writes the files such a folder could hold;
///  every line is quoted,
///  so no scan of this crate reads a declaration here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FIXTURE_S_FILES: [string, string][] = [
///   ['uses_a_super_path.rs', 'use super::named_by_a_super_path::One;'],
///   ['named_by_a_super_path.rs', 'pub struct One;'],
///   ['uses_a_full_path.rs', 'use crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::named_by_a_full_path::Two;'],
///   ['named_by_a_full_path.rs', 'pub struct Two;'],
///   ['uses_a_bare_name_after_a_use.rs', 'use super::named_by_a_use_declaration; ...'],
///   ['named_by_a_use_declaration.rs', 'pub struct Three;'],
/// ];
/// ```
const A_FIXTURE_S_FILES: &[(&str, &str)] = &[
    (
        "uses_a_super_path.rs",
        "use super::named_by_a_super_path::One;\n",
    ),
    ("named_by_a_super_path.rs", "pub struct One;\n"),
    (
        "uses_a_full_path.rs",
        "use crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::named_by_a_full_path::Two;\n",
    ),
    ("named_by_a_full_path.rs", "pub struct Two;\n"),
    (
        "uses_a_bare_name_after_a_use.rs",
        "use super::named_by_a_use_declaration;\n\npub fn three() -> named_by_a_use_declaration::Three {\n    return named_by_a_use_declaration::Three;\n}\n",
    ),
    ("named_by_a_use_declaration.rs", "pub struct Three;\n"),
];

/// What:
/// The lines of a fixture index whose top doc lists each file that names a sibling
/// before the file it names.
/// Why:
///  A list in this order is what the reading must refuse,
///  and the same files in the other order are what it must accept,
///  so the two fixtures differ in the list alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FIXTURE_INDEX_AGAINST_ITS_USES: string[] = [
///   '//! A fixture folder`s index.',
///   '//! - `uses_a_super_path.rs`:',
///   ...
/// ];
/// ```
const A_FIXTURE_INDEX_AGAINST_ITS_USES: &[&str] = &[
    "//! A fixture folder's index.",
    "//!",
    "//! Files in this folder,",
    "//! each using only files listed before it:",
    "//!",
    "//! - `uses_a_super_path.rs`:",
    "//! - `named_by_a_super_path.rs`:",
    "//! - `uses_a_full_path.rs`:",
    "//! - `named_by_a_full_path.rs`:",
    "//! - `uses_a_bare_name_after_a_use.rs`:",
    "//! - `named_by_a_use_declaration.rs`:",
];

/// What:
/// The lines of the same fixture index with its list in the other order:
/// each file that names a sibling stands after the file it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FIXTURE_INDEX_IN_DEPENDENCY_ORDER: string[] = [
///   '//! A fixture folder`s index.',
///   '//! - `named_by_a_use_declaration.rs`:',
///   ...
/// ];
/// ```
const A_FIXTURE_INDEX_IN_DEPENDENCY_ORDER: &[&str] = &[
    "//! A fixture folder's index.",
    "//!",
    "//! Files in this folder,",
    "//! each using only files listed before it:",
    "//!",
    "//! - `named_by_a_use_declaration.rs`:",
    "//! - `uses_a_bare_name_after_a_use.rs`:",
    "//! - `named_by_a_full_path.rs`:",
    "//! - `uses_a_full_path.rs`:",
    "//! - `named_by_a_super_path.rs`:",
    "//! - `uses_a_super_path.rs`:",
];

/// What:
///  The text of a fixture index,
///  its lines joined with a newline after each.
/// Why:
///  The reading takes a file's whole text,
///  and a fixture's text is built from the lines a reader sees above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anIndexOf = (lines: string[]): string => lines.join('\n') + '\n';
/// ```
fn an_index_of(lines: &[&str]) -> String {
    return format!("{}\n", lines.join("\n"));
}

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
///  found by `<sibling>::` on a code line,
///  where each `sibling` is a module's stem.
/// Why:
///  A file may use only files the list names before it,
///  and the sibling's stem is how its use is written:
///  `super::<stem>::` in a `use` line or a path,
///  `crate::...::<stem>::` in a full path,
///  and a bare `<stem>::` after a `use super::<stem>;`,
///  each of which holds the stem and the two colons.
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
///  One finding for each file that uses a sibling the top doc lists after it,
///  read over the folder the caller names.
/// Why:
///  A finding names the file the use stands in,
///  the sibling,
///  and the list's own answer,
///  so a reader moves the entry or changes the use without opening the list.
///  The folder is the caller's and not a constant,
///  so a control runs this same reading over a fixture folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOrderFindings(folder: string, files: string[]): string[]
/// ```
fn the_order_findings(
    folder: &Path,
    files: &[String],
) -> Vec<String> {
    // What: `stems` is each listed file's stem, in the list's own order, which the reading looks for.
    let stems: Vec<String> = files
        .iter()
        .map(|name| return String::from(stem_of(name.as_str())))
        .collect();
    // What: `findings` is the answer, one sentence per use that runs backwards.
    let mut findings: Vec<String> = Vec::new();
    for (position, file) in files.iter().enumerate() {
        // What: `text` is the file's own source, read one file at a time.
        let text: String = read_the_file(folder, file.as_str());
        for sibling in siblings_named_in(text.as_str(), stems.as_slice()) {
            // What: a file's own stem is no use of a sibling, and the reading goes past it.
            if sibling == stem_of(file.as_str()) {
                continue;
            }
            // What: `where_the_sibling_is` is the list's position for the sibling, or nothing when no entry names it.
            let where_the_sibling_is: Option<usize> = stems
                .iter()
                .position(|candidate| return *candidate == sibling);
            if where_the_sibling_is
                .is_some_and(|sibling_position| return sibling_position < position)
            {
                continue;
            }
            // What: `listed_as` is the sibling's own entry in the list, which is its stem and the file ending.
            let listed_as: String = format!("{sibling}{RUST_FILE_ENDING}");
            findings.push(format!(
                "{file} uses {listed_as}, which the top doc of {}/{THE_INDEX_NAME} does not list before it",
                folder.display()
            ));
        }
    }
    return findings;
}

/// What:
///  The text of one file of the folder the reading is given,
///  read by that folder's own path.
/// Why:
///  A control runs the reading over a fixture folder outside `src`,
///  so the reading takes the folder it reads rather than a path under `src`,
///  and a file it cannot read stops the check with the file's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheFile(folder: string, name: string): string  // throws Error
/// ```
fn read_the_file(
    folder: &Path,
    name: &str,
) -> String {
    // What: `path` is the file's whole path, the folder's own joined with the file's name.
    let path: PathBuf = folder.join(name);
    // What: `read_to_string` reads the file as text, and `unwrap_or_else` stops the check with the file's name.
    return std::fs::read_to_string(path.as_path())
        .unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()));
}

/// This folder's top doc lists every file of the folder in dependency order.
#[test]
fn this_folder_s_top_doc_lists_its_files_in_dependency_order() {
    // What: `folder` is this folder's own path, which the reading reads every listed file under.
    let folder: PathBuf = source_root().join(THIS_FOLDER);
    // What: `index` is the folder's door, whose top doc holds the list.
    let index: String = source_text(format!("{THIS_FOLDER}/{THE_INDEX_NAME}").as_str());
    let files: Vec<String> = listed_files(index.as_str());
    assert!(
        !files.is_empty(),
        "the top doc of {THIS_FOLDER}/{THE_INDEX_NAME} lists no file"
    );
    let findings: Vec<String> = the_order_findings(folder.as_path(), files.as_slice());
    assert!(
        findings.is_empty(),
        "the folder's files use each other against the order its top doc gives:
{}",
        findings.join("\n")
    );
}

/// A fixture folder whose top doc lists a file before the one it uses is a finding,
/// in each of the three forms a use of a sibling is written in.
#[test]
fn a_fixture_folder_whose_top_doc_runs_against_its_uses_is_a_finding() {
    // What: `folder` is a fixture folder of this test's own, taken away with the thread's fixtures.
    let folder: PathBuf = fixture("a-folder-listed-against-its-uses");
    write_tree(folder.as_path(), A_FIXTURE_S_FILES);
    // What: `index` is the fixture index's own text, whose list the reading reads as it reads this folder's.
    let index: String = an_index_of(A_FIXTURE_INDEX_AGAINST_ITS_USES);
    write_tree(folder.as_path(), &[(THE_INDEX_NAME, index.as_str())]);
    let files: Vec<String> = listed_files(index.as_str());
    let findings: Vec<String> = the_order_findings(folder.as_path(), files.as_slice());
    assert_eq!(
        findings.len(),
        THE_FIXTURE_S_USES.len(),
        "one finding was expected for each use that runs against the list, and the reading gives:\n{}",
        findings.join("\n")
    );
    // What: `&(user, used)` takes each pair out of the slice by value, so both names are borrowed text.
    for &(user, used) in THE_FIXTURE_S_USES {
        // What: `expected` is the sentence the reading must give for the pair, the file and the sibling it names.
        let expected: String = format!("{user}{RUST_FILE_ENDING} uses {used}{RUST_FILE_ENDING}");
        assert!(
            findings
                .iter()
                .any(|finding| return finding.contains(expected.as_str())),
            "the reading must report `{expected}`, and it reads:\n{}",
            findings.join("\n")
        );
    }
}

/// The same fixture files are no finding when the list gives them in dependency order,
/// so the reading refuses the order and not the files.
#[test]
fn a_fixture_folder_listed_in_dependency_order_has_no_finding() {
    // What: `folder` is a second fixture folder, of a name of its own.
    let folder: PathBuf = fixture("a-folder-listed-in-dependency-order");
    write_tree(folder.as_path(), A_FIXTURE_S_FILES);
    // What: `index` is the second fixture's own text, the same files listed in the other order.
    let index: String = an_index_of(A_FIXTURE_INDEX_IN_DEPENDENCY_ORDER);
    write_tree(folder.as_path(), &[(THE_INDEX_NAME, index.as_str())]);
    let files: Vec<String> = listed_files(index.as_str());
    let findings: Vec<String> = the_order_findings(folder.as_path(), files.as_slice());
    assert!(
        findings.is_empty(),
        "a list in dependency order must answer nothing, and it reads:\n{}",
        findings.join("\n")
    );
}

/// The top doc names the file the relay moved into,
/// after the files that file uses.
#[test]
fn the_top_doc_lists_the_relay_s_own_file() {
    let index: String = source_text(format!("{THIS_FOLDER}/{THE_INDEX_NAME}").as_str());
    let files: Vec<String> = listed_files(index.as_str());
    assert!(
        files.iter().any(|file| return file == THE_RELAY_FILE),
        "the top doc of {THIS_FOLDER}/mod.rs does not list {THE_RELAY_FILE}"
    );
}

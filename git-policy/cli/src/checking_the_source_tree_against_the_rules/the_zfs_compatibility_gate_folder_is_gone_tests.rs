//! What:
//!  The crate root holds no source folder named `zfs_compatibility_gate`,
//!  and no line of the folder rule's allow list names that folder.
//! Why:
//!  Step 7 of the source-layout move renames one source folder at a time
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Where each folder goes"),
//!  and the round that renamed the gate's folder to `the_zfs_kernel_gate` also deleted five lines,
//!  each of them a `missing-link` line tolerating one folder that used the gate without a `uses/` link.
//!  The allow list may only shrink
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`),
//!  so the old name may not stand in either place again:
//!  a source folder of that name is one the crate root no longer declares,
//!  and a line naming it tolerates nothing,
//!  which the rule reports as a finding of its own.
//!  The ledger of the moves step 7 has made is the crate tree itself,
//!  so this control reads the tree rather than a list a later round can edit.
//!
//! Scope:
//!  The folders that sit directly inside `src/`,
//!  which is the crate root's own folder,
//!  and every line of the one allow list `layout-allow-list/folder-rule.txt`.
//!  A folder of the old name deeper in the tree,
//!  inside a group for example,
//!  is missed by this reading,
//!  and so is a line of `layout-allow-list/file-rule.txt`
//!  or of any other list of the package.
//!  A symbolic link that points at a folder is read as a link and not as a folder,
//!  which is what `std::fs::DirEntry::file_type` answers.
//!  Each test that reads the real tree starts by failing when it found nothing of what it looks for,
//!  so a reading that reached no folder,
//!  and a reading that reached some other file,
//!  pass nothing:
//!  the folder test looks for the folder step 7 renamed the gate to,
//!  and the list test looks for the header line naming the rule its lines tolerate,
//!  which the list holds whether it tolerates findings or Round 9 has emptied it
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! Excuses:
//!  None.
//!  A line that names `zfs_compatibility_gate` is never a line to keep,
//!  because no folder of that name exists for it to tolerate,
//!  so nothing here is excused and no ledger beside this file records one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(folderNamesBelow('src')).not.toContain('zfs_compatibility_gate');
//! expect(linesNaming(readLines('layout-allow-list/folder-rule.txt'), 'zfs_compatibility_gate')).toEqual([]);
//! ```

use std::path::Path;

/// The folder this control holds out of the tree:
/// the name the gate's source folder carried before step 7 renamed it.
const THE_OLD_FOLDER: &str = "zfs_compatibility_gate";

/// The name step 7 gave that folder,
/// which the reading of the real tree looks for,
/// so a reading that reached no folder fails rather than passing over an empty list.
const THE_NEW_FOLDER: &str = "the_zfs_kernel_gate";

/// The layout rule whose findings the allow list tolerates,
/// which the list's own header names,
/// so a reading of any other file fails rather than passing over a list of no findings.
const THE_RULE_OF_THE_LIST: &str = "rust/folder-uses-links";

/// What:
///  The names of the folders that sit directly inside one folder,
///  in the order the filesystem answers them.
/// Why:
///  The group folder holds one folder per source folder round 7 placed there,
///  and the name this control holds out is a folder that must not be among them.
fn folder_names_below(folder: &Path) -> Vec<String> {
    // An owned reader over the folder's entries, which ends when it is dropped.
    let entries: std::fs::ReadDir = std::fs::read_dir(folder).unwrap_or_else(|error| {
        panic!("{} has no entries to read: {error}", folder.display());
    });
    let mut names: Vec<String> = Vec::new();
    for listed in entries {
        // One entry of the folder, or the error the filesystem answered for it.
        let entry: std::fs::DirEntry = listed.unwrap_or_else(|error| {
            panic!(
                "an entry of {} could not be read: {error}",
                folder.display()
            );
        });
        // The entry's own type, read without following a symbolic link.
        let kind: std::fs::FileType = entry.file_type().unwrap_or_else(|error| {
            panic!(
                "the type of {} could not be read: {error}",
                entry.path().display()
            );
        });
        if !kind.is_dir() {
            continue;
        }
        // The entry's name, which is the folder name the crate root holds.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        names.push(name);
    }
    return names;
}

/// What:
///  The names of `folders` that are `name`,
///  each once,
///  so an assertion can say whether a list holds one.
/// Why:
///  The real reading and the planted arms ask the same question,
///  and a reader the arms prove able to answer is the one the tree is judged by.
fn folders_named(
    folders: &[String],
    name: &str,
) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    for folder in folders {
        if folder.as_str() != name {
            continue;
        }
        named.push(folder.clone());
    }
    return named;
}

/// What:
///  Whether an allow list's lines name the layout rule they are the allow list of,
///  which its header states.
/// Why:
///  The list's data lines may all be gone and it is still this rule's allow list,
///  so the header is the one fact that tells the real list from a file of any other lines.
fn names_the_rule_of_the_list(lines: &[&str]) -> bool {
    for line in lines {
        if line.contains(THE_RULE_OF_THE_LIST) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether one allow-list line writes `folder` as a path segment of its own.
/// Why:
///  A line names its folders between `/` and blanks,
///  so `src/zfs_compatibility_gate` names the folder while
///  `zfs_compatibility_gate.rs` names a file and `the_zfs_kernel_gate` names neither:
///  the rule matches folders,
///  and a name is only one where a whole segment equals it.
fn line_names_the_folder(
    line: &str,
    folder: &str,
) -> bool {
    // The pieces of the line a folder name can occupy: a path is cut at its `/` and a line at its blanks.
    for segment in line.split(cuts_a_folder_name) {
        if segment == folder {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether one character of an allow-list line is a boundary between two folder names.
/// Why:
///  A path writes a folder after a `/` and a line writes the next folder after a blank,
///  so both end a name,
///  while a character of a name's own,
///  the `-` of `worktree_copying` for instance,
///  ends nothing.
fn cuts_a_folder_name(character: char) -> bool {
    return character == '/' || character.is_whitespace();
}

/// What:
///  Every line of an allow list that names `folder`,
///  each with the number of the line it sits on,
///  counting the first line of the file as 1.
/// Why:
///  The assertion names the lines a round has to delete,
///  and a reader of the file finds them by that number.
fn lines_naming_the_folder(
    lines: &[&str],
    folder: &str,
) -> Vec<(usize, String)> {
    let mut naming: Vec<(usize, String)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if !line_names_the_folder(line, folder) {
            continue;
        }
        // The number a reader of the file counts to, which its first line makes 1.
        let number: usize = index + 1;
        naming.push((number, String::from(*line)));
    }
    return naming;
}

/// The crate root's own folder holds no folder named `zfs_compatibility_gate`,
/// and it does hold the folder step 7 renamed it to.
#[test]
fn no_folder_beside_the_crate_root_is_named_zfs_compatibility_gate() {
    // The crate's own folder for its sources, taken from the manifest rather than from the run's directory.
    // The group folder round 7 put the gate's own folder in: the gate stands one level below the crate root now.
    let native: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/the_parts_that_run_as_root_and_the_scans_they_make");
    let folders: Vec<String> = folder_names_below(native.as_path());
    let found: Vec<String> = folders_named(folders.as_slice(), THE_OLD_FOLDER);
    assert!(
        found.is_empty(),
        "`{THE_OLD_FOLDER}` sits beside the crate root again: step 7 renamed it to `{THE_NEW_FOLDER}`, which the crate root declares, so a folder of the old name is a second empty copy of it; the reading of {} found {} folder(s) of that name",
        native.display(),
        found.len()
    );
    assert!(
        !folders_named(folders.as_slice(), THE_NEW_FOLDER).is_empty(),
        "the reading of {} found no folder named `{THE_NEW_FOLDER}`, so it proves nothing about `{THE_OLD_FOLDER}`; it read {} folders",
        native.display(),
        folders.len()
    );
}

/// No line of the folder rule's allow list names `zfs_compatibility_gate`.
#[test]
fn no_line_of_the_layout_allow_list_names_zfs_compatibility_gate() {
    // The list the folder rule tolerates its findings from, relative to the package folder.
    // The package's snapshot gives a rented machine this folder too, because a control that reads a file it lacks
    // fails there while the path is there on a checkout (`bin/native-wrapper-snapshot.ts`).
    let list: std::path::PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("layout-allow-list/folder-rule.txt");
    let text: String = std::fs::read_to_string(list.as_path()).unwrap_or_else(|error| {
        panic!("{} could not be read: {error}", list.display());
    });
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        names_the_rule_of_the_list(lines.as_slice()),
        "{} holds no line naming `{THE_RULE_OF_THE_LIST}`, the rule its header says it is the allow list of, so it is not the list this control judges",
        list.display()
    );
    let naming: Vec<(usize, String)> = lines_naming_the_folder(lines.as_slice(), THE_OLD_FOLDER);
    assert!(
        naming.is_empty(),
        "{} names `{THE_OLD_FOLDER}` on {} line(s), and the list may only shrink: {:?}",
        list.display(),
        naming.len(),
        naming
    );
}

/// A planted folder list holding the old name is read as one,
/// so the tree's own assertion above is able to fail.
#[test]
fn a_planted_folder_named_zfs_compatibility_gate_is_found() {
    let planted: Vec<String> = vec![
        String::from("foundation"),
        String::from(THE_NEW_FOLDER),
        String::from(THE_OLD_FOLDER),
    ];
    assert_eq!(
        folders_named(planted.as_slice(), THE_OLD_FOLDER),
        vec![String::from(THE_OLD_FOLDER)]
    );
}

/// A planted allow-list line naming the old folder is read as one.
#[test]
fn a_planted_allow_list_line_naming_zfs_compatibility_gate_is_found() {
    let planted: &[&str] = &["missing-link src/start_probe -> src/zfs_compatibility_gate"];
    assert_eq!(
        lines_naming_the_folder(planted, THE_OLD_FOLDER),
        vec![(1, String::from(planted[0]))]
    );
}

/// A planted list whose header names the rule is read as that rule's allow list,
/// and one whose header names nothing,
/// or another rule,
/// is read as some other file.
#[test]
fn a_planted_list_is_read_by_the_rule_its_header_names() {
    let planted: &[&str] = &[
        "# What: the uses of a loop that the allow list of rust/folder-uses-links tolerates.",
        "uses src/a -> src/b",
    ];
    assert!(names_the_rule_of_the_list(planted));
    let other: &[&str] = &[
        "# What: the uses of a loop that the allow list of rust/file-uses-links tolerates.",
        "uses src/a -> src/b",
    ];
    assert!(!names_the_rule_of_the_list(other));
    let empty: &[&str] = &[];
    assert!(!names_the_rule_of_the_list(empty));
}

/// A line naming the folder step 7 renamed it to,
/// and one naming a file of the old name,
/// are both read as naming the folder nothing:
/// the near miss of a substring is not a spelling of the folder.
#[test]
fn a_line_naming_the_new_folder_or_a_file_of_the_old_name_is_not_found() {
    let planted: &[&str] = &[
        "missing-link src/start_probe -> src/the_zfs_kernel_gate",
        "group-file src/health zfs_compatibility_gate.rs",
    ];
    assert!(
        lines_naming_the_folder(planted, THE_OLD_FOLDER).is_empty(),
        "{:?}",
        lines_naming_the_folder(planted, THE_OLD_FOLDER)
    );
}

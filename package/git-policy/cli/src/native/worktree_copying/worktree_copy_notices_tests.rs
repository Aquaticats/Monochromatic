//! Controls of the two notice lines that say what a copy left out of a new worktree,
//!  and of the noun and verb a count takes.

use super::*;

/// What:
///  The one line about an entry left out because it stands on another file system,
///  for one entry.
/// Why:
///   The line is the whole of what a person is told about that state,
///  so its count, its noun, its verb and its remedy are each part of the promise:
///  one entry is "an entry that stands", and the line says how to reach what was left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(anotherFileSystemNotice('/src', ['a/b']) === 'monochromatic-git-policy-cli: left out 1 ignored entry that stands on another file system than "/src" does: "a/b". The new worktree stays on the checkout\'s own file system, so the bytes behind those entries are not read; they stay where they are, and copying one by hand from "/src" is how the new worktree gets it.\n');
/// ```
#[test]
fn one_entry_on_another_file_system_reads_as_one_entry_that_stands() {
    let line: String = another_file_system_notice(
        Path::new("/src"),
        &[b"a/b".to_vec()],
    );
    assert_eq!(
        line,
        "monochromatic-git-policy-cli: left out 1 ignored entry that stands on another file system than \"/src\" does: \"a/b\". The new worktree stays on the checkout's own file system, so the bytes behind those entries are not read; they stay where they are, and copying one by hand from \"/src\" is how the new worktree gets it.\n"
    );
}

/// What:
///  The same line for four entries names the first three and counts the fourth.
/// Why:
///   A checkout can hold more mount points than a line can read,
///  so the line names `NOTICE_PATHS` of them and says how many more there are,
///  and the count it opens with is the whole count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(anotherFileSystemNotice('/src', ['a','b','c','d']).includes('left out 4 ignored entries that stand') && .includes('"a", "b", "c" and 1 more'));
/// ```
#[test]
fn four_entries_name_the_first_three_and_count_the_rest() {
    let line: String = another_file_system_notice(
        Path::new("/src"),
        &[
            b"a".to_vec(),
            b"b".to_vec(),
            b"c".to_vec(),
            b"d".to_vec(),
        ],
    );
    assert!(
        line.contains("left out 4 ignored entries that stand on another file system"),
        "{line}"
    );
    assert!(line.contains("\"a\", \"b\", \"c\" and 1 more"), "{line}");
}

/// What:
///  The line for an entry the mount table could not place says what failed,
///  and never calls the entry another file system's.
/// Why:
///   A person told "another file system" about an entry the wrapper never proved to be one
///  has been told something untrue,
///  and the state they can act on is that the wrapper could not tell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = mountTableUnreadableNotice('/src', ['a']); assert(line.includes("mount table could not be read") && !line.includes("stand on another file system"));
/// ```
#[test]
fn an_entry_the_walk_could_not_place_is_not_called_another_file_system() {
    let line: String = mount_table_unreadable_notice(
        Path::new("/src"),
        &[b"a".to_vec()],
    );
    assert!(
        line.contains(
            "left out 1 ignored entry from \"/src\" because this machine's mount table could not be read"
        ),
        "{line}"
    );
    assert!(
        !line.contains("stand on another file system than \"/src\" does"),
        "the line must not say the entry is foreign: {line}"
    );
    assert!(
        line.contains("copying one by hand from \"/src\""),
        "the line says how to reach what was left: {line}"
    );
}

/// What:
///  The noun and the verb of a count, for one entry and for none.
/// Why:
///   Both lines read their words from one answer,
///  so a state with no entry and a state with one are told apart by the sentence and not by a caller's guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(entryThatStands(1) === ['entry', 'that stands']); assert(entryThatStands(0) === ['entries', 'that stand']); assert(entryThatStands(2) === ['entries', 'that stand']);
/// ```
#[test]
fn the_noun_and_the_verb_follow_the_count() {
    assert_eq!(entry_that_stands(1), ("entry", "that stands"));
    assert_eq!(entry_that_stands(0), ("entries", "that stand"));
    assert_eq!(entry_that_stands(2), ("entries", "that stand"));
}

/// What:
///  A named list of more paths than a line names keeps the count of the rest,
///  and a list of exactly the named count keeps no tail.
/// Why:
///   The tail is what tells a person that the line is not the whole list,
///  so an off-by-one in it would hide entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(namedRepositoryPaths(['a','b','c']) === '"a", "b", "c"'); assert(namedRepositoryPaths(['a','b','c','d']) === '"a", "b", "c" and 1 more');
/// ```
#[test]
fn a_named_list_counts_only_what_it_did_not_name() {
    assert_eq!(
        named_repository_paths(&[b"a".to_vec(), b"b".to_vec(), b"c".to_vec()]),
        "\"a\", \"b\", \"c\""
    );
    assert_eq!(
        named_repository_paths(&[
            b"a".to_vec(),
            b"b".to_vec(),
            b"c".to_vec(),
            b"d".to_vec(),
        ]),
        "\"a\", \"b\", \"c\" and 1 more"
    );
}

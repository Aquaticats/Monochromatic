//! Controls of the two notice lines that say what a copy left out of a new worktree:
//!  the line about another file system,
//!  its words for one entry and for many,
//!  and the line about an entry the walk could not place.

use super::*;
use std::path::PathBuf;

/// What:
///  The line about another file system for one entry,
///  for two,
///  and for more entries than it names.
/// Why:
///   The line is the whole of what a person is told about that state,
///  so its count,
///  its noun,
///  its verb,
///  the pronoun of its second clause and its remedy are each part of the promise:
///  one entry is "an entry that stands",
///  its bytes are not read,
///  and the line says how to reach what was left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(anotherFileSystemNotice('/src', ['a']) === 'monochromatic-git-policy-cli: left out 1 ignored entry that stands on another file system than "/src" does: "a". The new worktree stays on the checkout\'s own file system, so the bytes behind it are not read; that entry stays where it is, and copying one by hand from "/src" is how the new worktree gets it.\n');
/// ```
#[test]
fn the_notice_agrees_with_the_count_it_prints() {
    let source: PathBuf = PathBuf::from("/src");
    let one: String = another_file_system_notice(
        source.as_path(),
        &[b"package/vm-builder/cli/output".to_vec()],
    );
    assert_eq!(
        one,
        String::from(
            "monochromatic-git-policy-cli: left out 1 ignored entry that stands on another file system than \"/src\" does: \"package/vm-builder/cli/output\". The new worktree stays on the checkout's own file system, so the bytes behind it are not read; that entry stays where it is, and copying one by hand from \"/src\" is how the new worktree gets it.\n"
        )
    );
    let two: String = another_file_system_notice(
        source.as_path(),
        &[
            b"package/vm-builder/cli/output".to_vec(),
            b"images/disk.img".to_vec(),
        ],
    );
    assert_eq!(
        two,
        String::from(
            "monochromatic-git-policy-cli: left out 2 ignored entries that stand on another file system than \"/src\" does: \"package/vm-builder/cli/output\", \"images/disk.img\". The new worktree stays on the checkout's own file system, so the bytes behind them are not read; those entries stay where they are, and copying one by hand from \"/src\" is how the new worktree gets it.\n"
        )
    );
    let four: String = another_file_system_notice(
        source.as_path(),
        &[b"a".to_vec(), b"b".to_vec(), b"c".to_vec(), b"d".to_vec()],
    );
    assert!(
        four.contains("left out 4 ignored entries that stand on another file system"),
        "{four}"
    );
    assert!(four.contains("\"a\", \"b\", \"c\" and 1 more"), "{four}");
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
/// const line = mountTableUnreadableNotice('/src', ['a']); assert(line === '… left out 1 ignored entry from "/src" because this machine\'s mount table could not be read, so the copy could not tell whether it stands on another file system than the checkout\'s: "a". it stays where it is, …');
/// ```
#[test]
fn an_entry_the_walk_could_not_place_is_not_called_another_file_system() {
    let line: String = mount_table_unreadable_notice(Path::new("/src"), &[b"a".to_vec()]);
    assert_eq!(
        line,
        String::from(
            "monochromatic-git-policy-cli: left out 1 ignored entry from \"/src\" because this machine's mount table could not be read, so the copy could not tell whether it stands on another file system than the checkout's: \"a\". It stays where it is, and copying one by hand from \"/src\" is how the new worktree gets it.\n"
        )
    );
    assert!(
        !line.contains("does:"),
        "the line must not say the entry is on another file system than the source: {line}"
    );
}

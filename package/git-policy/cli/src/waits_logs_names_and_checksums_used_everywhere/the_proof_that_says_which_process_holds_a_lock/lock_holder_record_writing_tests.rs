//! What:
//!  Where the wrapper leaves its own process identity and the lines for its children.
//! Why:
//!  A record folder or file that is a link must never redirect a write outside this repository.
//!  Failure to note a holder must leave the command usable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordSelf(); recordChild(); expect(elsewhere).toEqual(before);
//! ```

use super::{
    CHILD_KIND, SELF_KIND, folder_of, identity_of_process,
    record_a_child_started, record_name_of_this_process, record_line, record_text, record_this_process,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// What:
///  A new record has the header and a later line stays in that file.
/// Why:
///  The reader relies on the same spelling for a wrapper and each recorded child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(record).toEqual(header + selfLine + childLine);
/// ```
#[test]
fn a_new_process_record_and_a_child_line_share_the_header() {
    let root = fixture("local-holder-record");
    let folder = folder_of(&root);
    let number = std::process::id();
    let pid = i64::from(number);
    let identity = identity_of_process(pid).expect("this process has an identity");
    record_this_process(&root);
    record_a_child_started(&root, number);
    let path = folder.join(record_name_of_this_process().expect("the current record"));
    let header = record_text(&[(SELF_KIND, pid, identity.clone())]);
    let line = record_line(CHILD_KIND, pid, &identity);
    assert_eq!(
        std::fs::read_to_string(&path).expect("the whole record"),
        format!("{header}{line}")
    );
    remove(&root);
}

/// What:
///  Neither creating a process record nor recording a child follows a link to another folder.
/// Why:
///  A command must leave a folder selected by a link alone even when it is writable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(other, records); recordSelf(); recordChild(); expect(entries(other)).toEqual([]);
/// ```
#[test]
fn a_linked_holder_record_folder_receives_no_process_or_child_line() {
    let root = fixture("linked-writer-folder");
    let other = root.join("elsewhere");
    std::fs::create_dir(&other).expect("a separate writable folder");
    symlink(&other, folder_of(&root)).expect("the linked record folder");
    record_this_process(&root);
    record_a_child_started(&root, std::process::id());
    assert!(
        std::fs::read_dir(&other)
            .expect("the other folder")
            .next()
            .is_none()
    );
    remove(&root);
}

/// What:
///  An existing link at the record name cannot direct an append to another file.
/// Why:
///  The record folder can stay in place while just one file changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(other, record); recordChild(); expect(read(other)).toEqual(original);
/// ```
#[test]
fn a_link_at_the_holder_record_file_cannot_redirect_a_child_line() {
    let root = fixture("linked-writer-file");
    let folder: PathBuf = folder_of(&root);
    std::fs::create_dir(&folder).expect("the real record folder");
    let name = folder.join(record_name_of_this_process().expect("the current record"));
    let other = root.join("other-file");
    let keep = b"unrelated contents";
    std::fs::write(&other, keep).expect("a separate writable file");
    symlink(&other, name).expect("the linked record");
    record_a_child_started(&root, std::process::id());
    assert_eq!(std::fs::read(other).expect("the other file"), keep);
    remove(&root);
}

/// What:
///  A second name for an existing file cannot make that file a holder record.
/// Why:
///  Refusing symbolic links alone leaves an append through a hard link possible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// link(other, record); recordChild(); expect(read(other)).toEqual(original);
/// ```
#[test]
fn a_holder_record_with_another_hard_link_is_not_appended_to() {
    let root = fixture("hard-linked-writer-file");
    let folder = folder_of(&root);
    std::fs::create_dir(&folder).expect("the record directory");
    let name = folder.join(record_name_of_this_process().expect("the current record"));
    let other = root.join("other-file");
    let keep = b"unrelated contents";
    std::fs::write(&other, keep).expect("the file to keep");
    std::fs::hard_link(&other, &name).expect("the second name");
    record_a_child_started(&root, std::process::id());
    assert_eq!(std::fs::read(&other).expect("the existing contents"), keep);
    std::fs::remove_file(&other).expect("leave one name");
    record_a_child_started(&root, std::process::id());
    assert!(std::fs::read(&name).expect("the normal append").len() > keep.len());
    remove(&root);
}

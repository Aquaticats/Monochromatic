//! What:
//!  Controls of what a person is told about a copy an add set aside.
//! Why:
//!  A short line sends a person to `doctor` for the reason,
//!  so the reason must be there,
//!  and a command that hears nothing of the worktree must get no line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a kept copy is named in one short line and doctor says why', ...);
//! ```

use super::{
    doctor_set_aside_clones_report,
    the_lines_of_kept_set_aside_clones_heard_of,
};
use super::super::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    NONCE,
    common_directory_in,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    given_up_folder,
    given_up_key,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// A copy waiting for the service is in `doctor` alone,
/// one kept is named in a short line to a command that hears of its worktree,
/// with its reason in `doctor`,
/// and a note of another add is not this copy's.
#[test]
fn a_kept_copy_is_named_in_one_short_line_and_doctor_says_why() {
    let root: PathBuf = fixture("set-aside-copy-report");
    let common: PathBuf = common_directory_in(root.as_path());
    assert_eq!(
        doctor_set_aside_clones_report(common.as_path()),
        "",
        "no set-aside copy"
    );
    let record: BindingRecord = record_naming(
        Phase::Settling,
        root.join(".claude")
            .join("worktrees")
            .join("topic")
            .as_path(),
        common.join("worktrees").join("topic").as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let folder: PathBuf = given_up_folder(common.as_path()).join(key.as_str());
    std::fs::create_dir_all(folder.as_path()).expect("the copy's record folder");
    let held: std::fs::File = std::fs::File::open(folder.as_path()).expect("the folder opens");
    write_binding(&held, key.as_str(), &record).expect("the binding writes");
    let waiting: String = doctor_set_aside_clones_report(common.as_path());
    assert!(
        waiting.contains("waits for the commit service"),
        "{waiting}"
    );
    assert!(
        the_lines_of_kept_set_aside_clones_heard_of(common.as_path(), true, &[]).is_empty(),
        "nothing is kept yet"
    );
    let mut note: Attempt = Attempt {
        state: AttemptState::Asked,
        pid: 1,
        seen: String::new(),
        said: String::from("the root handler did not mount the copy"),
        tries: 0,
    };
    write_attempt(folder.as_path(), key.as_str(), NONCE, &note).expect("the note writes");
    let blocked: String = doctor_set_aside_clones_report(common.as_path());
    assert!(blocked.contains(note.said.as_str()), "{blocked}");
    note.state = AttemptState::Stays;
    note.said = String::from("person-note.txt is not in the fresh copy");
    write_attempt(folder.as_path(), key.as_str(), "another-add", &note).expect("the note writes");
    assert!(
        the_lines_of_kept_set_aside_clones_heard_of(common.as_path(), true, &[]).is_empty(),
        "a note of another add"
    );
    write_attempt(folder.as_path(), key.as_str(), NONCE, &note).expect("the note writes");
    assert!(
        the_lines_of_kept_set_aside_clones_heard_of(
            common.as_path(),
            false,
            &[String::from("another")]
        )
        .is_empty(),
        "a command that hears nothing of the worktree"
    );
    let lines: Vec<String> = the_lines_of_kept_set_aside_clones_heard_of(
        common.as_path(),
        false,
        &[String::from("topic")],
    );
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(record.clone_dataset.as_str()),
        "{lines:?}"
    );
    assert!(lines[0].contains("zfs destroy -r"), "{lines:?}");
    assert!(!lines[0].contains("person-note.txt"), "{lines:?}");
    let said: String = doctor_set_aside_clones_report(common.as_path());
    assert!(said.contains(note.said.as_str()), "{said}");
    assert!(said.contains("mount --types zfs"), "{said}");
    // A folder whose binding cannot be read keeps its clone on the pool, so doctor names it.
    let unreadable: PathBuf = given_up_folder(common.as_path()).join("given-up-unreadable");
    std::fs::create_dir_all(unreadable.as_path()).expect("a folder with no binding");
    let told: String = doctor_set_aside_clones_report(common.as_path());
    assert!(
        told.contains(unreadable.display().to_string().as_str()),
        "{told}"
    );
    assert!(told.contains("cannot be read"), "{told}");
    remove(root.as_path());
}

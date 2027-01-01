//! What:
//!  Controls for moving every entry in the bare slot folder of an unmounted clone
//!  into one new kept folder under `.claude/cli-git-trash`.
//! Why:
//!  The move is the step that keeps a person's files before the clone is mounted over the folder,
//!  so its names,
//!  its kept files and its refusal while a process works there are proved together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = setAsideEntriesBelowUnmountedClone({ checkout, commonDir, slot, slotPath });
//! expect(outcome).toEqual({ kind: 'moved', folder });
//! ```

use super::{
    SetAsideOutcome,
    SetAsideRefusal,
    set_aside_entries_below_unmounted_clone,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::PathBuf;
use std::time::Duration;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::process::{
    Child,
    Command,
    Stdio,
};

/// One throwaway checkout with an empty common directory and one bare slot folder.
fn a_bare_slot(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let checkout: PathBuf = fixture(&format!("set-aside-entries-{name}"));
    let common_dir: PathBuf = checkout.join(".git");
    let slot_path: PathBuf = checkout.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(common_dir.as_path()).expect("the common directory");
    std::fs::create_dir_all(slot_path.as_path()).expect("the slot folder");
    std::fs::write(slot_path.join(".git").as_path(), "gitdir: /nowhere\n")
        .expect("the underlay pointer");
    return (checkout, common_dir, slot_path);
}

#[test]
fn every_entry_but_the_pointer_moves_into_one_new_folder_of_its_own() {
    let (checkout, common_dir, slot_path) = a_bare_slot("moves");
    std::fs::write(slot_path.join("notes.txt").as_path(), b"keep these words")
        .expect("a person's file");
    std::fs::create_dir(slot_path.join("nested").as_path()).expect("a person's folder");
    std::fs::write(
        slot_path.join("nested").join("inside.txt").as_path(),
        b"inside",
    )
    .expect("a nested file");
    let outcome = set_aside_entries_below_unmounted_clone(
        checkout.as_path(),
        common_dir.as_path(),
        "topic",
        slot_path.as_path(),
    )
    .expect("the entries move aside");
    let folder: PathBuf = match outcome {
        SetAsideOutcome::Moved {
            folder,
        } => folder,
        other => panic!("the entries moved, not {other:?}"),
    };
    assert_eq!(
        folder.parent().unwrap(),
        checkout.join(".claude").join("cli-git-trash")
    );
    let name: String = folder.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(name.len(), 40, "{name}");
    assert!(
        name.bytes()
            .all(|byte| return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "{name}"
    );
    assert_eq!(
        std::fs::read(folder.join("notes.txt").as_path()).expect("the notes"),
        b"keep these words"
    );
    assert_eq!(
        std::fs::read(folder.join("nested").join("inside.txt").as_path()).expect("the nested file"),
        b"inside"
    );
    assert!(!slot_path.join("notes.txt").exists());
    assert!(!slot_path.join("nested").exists());
    assert!(slot_path.join(".git").is_file());
    let manifest = crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest::read(
        checkout.as_path(),
        name.as_str(),
    )
    .expect("the kept folder says what it is");
    assert!(manifest.kept);
    let doctor = super::kept_slot_entries_doctor_report(common_dir.as_path());
    assert!(
        doctor.contains(folder.to_string_lossy().as_ref()),
        "{doctor}"
    );
}

#[test]
fn a_folder_with_no_entry_to_move_makes_no_kept_folder() {
    let (checkout, common_dir, slot_path) = a_bare_slot("nothing");
    let outcome = set_aside_entries_below_unmounted_clone(
        checkout.as_path(),
        common_dir.as_path(),
        "topic",
        slot_path.as_path(),
    )
    .expect("nothing to move is not a refusal");
    assert_eq!(outcome, SetAsideOutcome::NothingToMove);
    assert!(!checkout.join(".claude").join("cli-git-trash").exists());
}

#[test]
fn no_entry_moves_while_a_process_works_in_the_bare_slot_folder() {
    let (checkout, common_dir, slot_path) = a_bare_slot("in-use");
    std::fs::write(slot_path.join("notes.txt").as_path(), b"keep these words")
        .expect("a person's file");
    let mut command: Command = Command::new("sleep");
    command
        .arg("30")
        .current_dir(slot_path.as_path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child: Child = spawn_owned(&mut command).expect("a process working in the folder");
    let outcome = set_aside_entries_below_unmounted_clone(
        checkout.as_path(),
        common_dir.as_path(),
        "topic",
        slot_path.as_path(),
    );
    let _killed = child.kill();
    let _waited = wait_within(child, Duration::from_secs(5));
    match outcome {
        Err(SetAsideRefusal::InUse {
            why,
        }) => assert!(why.contains("process"), "{why}"),
        other => panic!("a process working there keeps every entry in place, not {other:?}"),
    }
    assert_eq!(
        std::fs::read(slot_path.join("notes.txt").as_path()).expect("the file stays"),
        b"keep these words"
    );
    assert!(!checkout.join(".claude").join("cli-git-trash").exists());
}

#[test]
fn an_unreadable_slot_folder_is_refused_without_moving_anything() {
    let (checkout, common_dir, slot_path) = a_bare_slot("missing");
    std::fs::remove_dir_all(slot_path.as_path()).expect("the folder leaves");
    match set_aside_entries_below_unmounted_clone(
        checkout.as_path(),
        common_dir.as_path(),
        "topic",
        slot_path.as_path(),
    ) {
        Err(SetAsideRefusal::Refused {
            said,
        }) => assert!(said.contains("could not be read"), "{said}"),
        other => panic!("a missing folder is refused, not {other:?}"),
    }
}

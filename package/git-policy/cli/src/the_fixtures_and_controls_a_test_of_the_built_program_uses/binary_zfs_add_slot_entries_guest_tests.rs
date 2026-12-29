//! What:
//!  Guest arms that put files in the bare slot folder below an unmounted clone,
//!  then run `git worktree remove` and `cancel-worktree-removal`.
//! Why:
//!  The move is one rename per entry,
//!  the kept folder stands under `.claude/cli-git-trash`,
//!  and the mount the command asks for is answered by the real handler while the command waits.
//!  The guest is the only place a real ZFS mount answers that request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removed = runWorktreeRemoveAfterMovingFilesAside(fixture, 'slot-entries-remove');
//! expect(removed.status.success()).toBe(true);
//! ```

use super::super::the_destruction_plan_a_control_plants::{
    ACloneAPlanNames,
    APlanAControlPlants,
    plant,
};
use super::{
    Fixture,
    guest,
    output_of_the_started_child,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::HeadWord;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::os::unix::process::ExitStatusExt as _;
use std::path::PathBuf;
use std::process::Output;

/// The folder root files its mount receipts in.
const CLONE_MOUNT_RECEIPTS: &str = "/run/git-worktree-clone-mount-results";

/// One add mounted,
/// then unmounted with a person's file under the bare slot folder.
fn an_unmounted_clone_with_a_file(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    assert!(fixture.unmount(name), "the fixture unmounts the clone");
    let slot: PathBuf = fixture.slot(name);
    let kept_file: PathBuf = slot.join("notes.txt");
    std::fs::write(kept_file.as_path(), b"keep these words").expect("a person's file");
    return (fixture, slot, kept_file);
}

/// Run one wrapper command with a real handler until the switch kills it at `point`.
fn a_wrapper_killed_at(
    fixture: &Fixture,
    point: &str,
    arguments: &[&str],
) -> Output {
    let mut command: std::process::Command =
        fixture.wrapper_command_at(fixture.root.as_path(), arguments);
    command.env("CLI_GIT_TEST_ONLY_ZFS_REMOVAL_DIES_AT", point);
    let child = spawn_owned(&mut command).expect("the wrapper command starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the removal is killed at {point}: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    return killed;
}

/// Empty the receipts folder in `/run`,
/// as a reboot does,
/// and remove nothing else.
fn empty_the_receipts_folder() {
    let Ok(entries) = std::fs::read_dir(CLONE_MOUNT_RECEIPTS) else {
        return;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if entry
            .file_type()
            .map(|kind| return kind.is_dir())
            .unwrap_or(false)
        {
            let _gone: std::io::Result<()> = std::fs::remove_dir_all(path.as_path());
        } else {
            let _gone: std::io::Result<()> = std::fs::remove_file(path.as_path());
        }
    }
}

/// The plan file the real removal wrote for one slot.
fn the_real_plan_path(
    fixture: &Fixture,
    record: &git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord,
) -> PathBuf {
    return plans_folder(fixture.common().as_path()).join(
        record
            .clone_guid
            .expect("the binding names its clone GUID")
            .file_name(),
    );
}

/// The one kept folder the message names under the checkout's trash parent.
/// Why:
///  the tests of this part share one checkout and its trash parent,
/// so another test's kept folder also stands there.
fn the_kept_folder_named_in(
    fixture: &Fixture,
    said: &str,
) -> PathBuf {
    let parent: PathBuf = fixture.root.join(".claude").join("cli-git-trash");
    let mut folders: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(parent.as_path())
        .expect("the trash parent is there")
        .flatten()
    {
        let path: PathBuf = entry.path();
        if path.is_dir() && said.contains(path.to_string_lossy().as_ref()) {
            folders.push(path);
        }
    }
    assert_eq!(
        folders.len(),
        1,
        "one kept folder the message names: {folders:?}"
    );
    return folders.remove(0);
}

#[test]
fn a_removal_killed_after_its_first_snapshot_finishes_after_a_reboot_empties_the_receipts() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-after-reboot";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let clone: String = fixture.clone(name);
    let snapshot: String = format!("{clone}@first");
    let made = fixture.zfs(&["snapshot", snapshot.as_str()]);
    assert!(made.status.success(), "the clone's snapshot is made");
    let record = fixture.binding(name).expect("the add wrote its binding");
    let _killed = a_wrapper_killed_at(
        &fixture,
        "after-first-snapshot",
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let plan_path: PathBuf = the_real_plan_path(&fixture, &record);
    assert!(
        plan_path.exists(),
        "the killed removal wrote its plan at {}",
        plan_path.display()
    );
    assert!(
        fixture.dataset_stands(clone.as_str()),
        "the killed removal left the clone standing"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the killed removal left the clone unmounted"
    );
    empty_the_receipts_folder();
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert!(
        removed.status.success(),
        "the repeat after the reboot empties the receipts finishes: {said}"
    );
    assert!(
        !fixture.dataset_stands(clone.as_str()),
        "the repeat destroyed the clone: {said}"
    );
    fixture.clear_one_slot(name);
}

#[test]
fn a_resumed_removal_killed_before_or_after_its_unmount_request_finishes_by_the_plain_repeat() {
    if !guest() {
        return;
    }
    for (point, name) in [
        ("after-resumed-plan-published", "slot-entries-resumed-plan"),
        (
            "after-resumed-unmount-answered",
            "slot-entries-resumed-request",
        ),
    ] {
        let fixture: Fixture = Fixture::prepare();
        fixture.prepare_the_real_handler();
        fixture.clear_the_slot(name);
        let added = fixture.run_add(name);
        assert!(
            added.status.success(),
            "the add finishes: {}",
            String::from_utf8_lossy(added.stderr.as_slice())
        );
        let slot: PathBuf = fixture.slot(name);
        let clone: String = fixture.clone(name);
        let snapshot: String = format!("{clone}@first");
        let made = fixture.zfs(&["snapshot", snapshot.as_str()]);
        assert!(made.status.success(), "the clone's snapshot is made");
        let record = fixture.binding(name).expect("the add wrote its binding");
        let _first = a_wrapper_killed_at(
            &fixture,
            "after-first-snapshot",
            &[
                "worktree",
                "remove",
                "--",
                slot.to_str().expect("a text path"),
            ],
        );
        let plan_path: PathBuf = the_real_plan_path(&fixture, &record);
        assert!(
            plan_path.exists(),
            "the first killed removal wrote its plan at {}",
            plan_path.display()
        );
        let _repeat = a_wrapper_killed_at(
            &fixture,
            point,
            &[
                "worktree",
                "remove",
                "--",
                slot.to_str().expect("a text path"),
            ],
        );
        let removed = fixture.run_wrapper_at_with_handler(
            fixture.root.as_path(),
            &[
                "worktree",
                "remove",
                "--",
                slot.to_str().expect("a text path"),
            ],
        );
        let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
        if point == "after-resumed-plan-published" {
            assert_eq!(
                removed.status.code(),
                Some(1),
                "a kill between the early publish and its request leaves a plan and request of two nonces, so the plain repeat refuses: {said}"
            );
            assert!(
                said.contains("is unmounted from its slot"),
                "the plain repeat refuses as an unmounted clone: {said}"
            );
            assert!(
                fixture.dataset_stands(clone.as_str()),
                "the refusal keeps the clone: {said}"
            );
            let cancelled = fixture.run_wrapper_at_with_handler(
                fixture.root.as_path(),
                &[
                    "monochromatic-git-policy-cli",
                    "cancel-worktree-removal",
                    "--",
                    name,
                ],
            );
            let cancel_said: String =
                String::from_utf8_lossy(cancelled.stderr.as_slice()).into_owned();
            assert!(
                cancelled.status.success(),
                "cancel-worktree-removal mounts the clone back after that refusal: {cancel_said}"
            );
            let finished = fixture.run_wrapper_at_with_handler(
                fixture.root.as_path(),
                &[
                    "worktree",
                    "remove",
                    "--",
                    slot.to_str().expect("a text path"),
                ],
            );
            let finished_said: String =
                String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
            assert!(
                finished.status.success(),
                "the repeat after the cancellation finishes: {finished_said}"
            );
            assert!(
                !fixture.dataset_stands(clone.as_str()),
                "the removal destroyed the clone after the cancellation: {finished_said}"
            );
        } else {
            assert!(
                removed.status.success(),
                "the repeat after a kill at {point} finishes: {said}"
            );
            assert!(
                !fixture.dataset_stands(clone.as_str()),
                "the removal destroyed the clone after {point}: {said}"
            );
        }
        fixture.clear_one_slot(name);
    }
}

#[test]
fn a_resumed_removal_killed_while_the_clone_is_mounted_leaves_new_work_refused() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-newer-work";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add_with_the_real_handler(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let clone: String = fixture.clone(name);
    let snapshot: String = format!("{clone}@first");
    let made = fixture.zfs(&["snapshot", snapshot.as_str()]);
    assert!(made.status.success(), "the clone's snapshot is made");
    let record = fixture.binding(name).expect("the add wrote its binding");
    let _first = a_wrapper_killed_at(
        &fixture,
        "after-first-snapshot",
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let plan_path: PathBuf = the_real_plan_path(&fixture, &record);
    assert!(
        plan_path.exists(),
        "the first killed removal wrote its plan at {}",
        plan_path.display()
    );
    let cancelled = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            "--",
            name,
        ],
    );
    let cancel_said: String = String::from_utf8_lossy(cancelled.stderr.as_slice()).into_owned();
    assert!(
        cancelled.status.success(),
        "the cancellation mounts the clone back: {cancel_said}"
    );
    assert!(
        plan_path.exists(),
        "the cancellation keeps the plan that records the destroyed snapshot: {cancel_said}"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stands mounted at its slot again before the resumed removal"
    );
    let before_intent: String = fixture.intent_value(clone.as_str());
    let mut command: std::process::Command = fixture.wrapper_command_at(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let mut child = spawn_owned(&mut command).expect("the resumed removal starts");
    fixture.wait_without_serving_the_handler("the resumed unmount request", &|| {
        let now: String = fixture.intent_value(clone.as_str());
        return now != before_intent && now.ends_with(":unmount");
    });
    let _killed: std::io::Result<()> = child.kill();
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the resumed removal is killed while its request waits: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone was still mounted when the resumed removal was killed"
    );
    let newer_work: PathBuf = slot.join("newer-work.txt");
    std::fs::write(newer_work.as_path(), b"written after the resumed request")
        .expect("a person's file written into the still-mounted clone");
    assert!(
        fixture.unmount(name),
        "the clone unmounts as a restart's sweep leaves it"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the clone stands unmounted before the plain removal"
    );
    let refused = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert_eq!(
        refused.status.code(),
        Some(1),
        "the removal without force refuses over the newer work: {said}"
    );
    assert!(
        said.contains("is unmounted from its slot"),
        "the refusal is the unmounted clone's sentence: {said}"
    );
    assert!(
        fixture.dataset_stands(clone.as_str()),
        "the refusal leaves the clone standing: {said}"
    );
    let mounted_back = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            "--",
            name,
        ],
    );
    let mounted_said: String = String::from_utf8_lossy(mounted_back.stderr.as_slice()).into_owned();
    assert!(
        mounted_back.status.success(),
        "the cancellation mounts the clone back so its file can be read: {mounted_said}"
    );
    assert_eq!(
        std::fs::read(newer_work.as_path()).expect("the newer work is still there"),
        b"written after the resumed request"
    );
    fixture.clear_one_slot(name);
}

#[test]
fn a_removal_moves_the_files_aside_mounts_the_clone_and_removes_it() {
    if !guest() {
        return;
    }
    let (fixture, slot, _kept_file) = an_unmounted_clone_with_a_file("slot-entries-remove");
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &["worktree", "remove", slot.to_str().expect("a text path")],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert!(removed.status.success(), "{said}");
    let kept: PathBuf = the_kept_folder_named_in(&fixture, &said);
    assert_eq!(
        std::fs::read(kept.join("notes.txt").as_path()).expect("the file is kept"),
        b"keep these words"
    );
    assert!(!slot.exists() || !slot.join("notes.txt").exists(), "{said}");
    fixture.clear_one_slot("slot-entries-remove");
}

#[test]
fn a_removal_killed_after_its_first_snapshot_finishes_by_the_plain_repeat() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-repeat";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let clone: String = fixture.clone(name);
    let snapshot: String = format!("{clone}@first");
    let made = fixture.zfs(&["snapshot", snapshot.as_str()]);
    assert!(made.status.success(), "the clone's snapshot is made");
    assert!(fixture.unmount(name), "the fixture unmounts the clone");
    let record = fixture.binding(name).expect("the add wrote its binding");
    let _killed = a_wrapper_killed_at(
        &fixture,
        "after-first-snapshot",
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let plan_path: PathBuf = the_real_plan_path(&fixture, &record);
    let plan_text: String =
        std::fs::read_to_string(plan_path.as_path()).expect("the real removal wrote its plan");
    assert!(plan_text.contains("head=present\n"), "{plan_text}");
    assert!(plan_text.contains(snapshot.as_str()), "{plan_text}");
    assert!(
        fixture.dataset_stands(clone.as_str()),
        "the killed removal left the clone standing"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the killed removal left the clone unmounted"
    );
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert!(
        removed.status.success(),
        "the plain repeat finishes: {said}"
    );
    fixture.clear_one_slot(name);
}

#[test]
fn a_removal_killed_after_its_first_snapshot_moves_a_new_file_aside_and_finishes() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-killed-file";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let clone: String = fixture.clone(name);
    let snapshot: String = format!("{clone}@first");
    let made = fixture.zfs(&["snapshot", snapshot.as_str()]);
    assert!(made.status.success(), "the clone's snapshot is made");
    assert!(fixture.unmount(name), "the fixture unmounts the clone");
    let record = fixture.binding(name).expect("the add wrote its binding");
    let _killed = a_wrapper_killed_at(
        &fixture,
        "after-first-snapshot",
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let plan_path: PathBuf = the_real_plan_path(&fixture, &record);
    assert!(
        plan_path.exists(),
        "the killed removal wrote its plan at {}",
        plan_path.display()
    );
    assert!(
        fixture.dataset_stands(clone.as_str()),
        "the killed removal left the clone standing"
    );
    std::fs::write(slot.join("late.txt").as_path(), b"written after the kill")
        .expect("a person's file written into the bare slot after the kill");
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert!(
        removed.status.success(),
        "the repeat moves the new file aside and finishes: {said}"
    );
    let kept: PathBuf = the_kept_folder_named_in(&fixture, &said);
    assert_eq!(
        std::fs::read(kept.join("late.txt").as_path()).expect("the late file is kept"),
        b"written after the kill"
    );
    assert!(
        !fixture.dataset_stands(clone.as_str()),
        "the repeat destroyed the clone: {said}"
    );
    assert!(!plan_path.exists(), "the repeat ends the plan: {said}");
    assert!(
        fixture.binding(name).is_none(),
        "the repeat ends the binding record: {said}"
    );
    assert!(
        !fixture.common().join("worktrees").join(name).exists(),
        "the repeat removes the Git registration: {said}"
    );
    assert!(!slot.exists(), "the repeat removes the slot folder: {said}");
    fixture.clear_one_slot(name);
}

#[test]
fn a_resumed_plan_with_new_work_in_a_remounted_clone_refuses_without_force() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-resumed";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    assert!(fixture.unmount(name), "the fixture unmounts the clone");
    let record = fixture.binding(name).expect("the add wrote its binding");
    let plan = APlanAControlPlants::a_removals_first_write(ACloneAPlanNames {
        clone_createtxg: record
            .clone_createtxg
            .expect("the binding names its creation group"),
        origin_dataset: record
            .origin_dataset
            .clone()
            .expect("the binding names its origin"),
        origin_snapshot: record.origin_snapshot.clone(),
        ..ACloneAPlanNames::a_fixture_clone(
            fixture.common().as_path(),
            record.clone_dataset.as_str(),
            record.clone_guid.expect("the binding names its clone GUID"),
        )
    });
    let plan_path: PathBuf = plant(&plan);
    assert!(plan_path.exists(), "the plan stands before the Git command");
    let slot: PathBuf = fixture.slot(name);
    let status = fixture.run_wrapper_at_with_handler(slot.as_path(), &["status"]);
    assert!(
        status.status.success(),
        "the Git command runs after the mount back: {}",
        String::from_utf8_lossy(status.stderr.as_slice())
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the Git command mounted the clone back"
    );
    std::fs::write(slot.join("new-work.txt").as_path(), b"work after mount")
        .expect("a new uncommitted file");
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert_eq!(removed.status.code(), Some(1), "{said}");
    assert!(
        said.contains("holds an untracked file that no ignore rule covers"),
        "the refusal is the cleanliness one: {said}"
    );
    assert!(said.contains("new-work.txt"), "{said}");
    assert_eq!(
        std::fs::read(slot.join("new-work.txt").as_path()).expect("the file stands"),
        b"work after mount"
    );
    fixture.clear_one_slot(name);
}

#[test]
fn a_removal_refusing_after_moving_files_aside_names_the_kept_folder() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-refused";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    std::fs::write(slot.join("change.txt").as_path(), b"uncommitted work")
        .expect("a change in the clone");
    assert!(fixture.unmount(name), "the fixture unmounts the clone");
    std::fs::write(slot.join("notes.txt").as_path(), b"bare folder file")
        .expect("a person's file in the bare folder");
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert_eq!(removed.status.code(), Some(1), "{said}");
    let kept: PathBuf = the_kept_folder_named_in(&fixture, &said);
    assert_eq!(
        std::fs::read(kept.join("notes.txt").as_path()).expect("the moved file is kept"),
        b"bare folder file"
    );
    assert_eq!(
        std::fs::read(slot.join("change.txt").as_path()).expect("the clone's change stands"),
        b"uncommitted work"
    );
    fixture.clear_one_slot(name);
}

/// What:
///  A removal whose real plan has the given head after the pool destroyed the clone,
///  and no dataset stands,
///  finishes without force and takes the slot,
///  the registration and the records with it.
/// Why:
///  A run killed after the pool destroyed the clone and before the plan says gone leaves the plan's head as requested;
///  the unknown head is the one word changed on that same real plan,
///  so the removal proves the clone gone from the pool and resumes instead of refusing as unmounted.
fn a_removal_of_a_plan_whose_clone_is_gone_finishes(
    name: &str,
    head: HeadWord,
) {
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let record = fixture.binding(name).expect("the add wrote its binding");
    let clone: String = fixture.clone(name);
    assert!(fixture.unmount(name), "the fixture unmounts the clone");
    let slot: PathBuf = fixture.slot(name);
    let _killed = a_wrapper_killed_at(
        &fixture,
        "after-head-destroy",
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    assert!(
        !fixture.dataset_stands(clone.as_str()),
        "the pool destroyed the clone"
    );
    let plan_path: PathBuf = the_real_plan_path(&fixture, &record);
    let plan_text: String =
        std::fs::read_to_string(plan_path.as_path()).expect("the real removal wrote its plan");
    assert!(plan_text.contains("head=requested\n"), "{plan_text}");
    if head == HeadWord::Unknown {
        let changed: String = plan_text.replacen("head=requested\n", "head=unknown\n", 1);
        assert_ne!(changed, plan_text);
        std::fs::write(plan_path.as_path(), changed).expect("the plan's head word changes");
    }
    let late: PathBuf = slot.join("late.txt");
    std::fs::write(late.as_path(), b"written after the clone went")
        .expect("a person's file written into the bare slot after the clone went");
    let removed = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "worktree",
            "remove",
            "--",
            slot.to_str().expect("a text path"),
        ],
    );
    let said: String = String::from_utf8_lossy(removed.stderr.as_slice()).into_owned();
    assert!(
        removed.status.success(),
        "the unforced removal finishes: {said}"
    );
    let kept: PathBuf = the_kept_folder_named_in(&fixture, &said);
    assert_eq!(
        std::fs::read(kept.join("late.txt").as_path()).expect("the late file is kept"),
        b"written after the clone went"
    );
    assert!(!slot.exists(), "the removal takes the slot folder: {said}");
    assert!(
        !fixture.common().join("worktrees").join(name).exists(),
        "the removal takes the Git registration: {said}"
    );
    assert!(
        fixture.binding(name).is_none(),
        "the removal takes the binding record: {said}"
    );
    assert!(!plan_path.exists(), "the removal takes the plan: {said}");
}

#[test]
fn a_removal_whose_requested_head_lost_its_clone_finishes_unforced() {
    if !guest() {
        return;
    }
    a_removal_of_a_plan_whose_clone_is_gone_finishes("slot-gone-requested", HeadWord::Requested);
}

#[test]
fn a_removal_whose_unknown_head_lost_its_clone_finishes_unforced() {
    if !guest() {
        return;
    }
    a_removal_of_a_plan_whose_clone_is_gone_finishes("slot-gone-unknown", HeadWord::Unknown);
}

#[test]
fn a_second_cancellation_moves_the_files_aside_and_mounts_the_clone_again() {
    if !guest() {
        return;
    }
    let (fixture, slot, _kept_file) = an_unmounted_clone_with_a_file("slot-entries-cancel");
    let name: &str = "slot-entries-cancel";
    let clone: String = fixture.clone(name);
    let unmount_request: String =
        format!("{DESIRED_STATE_PROPERTY}=v1:1a2b3c4d5e6f708192a3b4c5d6e7f809:unmount");
    let _set = fixture.zfs(&["set", unmount_request.as_str(), clone.as_str()]);
    let cancelled = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            "--",
            name,
        ],
    );
    let said: String = String::from_utf8_lossy(cancelled.stderr.as_slice()).into_owned();
    assert!(cancelled.status.success(), "{said}");
    let kept: PathBuf = the_kept_folder_named_in(&fixture, &said);
    assert_eq!(
        std::fs::read(kept.join("notes.txt").as_path()).expect("the file is kept"),
        b"keep these words"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stands mounted at its slot again: {said}"
    );
    fixture.clear_one_slot(name);
}

/// What:
///  A typed removal of a mounted clone with a commit only its detached `HEAD` names
///  refuses in the typed removal's words and keeps the clone and the worktree,
///  and `--force` removes both.
/// Why:
///  The real pool's bound route answers before Git does,
///  and the installed release destroyed that commit without a word;
///  this arm proves the same refusal and the forced way on beside the other real-pool removal arms.
#[test]
fn a_removal_of_a_mounted_clone_keeps_a_commit_only_its_detached_head_names() {
    if !guest() {
        return;
    }
    let name: &str = "slot-entries-git-work";
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let added = fixture.run_add(name);
    assert!(
        added.status.success(),
        "the add finishes: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    let slot: PathBuf = fixture.slot(name);
    let slot_text: &str = slot.to_str().expect("a text path");
    fixture.git(&["-C", slot_text, "checkout", "--quiet", "--detach"]);
    fixture.git(&[
        "-C",
        slot_text,
        "commit",
        "--quiet",
        "--allow-empty",
        "--message",
        "a commit only this clone names",
    ]);
    let commit: String = fixture
        .git(&["-C", slot_text, "rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let refused = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &["worktree", "remove", "--", slot_text],
    );
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert_eq!(refused.status.code(), Some(1), "{said}");
    assert!(
        said.contains("keeps Git work that a removal would destroy"),
        "the refusal is the typed removal's own: {said}"
    );
    assert!(
        said.contains(&commit[..12]),
        "the refusal names the commit: {said}"
    );
    assert!(
        slot.join("plain.txt").is_file(),
        "the worktree with its commit is still there: {said}"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone is still in the pool: {said}"
    );
    let forced = fixture.run_wrapper_at_with_handler(
        fixture.root.as_path(),
        &["worktree", "remove", "--force", "--", slot_text],
    );
    let forced_said: String = String::from_utf8_lossy(forced.stderr.as_slice()).into_owned();
    assert!(
        forced.status.success(),
        "the forced removal finishes: {forced_said}"
    );
    assert!(!slot.exists(), "the forced removal took the slot folder");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "the forced removal destroyed the clone"
    );
    fixture.clear_one_slot(name);
}

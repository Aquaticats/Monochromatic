//! Guest controls of the changes a person makes before a fill and of a whole clone recorded as cloned.
//! Each asserts that the person's edit stands or that the finished worktree is recorded as filled and usable.

use super::{
    COMMAND_CEILING,
    Fixture,
    PROOF_RETRY_BASE,
    PROOF_RETRY_FILE,
    guest,
    output_of_the_started_child,
    output_of_within_bound,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::os::unix::process::ExitStatusExt as _;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
};

/// The release file the held-fill controls use.
const HELD_FILL_RELEASE: &str = "/root/zfs-claims-held-fill-release";

/// Mount one clone with the kernel's mount at the slot,
/// unless it already stands there.
pub(super) fn mount_the_clone(
    fixture: &Fixture,
    slot: &std::path::Path,
    clone: &str,
) {
    if fixture.mounted_at(slot) {
        return;
    }
    let mut command: std::process::Command = std::process::Command::new("/usr/bin/mount");
    command
        .args(["-t", "zfs", "-o", "nosuid,nodev", clone])
        .arg(slot);
    let output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the mount runs within the command ceiling");
    assert!(
        output.status.success(),
        "the clone {clone} mounts at {}: {}",
        slot.display(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// The worktree's file is the bytes its own `HEAD` commit holds,
/// and its status is clean.
fn assert_the_slot_is_its_head(
    fixture: &Fixture,
    name: &str,
) {
    let file: PathBuf = fixture.slot(name).join(PROOF_RETRY_FILE);
    let holds: Vec<u8> = std::fs::read(file).expect("the worktree's file");
    assert_eq!(
        holds, PROOF_RETRY_BASE,
        "the worktree holds the commit the add asked for"
    );
    assert_eq!(
        holds,
        fixture.slot_file_at_head(name, PROOF_RETRY_FILE),
        "the worktree's file is what its HEAD commit holds"
    );
    assert_eq!(
        fixture.porcelain(name),
        "",
        "the slot's git status is clean"
    );
}

/// Remove stale release files for one arm.
fn a_release(path: &str) -> PathBuf {
    let release: PathBuf = PathBuf::from(path);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    return release;
}

/// Kill one add after its exchange removed the capture.
fn kill_after_the_exchange_removed_the_capture(
    fixture: &Fixture,
    name: &str,
) {
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut command: Command = fixture.add_command(name, Some("capture-removed"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the switch killed the add after the exchange removed its capture"
    );
}

/// Leave a held clone whose fill was killed,
/// after its leave-outs step or at the later step `kill_at` names.
fn kill_a_held_copies_fill(
    fixture: &Fixture,
    name: &str,
    kill_at: Option<&str>,
) -> Child {
    let _old = fixture.root_half_without_the_request();
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let release: PathBuf = a_release(HELD_FILL_RELEASE);
    let mut command: Command = fixture.add_command(name, None);
    let holds: String = match kill_at {
        Some(later) => format!("capture,proof,{later}"),
        None => String::from("capture,proof,leave-outs"),
    };
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", holds.as_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    let mut child: Child = spawn_owned(&mut command).expect("the add starts");
    let first: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    // Each held fill commits other bytes: a second one of the same test would find nothing to commit.
    let changed: String = format!(
        "written between the capture and the snapshot for the held fill of {name}, {holds}\n"
    );
    fixture.save_and_commit_the_proof_retry_file(
        changed.as_bytes(),
        "write between capture and snapshot for the held fill arm",
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the capture hold");
    let second: String = fixture.serve_the_real_handler_until_the_next_hold(
        &child,
        release.as_path(),
        first.as_str(),
    );
    assert!(
        !second.is_empty(),
        "the add reached its proof hold after the mount"
    );
    let slot: PathBuf = fixture.slot(name);
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone is mounted at the slot when the holder starts"
    );
    let holder: Child = fixture.start_a_mount_namespace_holder(slot.as_path());
    assert!(
        Fixture::process_mounts_file(&holder, slot.as_path()),
        "the holder's namespace copies the clone's mount at the slot"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof hold");
    let third: String = fixture.serve_the_real_handler_until_the_next_hold(
        &child,
        release.as_path(),
        second.as_str(),
    );
    assert!(
        !third.is_empty(),
        "the held clone's fill reached its next hold after the proof"
    );
    child
        .kill()
        .expect("the held clone's fill is killed at its hold");
    let killed = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the held clone's fill was killed: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    assert!(
        fixture.home().join(format!("{name}.settle")).is_file(),
        "the killed held clone's fill left its settle marker"
    );
    return holder;
}

/// An edit saved while a repeated add compares the tree stands and the add refuses.
#[test]
fn a_persons_edit_during_a_repeated_adds_comparison_keeps_the_tree() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("claim-edit-compare"));
    let name: &str = "claim-edit-compare";
    fixture.clear_the_slot(name);
    fixture.prepare_the_real_handler();
    let mut killed_command: Command = fixture.add_command(name, Some("index"));
    let killed_child: Child = spawn_owned(&mut killed_command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&killed_child);
    let killed: std::process::Output = output_of_the_started_child(killed_child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    let release: PathBuf = a_release("/root/zfs-claims-edit-compare-release");
    let slot: PathBuf = fixture.slot(name);
    let mut resumed: Command = fixture.add_command(name, None);
    resumed
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "recovery-comparison")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut resumed).expect("the repeated add starts");
    let _waiting: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    let tracked: PathBuf = slot.join(PROOF_RETRY_FILE);
    let edited: &[u8] = b"edited during the comparison\n";
    std::fs::write(tracked.as_path(), edited).expect("the tracked edit saves");
    let added: PathBuf = slot.join("written-during-comparison.txt");
    let written: &[u8] = b"new file during the comparison\n";
    std::fs::write(added.as_path(), written).expect("the new file saves");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the comparison");
    fixture.serve_the_real_handler_until_end(&child);
    let finished = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the tracked edit stands"),
        edited,
        "the tracked edit stands after the repeated add answered ({:?}): {said}",
        finished.status.code()
    );
    assert_eq!(
        std::fs::read(added.as_path()).expect("the new file stands"),
        written,
        "the new file stands after the repeated add answered ({:?}): {said}",
        finished.status.code()
    );
    assert!(
        !finished.status.success(),
        "the repeated add refuses and keeps the tree instead of filling over the change: {said}"
    );
    fixture.clear_the_slot(name);
}

/// An edit in a held clone whose fill was killed stands and the add refuses.
#[test]
fn a_persons_edit_in_a_held_copies_resumed_fill_keeps_the_tree() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("claim-held-edit"));
    let name: &str = "claim-held-edit";
    let holder: Child = kill_a_held_copies_fill(&fixture, name, None);
    let slot: PathBuf = fixture.slot(name);
    let tracked: PathBuf = slot.join(PROOF_RETRY_FILE);
    let edited: &[u8] = b"edited in the half-filled held clone\n";
    std::fs::write(tracked.as_path(), edited).expect("the edit saves");
    let added: PathBuf = slot.join("written-in-held-fill.txt");
    let written: &[u8] = b"new file in the half-filled held clone\n";
    std::fs::write(added.as_path(), written).expect("the new file saves");
    let finished = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the tracked edit stands"),
        edited,
        "the tracked edit stands after the resumed held fill answered ({:?}): {said}",
        finished.status.code()
    );
    assert_eq!(
        std::fs::read(added.as_path()).expect("the new file stands"),
        written,
        "the new file stands after the resumed held fill answered ({:?}): {said}",
        finished.status.code()
    );
    assert!(
        !finished.status.success(),
        "the resumed held fill refuses and keeps the changed tree: {said}"
    );
    assert!(
        said.contains("the add cannot prove that the worktree"),
        "the resumed held fill refuses because the tree cannot be proved: {said}"
    );
    fixture.end_a_mount_namespace_holder(holder);
    fixture.clear_the_slot(name);
}

/// A held clone whose fill was killed and nobody changed is finished by the same add.
#[test]
fn an_unchanged_held_copies_killed_fill_is_finished() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("claim-held-unchanged"));
    let name: &str = "claim-held-unchanged";
    let holder: Child = kill_a_held_copies_fill(&fixture, name, None);
    let finished = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    assert!(
        finished.status.success(),
        "the unchanged half-filled held clone is finished by the same add: {said}"
    );
    let record = fixture
        .binding(name)
        .expect("the finished add has a binding");
    assert_eq!(
        record.phase,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase::Filled,
        "the finished held clone is recorded as filled"
    );
    assert_the_slot_is_its_head(&fixture, name);
    fixture.end_a_mount_namespace_holder(holder);
    fixture.clear_the_slot(name);
}

/// A held clone whose fill was killed around the exchange of its `.git` is finished by the same add:
/// what the exchange left stands in no fresh copy,
/// so a comparison there would call a whole worktree changed.
#[test]
fn a_held_copies_fill_killed_around_the_exchange_is_finished() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("claim-held-exchange"));
    let name: &str = "claim-held-exchange";
    for step in ["trash-entry", "exchange"] {
        let holder: Child = kill_a_held_copies_fill(&fixture, name, Some(step));
        let finished = fixture.run_add_with_the_real_handler(name);
        let said: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
        assert!(
            finished.status.success(),
            "the held clone killed at {step} is finished by the same add: {said}"
        );
        assert_eq!(
            fixture
                .binding(name)
                .expect("the finished add has a binding")
                .phase,
            git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase::Filled,
            "the held clone killed at {step} is recorded as filled"
        );
        assert_the_slot_is_its_head(&fixture, name);
        fixture.end_a_mount_namespace_holder(holder);
        fixture.clear_the_slot(name);
    }
}

/// A whole exchanged worktree recorded `cloned` is not destroyed after a person's edit.
#[test]
fn a_whole_worktree_recorded_cloned_keeps_a_persons_edit() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("claim-cloned-edit"));
    let name: &str = "claim-cloned-edit";
    kill_after_the_exchange_removed_the_capture(&fixture, name);
    let slot: PathBuf = fixture.slot(name);
    let written: PathBuf = slot.join("kept-work.txt");
    let bytes: &[u8] = b"written after the exchange\n";
    std::fs::write(written.as_path(), bytes).expect("the person's file");
    assert!(fixture.unmount(name), "the clone was mounted");
    fixture.select_recovery_program();
    let release: PathBuf = a_release("/root/zfs-claims-cloned-edit-release");
    let asked = fixture.a_command_that_wakes_the_service_while_nothing_mounts(
        "cloned-recorded",
        release.as_path(),
    );
    assert!(asked.status.success());
    fixture.wait_without_serving_the_handler("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    assert_eq!(
        fixture
            .binding(name)
            .expect("the unfinished record stands")
            .phase
            .word(),
        "cloned",
        "the try wrote the cloned phase for the unmounted clone"
    );
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the clone stays unmounted before the resumed add"
    );
    let resumed = fixture.run_add_while_nothing_mounts(name);
    let said: String = String::from_utf8_lossy(resumed.stderr.as_slice()).into_owned();
    let clone: String = fixture.clone(name);
    assert!(
        fixture.dataset_stands(clone.as_str()),
        "the exchanged clone stands after the add answered ({:?}): {said}",
        resumed.status.code()
    );
    mount_the_clone(&fixture, slot.as_path(), clone.as_str());
    assert_eq!(
        std::fs::read(written.as_path()).expect("the person's file stands"),
        bytes,
        "the add destroyed no file the person wrote ({:?}): {said}",
        resumed.status.code()
    );
    assert!(
        !resumed.status.success(),
        "the resumed add refuses and keeps the exchanged clone: {said}"
    );
    assert!(
        said.contains("already whole") && said.contains("mount --types zfs"),
        "the refusal says that the worktree is whole and how to reach it again: {said}"
    );
    let mounted = fixture.run_add(name);
    let told: String = String::from_utf8_lossy(mounted.stderr.as_slice()).into_owned();
    assert!(
        !mounted.status.success()
            && told.contains("already whole")
            && !told.contains("mount --types zfs"),
        "a mounted worktree needs only the Git command inside it: {told}"
    );
    let status = fixture.run_wrapper_at_with_handler(slot.as_path(), &["status", "--porcelain"]);
    assert!(
        status.status.success(),
        "the Git command the refusal names succeeds: {}",
        String::from_utf8_lossy(status.stderr.as_slice())
    );
    assert_eq!(
        fixture
            .binding(name)
            .expect("the finished add has a binding")
            .phase,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase::Filled,
        "the Git command the refusal names finishes the record"
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("the person's file stands"),
        bytes,
        "finishing the record keeps the person's file"
    );
    fixture.clear_the_slot(name);
}

/// A whole exchanged worktree recorded `cloned` is finished and usable after it is remounted.
#[test]
fn a_whole_worktree_recorded_cloned_is_recorded_filled() {
    if !guest() {
        return;
    }
    let mut fixture: Fixture = Fixture::prepare();
    let _restore = fixture.shared_restore(Some("claim-cloned-filled"));
    let name: &str = "claim-cloned-filled";
    kill_after_the_exchange_removed_the_capture(&fixture, name);
    assert!(fixture.unmount(name), "the clone was mounted");
    fixture.select_recovery_program();
    let release: PathBuf = a_release("/root/zfs-claims-cloned-filled-release");
    let asked = fixture.a_command_that_wakes_the_service_while_nothing_mounts(
        "cloned-recorded",
        release.as_path(),
    );
    assert!(asked.status.success());
    fixture.wait_without_serving_the_handler("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    assert_eq!(
        fixture
            .binding(name)
            .expect("the unfinished record stands")
            .phase
            .word(),
        "cloned",
        "the try wrote the cloned phase for the unmounted clone"
    );
    let clone: String = fixture.clone(name);
    let slot: PathBuf = fixture.slot(name);
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the clone stays unmounted until the control mounts it"
    );
    mount_the_clone(&fixture, slot.as_path(), clone.as_str());
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the held try");
    fixture.serve_the_real_handler_until("the end of the held try", &|| {
        let attempt: String = fixture.the_try_of(name);
        return attempt.contains("state=done") || attempt.contains("state=stays");
    });
    let status = fixture.run_wrapper_at_with_handler(slot.as_path(), &["status", "--porcelain"]);
    let said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    assert!(
        status.status.success(),
        "a command inside the whole worktree recorded cloned succeeds: {said}"
    );
    assert!(
        !said.contains("cannot be settled"),
        "the whole worktree is not refused as unsettled: {said}"
    );
    let record = fixture
        .binding(name)
        .expect("the finished add has a binding");
    assert_eq!(
        record.phase,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase::Filled,
        "the finished worktree is recorded as filled"
    );
    fixture.clear_the_slot(name);
}

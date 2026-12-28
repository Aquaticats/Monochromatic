//! Guest controls for files somebody writes into the new worktree while the add runs.
//! Each arm holds the add at the restoring step,
//! writes into the mounted clone,
//! releases the add and checks the bytes and the line naming them.

use super::*;

fn hold_at_restore(
    fixture: &Fixture,
    name: &str,
    release: &Path,
) -> (std::process::Child, std::process::Command) {
    let _stale: std::io::Result<()> = std::fs::remove_file(release);
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "restore")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String = fixture.serve_the_real_handler_until_the_next_hold(&child, release, "");
    return (child, command);
}

#[test]
fn a_tracked_file_edited_at_the_restore_keeps_its_bytes() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-edit";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-edit-release");
    let (child, _command) = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let edited: &[u8] = b"edited at restore\n";
    std::fs::write(slot.join("plain.txt"), edited).expect("the edit is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).ok().as_deref(),
        Some(edited),
        "the edit survives the restore: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("plain.txt"), "{stderr}");
    assert!(stderr.contains("kept in place"), "{stderr}");
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_tracked_file_removed_at_the_restore_stays_removed() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-remove";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-remove-release");
    let (child, _command) = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    std::fs::remove_file(slot.join("plain.txt")).expect("the file is removed");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    assert!(
        !slot.join("plain.txt").exists(),
        "the removal survives the restore: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("plain.txt"), "{stderr}");
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_new_file_whose_name_the_commit_has_keeps_its_bytes() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let base: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    std::fs::write(fixture.root.join("added.txt"), b"from commit\n").expect("the added file");
    fixture.git(&["add", "--", "added.txt"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "adds a file",
        "--",
        "added.txt",
    ]);
    let target: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    fixture.git(&["reset", "--hard", base.as_str()]);
    let name: &str = "kept-new";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-new-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let mut command: Command = fixture.add_command_at(name, Some(target.as_str()));
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "restore")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    let slot: PathBuf = fixture.slot(name);
    let made: &[u8] = b"written before the add wrote it\n";
    std::fs::write(slot.join("added.txt"), made).expect("the new file is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    assert_eq!(
        std::fs::read(slot.join("added.txt")).ok().as_deref(),
        Some(made),
        "the new file keeps its bytes: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_file_the_commit_does_not_change_keeps_an_edit_at_the_restore() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let base: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    std::fs::write(fixture.root.join("other.txt"), b"other\n").expect("the other file");
    fixture.git(&["add", "--", "other.txt"]);
    fixture.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--quiet",
        "-m",
        "adds another file",
        "--",
        "other.txt",
    ]);
    let target: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    fixture.git(&["reset", "--hard", base.as_str()]);
    let name: &str = "kept-unchanged";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-unchanged-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let mut command: Command = fixture.add_command_at(name, Some(target.as_str()));
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "restore")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    let slot: PathBuf = fixture.slot(name);
    let edited: &[u8] = b"edited on an unchanged path\n";
    std::fs::write(slot.join("plain.txt"), edited).expect("the edit is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).ok().as_deref(),
        Some(edited),
        "the edit keeps its bytes: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn an_add_killed_at_the_restore_keeps_the_edit_when_repeated() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-repeat";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-repeat-release");
    let (mut child, _command) = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let edited: &[u8] = b"edited before the kill\n";
    std::fs::write(slot.join("plain.txt"), edited).expect("the edit is saved");
    child.kill().expect("the add is killed");
    let _status = child.wait();
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let output: Output = fixture.run_add(name);
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).ok().as_deref(),
        Some(edited),
        "the edit survives the repeated add: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    fixture.clear_the_slot(name);
    restore.forget();
}

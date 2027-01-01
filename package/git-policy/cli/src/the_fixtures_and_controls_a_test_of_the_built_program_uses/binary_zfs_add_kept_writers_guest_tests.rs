//! Guest controls for files somebody writes into the new worktree while the add runs.
//! Each arm holds the add at the restoring step,
//! writes into the mounted clone,
//! releases the add and checks the bytes and the line naming them.

use super::*;

/// Hold one add at the restoring step until `release` stands.
fn hold_at_restore(
    fixture: &Fixture,
    name: &str,
    release: &Path,
) -> Child {
    let _stale: std::io::Result<()> = std::fs::remove_file(release);
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "restore")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String = fixture.serve_the_real_handler_until_the_next_hold(&child, release, "");
    return child;
}

/// Hold one add at the leave-out step until `release` stands.
fn hold_at_leave_outs(
    fixture: &Fixture,
    name: &str,
    release: &Path,
) -> Child {
    let _stale: std::io::Result<()> = std::fs::remove_file(release);
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "leave-outs")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String = fixture.serve_the_real_handler_until_the_next_hold(&child, release, "");
    return child;
}

/// Hold one add at the proof step until `release` stands.
fn hold_at_proof(
    fixture: &Fixture,
    name: &str,
    release: &Path,
) -> Child {
    let _stale: std::io::Result<()> = std::fs::remove_file(release);
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "proof")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String = fixture.serve_the_real_handler_until_the_next_hold(&child, release, "");
    return child;
}

/// The path a line of the add names as where the person's bytes are.
fn kept_path_in(
    stderr: &str,
    shown: &str,
) -> Option<String> {
    for line in stderr.lines() {
        if !line.contains(shown) || !line.contains("yours is at ") {
            continue;
        }
        let Some(at) = line.find("yours is at ") else {
            continue;
        };
        let start: usize = at + "yours is at ".len();
        let rest: &str = line[start..].trim_end_matches('.');
        return Some(String::from(rest));
    }
    return None;
}

#[test]
fn a_tracked_file_edited_at_the_restore_is_set_aside_and_named() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-edit";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-edit-release");
    let child: Child = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let edited: &[u8] = b"edited at restore\n";
    std::fs::write(slot.join("plain.txt"), edited).expect("the edit is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).ok().as_deref(),
        Some(b"plain\n".as_slice()),
        "the commit's version stands there now: {stderr}"
    );
    assert!(
        stderr.contains("written while the worktree was still being made"),
        "{stderr}"
    );
    let kept: String = kept_path_in(&stderr, "plain.txt")
        .expect("the line names plain.txt and where its bytes are");
    assert_eq!(std::fs::read(kept.as_str()).ok().as_deref(), Some(edited));
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_tracked_write_before_the_proof_is_set_aside_and_named() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-before-proof";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-before-proof-release");
    let child: Child = hold_at_proof(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let edited: &[u8] = b"edited after the snapshot and before the proof\n";
    std::fs::write(slot.join("plain.txt"), edited).expect("the edit is saved");
    let added: &[u8] = b"added after the snapshot and before the proof\n";
    std::fs::write(slot.join("before-proof-new.txt"), added).expect("the new file is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !stderr.contains("the frozen proof refused"),
        "the clone cut from the snapshot is not compared with it: {stderr}"
    );
    let timing: String = fixture.timing_record_line(name);
    assert!(
        !timing.contains("\"zfsProof\""),
        "the add ran no frozen proof step: {timing}"
    );
    assert_eq!(
        std::fs::read(slot.join("plain.txt")).ok().as_deref(),
        Some(b"plain\n".as_slice()),
        "the commit's version stands there now: {stderr}"
    );
    assert!(
        !slot.join("before-proof-new.txt").exists(),
        "the commit's tree stands there now: {stderr}"
    );
    assert!(
        stderr.contains("written while the worktree was still being made"),
        "the fill's own step notices and names the writes: {stderr}"
    );
    let kept: String = kept_path_in(&stderr, "plain.txt")
        .expect("the line names plain.txt and where its bytes are");
    assert_eq!(std::fs::read(kept.as_str()).ok().as_deref(), Some(edited));
    let kept_new: String = kept_path_in(&stderr, "before-proof-new.txt")
        .expect("the line names before-proof-new.txt and where its bytes are");
    assert_eq!(
        std::fs::read(kept_new.as_str()).ok().as_deref(),
        Some(added)
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_tracked_file_replaced_by_an_outside_link_keeps_the_target() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-link";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let outside: PathBuf = PathBuf::from("/root/zfs-kept-outside-target");
    std::fs::write(outside.as_path(), b"outside\n").expect("the target is saved");
    let release: PathBuf = PathBuf::from("/root/zfs-kept-link-release");
    let child: Child = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    std::fs::remove_file(slot.join("plain.txt")).expect("the tracked file goes");
    std::os::unix::fs::symlink(outside.as_path(), slot.join("plain.txt"))
        .expect("the link is made");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert_eq!(
        std::fs::read(outside.as_path()).ok().as_deref(),
        Some(b"outside\n".as_slice()),
        "the link's target is untouched"
    );
    assert!(
        !std::fs::symlink_metadata(slot.join("plain.txt"))
            .expect("the commit file stands")
            .file_type()
            .is_symlink(),
        "the commit's regular file stands there now"
    );
    let kept: String = kept_path_in(&stderr, "plain.txt").expect("the line names plain.txt");
    let meta = std::fs::symlink_metadata(kept.as_str()).expect("the kept link stands");
    assert!(meta.file_type().is_symlink(), "the kept entry is the link");
    assert_eq!(
        std::fs::read_link(kept.as_str()).ok().as_deref(),
        Some(outside.as_path()),
        "the kept link points where it pointed"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _outside_gone: std::io::Result<()> = std::fs::remove_file(outside.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn an_untracked_new_file_at_the_restore_is_set_aside_and_named() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-new";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-new-release");
    let child: Child = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let mine: &[u8] = b"my new file\n";
    std::fs::write(slot.join("untracked-new.txt"), mine).expect("the new file is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !slot.join("untracked-new.txt").exists(),
        "the clean removed it"
    );
    let kept: String =
        kept_path_in(&stderr, "untracked-new.txt").expect("the line names the new file");
    assert_eq!(std::fs::read(kept.as_str()).ok().as_deref(), Some(mine));
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_new_file_whose_name_the_commit_has_keeps_its_bytes_in_the_trash() {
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
    let name: &str = "kept-named";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-named-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let mut command: Command = fixture.add_command_at(name, Some(target.as_str()));
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "restore")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    let slot: PathBuf = fixture.slot(name);
    let mine: &[u8] = b"mine before the add wrote it\n";
    std::fs::write(slot.join("added.txt"), mine).expect("the new file is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert_eq!(
        std::fs::read(slot.join("added.txt")).ok().as_deref(),
        Some(b"from commit\n".as_slice()),
        "the commit's version stands there now: {stderr}"
    );
    let kept: String = kept_path_in(&stderr, "added.txt").expect("the line names added.txt");
    assert_eq!(std::fs::read(kept.as_str()).ok().as_deref(), Some(mine));
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn an_executable_made_at_the_restore_keeps_its_mode() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-exec";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-exec-release");
    let child: Child = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let script: PathBuf = slot.join("run-me.sh");
    std::fs::write(script.as_path(), b"#!/bin/sh\necho hi\n").expect("the script is saved");
    std::fs::set_permissions(script.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the script is executable");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    let kept: String = kept_path_in(&stderr, "run-me.sh").expect("the line names the script");
    let mode: u32 = std::fs::symlink_metadata(kept.as_str())
        .expect("the kept script stands")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o755, "the executable bit is kept");
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_folder_made_at_the_restore_holds_an_ignored_file_and_a_new_file() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-folder";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let _ignored = write_ignored_node_modules(&fixture);
    let release: PathBuf = PathBuf::from("/root/zfs-kept-folder-release");
    let child: Child = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let ignored_file: PathBuf = slot.join("new-folder/node_modules/kept-ignored.txt");
    std::fs::create_dir_all(ignored_file.parent().expect("a parent")).expect("the folder");
    std::fs::write(
        ignored_file.as_path(),
        b"ignored
",
    )
    .expect("the ignored file");
    let notes: &[u8] = b"notes written while the add ran
";
    std::fs::write(slot.join("new-folder/notes.txt"), notes).expect("the new file");
    std::fs::write(
        release.as_path(),
        b"release
",
    )
    .expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !slot.join("new-folder/notes.txt").exists(),
        "the clean removed the new file after it was set aside: {stderr}"
    );
    assert_eq!(
        std::fs::read(ignored_file.as_path()).ok().as_deref(),
        Some(
            b"ignored
"
            .as_slice()
        ),
        "the ignored file stays in the worktree at its place"
    );
    let kept: String =
        kept_path_in(&stderr, "new-folder/notes.txt").expect("the line names new-folder/notes.txt");
    assert_eq!(std::fs::read(kept.as_str()).ok().as_deref(), Some(notes));
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn a_write_below_an_inherited_untracked_folder_is_set_aside_and_named() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-inherited";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let inherited_folder: PathBuf = fixture.root.join("inherited-folder");
    std::fs::create_dir_all(inherited_folder.as_path()).expect("the source folder");
    std::fs::write(inherited_folder.join("unchanged.txt"), b"unchanged\n")
        .expect("the unchanged source file");
    std::fs::write(inherited_folder.join("changed.txt"), b"from the source\n")
        .expect("the changed source file");
    let release: PathBuf = PathBuf::from("/root/zfs-kept-inherited-release");
    let child: Child = hold_at_restore(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let new_bytes: &[u8] = b"my new file below an inherited folder\n";
    let changed_bytes: &[u8] = b"my edit of an inherited file\n";
    std::fs::write(slot.join("inherited-folder/new.txt"), new_bytes)
        .expect("the new file is saved");
    std::fs::write(slot.join("inherited-folder/changed.txt"), changed_bytes)
        .expect("the inherited edit is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !slot.join("inherited-folder/new.txt").exists(),
        "the clean removed the new file after it was set aside: {stderr}"
    );
    assert!(
        !slot.join("inherited-folder/changed.txt").exists(),
        "the clean removed the changed file after it was set aside: {stderr}"
    );
    assert!(
        !slot.join("inherited-folder/unchanged.txt").exists(),
        "the unchanged inherited file is removed by the clean: {stderr}"
    );
    let kept_new: String =
        kept_path_in(&stderr, "inherited-folder/new.txt").expect("the line names the new file");
    assert_eq!(
        std::fs::read(kept_new.as_str()).ok().as_deref(),
        Some(new_bytes)
    );
    let kept_changed: String = kept_path_in(&stderr, "inherited-folder/changed.txt")
        .expect("the line names the changed file");
    assert_eq!(
        std::fs::read(kept_changed.as_str()).ok().as_deref(),
        Some(changed_bytes)
    );
    assert!(
        kept_path_in(&stderr, "unchanged.txt").is_none(),
        "an unchanged inherited file is not set aside: {stderr}"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _folder_gone: std::io::Result<()> = std::fs::remove_dir_all(inherited_folder.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

#[test]
fn an_ordinary_add_with_source_changes_prints_nothing_and_sets_nothing_aside() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-clean";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    std::fs::write(fixture.root.join("second.txt"), b"source edit\n")
        .expect("the source change is saved");
    let output: Output = fixture.run_add(name);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !stderr.contains("written while the worktree was still being made"),
        "an ordinary add prints no kept line: {stderr}"
    );
    assert_eq!(
        std::fs::read(fixture.slot(name).join("second.txt"))
            .ok()
            .as_deref(),
        Some(b"second\n".as_slice()),
        "the commit's version stands there"
    );
    fixture.git(&["checkout", "--", "second.txt"]);
    let _gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join("source-new.txt"));
    fixture.clear_the_slot(name);
    restore.forget();
}

/// A file the main checkout holds at the snapshot that its earlier untracked listing did not name
/// came from the snapshot and is never recorded as a writer's.
/// Why:
///  The issue of 2026-12-31 met the fill moving such a document into the trash as a writer's,
///  and the finished worktree could not be removed with that one entry kept.
#[test]
fn an_untracked_file_written_after_the_listing_and_before_the_snapshot_is_not_set_aside() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-before-snapshot";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let late: &str = "notes-from-source.txt";
    let _old_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join(late));
    let release: PathBuf = PathBuf::from("/root/zfs-kept-before-snapshot-release");
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", "before-snapshot")
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    let _held: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    let mine: &[u8] = b"written after the listing\n";
    std::fs::write(fixture.root.join(late), mine).expect("the late file is saved");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !stderr.contains("written while the worktree was still being made"),
        "the file came from the snapshot and is nobody's write: {stderr}"
    );
    let slot: PathBuf = fixture.slot(name);
    assert!(
        !slot.join(late).exists(),
        "the clean removed the file from the new worktree: {stderr}"
    );
    assert_eq!(
        std::fs::read(fixture.root.join(late)).ok().as_deref(),
        Some(mine),
        "the main checkout keeps the file"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    let mut removal: Command = fixture.remove_command(name);
    let removal_child: Child = spawn_owned(&mut removal).expect("the removal starts");
    fixture.serve_the_real_handler_until_end(&removal_child);
    let removed: Output = output_of_the_started_child(removal_child);
    let removed_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(removed.stdout.as_slice()),
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(
        removed.status.success(),
        "the finished worktree removes: {removed_said}"
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _late_gone: std::io::Result<()> = std::fs::remove_file(fixture.root.join(late));
    fixture.clear_the_slot(name);
    restore.forget();
}

/// A file,
/// a folder and a file inside an untracked folder the clone's questions named,
/// each written after those questions and before the clean,
/// are set aside and named.
/// Why:
///  The ZFS add asks the clone's questions before the leave-out and reuses them at the restore;
///  a writer during that window is still kept and named.
#[test]
fn a_file_a_folder_and_a_file_below_an_untracked_folder_written_after_the_leave_outs_are_set_aside_and_named()
 {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "kept-after-leave-outs";
    let restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    let inherited_folder: PathBuf = fixture.root.join("inherited-folder");
    std::fs::create_dir_all(inherited_folder.as_path()).expect("the source folder");
    std::fs::write(inherited_folder.join("from-source.txt"), b"from source\n")
        .expect("the source file");
    let release: PathBuf = PathBuf::from("/root/zfs-kept-after-leave-outs-release");
    let child: Child = hold_at_leave_outs(&fixture, name, release.as_path());
    let slot: PathBuf = fixture.slot(name);
    let file_bytes: &[u8] = b"late file\n";
    let folder_bytes: &[u8] = b"late folder file\n";
    let inside_bytes: &[u8] = b"late file inside the listed folder\n";
    std::fs::write(slot.join("late-file.txt"), file_bytes).expect("the late file");
    std::fs::create_dir_all(slot.join("late-folder")).expect("the late folder");
    std::fs::write(slot.join("late-folder/notes.txt"), folder_bytes)
        .expect("the late folder's file");
    std::fs::write(slot.join("inherited-folder/late.txt"), inside_bytes)
        .expect("the late file in the listed folder");
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add succeeds: {stderr}");
    assert!(
        !slot.join("late-file.txt").exists(),
        "the late file is moved: {stderr}"
    );
    assert!(
        !slot.join("late-folder").exists(),
        "the late folder is moved: {stderr}"
    );
    assert!(
        !slot.join("inherited-folder/late.txt").exists(),
        "the late file in the listed folder is moved: {stderr}"
    );
    let kept_file: String =
        kept_path_in(&stderr, "late-file.txt").expect("the line names late-file.txt");
    assert_eq!(
        std::fs::read(kept_file.as_str()).ok().as_deref(),
        Some(file_bytes)
    );
    let kept_folder: String =
        kept_path_in(&stderr, "late-folder").expect("the line names late-folder");
    assert_eq!(
        std::fs::read(PathBuf::from(kept_folder).join("notes.txt"))
            .ok()
            .as_deref(),
        Some(folder_bytes)
    );
    let kept_inside: String = kept_path_in(&stderr, "inherited-folder/late.txt")
        .expect("the line names inherited-folder/late.txt");
    assert_eq!(
        std::fs::read(kept_inside.as_str()).ok().as_deref(),
        Some(inside_bytes)
    );
    let _release_gone: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _folder_gone: std::io::Result<()> = std::fs::remove_dir_all(inherited_folder.as_path());
    fixture.clear_the_slot(name);
    restore.forget();
}

//! Guest controls of the settle that destroys a clone nobody wrote into without comparing it.
//! The checkout's write log is opened by an `fsync` before each add,
//! so a fresh clone of its snapshot counts written space although nobody touched it
//! (`package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`).
//! The refusal that makes an add start again is a commit on the main checkout between the capture and the snapshot.

use super::*;

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE;

/// The holds' release file of these controls.
const RELEASE: &str = "/root/zfs-untouched-clone-release";

/// How the settle of an add is to answer whether a clone ZFS wrote into was changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Asking {
    /// The pool is asked for the objects it rewrote,
    /// which root may ask.
    ThePool,
    /// The pool is not asked,
    /// and every entry's change time is walked,
    /// as for an account without the permission.
    TheWalk,
}

/// The switch that makes a test build's add not ask the pool.
const NO_OBJECT_LIST_SWITCH: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_ASKS_NO_OBJECT_LIST";

/// Access times off for the checkout and the clones made of it,
/// as long as the value lives.
/// The owner's datasets have them off;
/// with them on,
/// the proof's own reads write access times into the clone.
struct AccessTimesOff(Fixture);

impl AccessTimesOff {
    fn of(fixture: &Fixture) -> AccessTimesOff {
        for dataset in [fixture.checkout(), fixture.container()] {
            fixture.zfs_ok(&["set", "atime=off", dataset.as_str()]);
        }
        return AccessTimesOff(<Fixture as Clone>::clone(fixture));
    }
}

impl Drop for AccessTimesOff {
    fn drop(&mut self) {
        for dataset in [self.0.checkout(), self.0.container()] {
            let _restored: Output = self.0.zfs(&["inherit", "atime", dataset.as_str()]);
        }
    }
}

/// Make one synchronous write in the checkout,
/// so the origin snapshot's write log header is not clean.
fn open_the_checkouts_write_log(fixture: &Fixture) {
    use std::io::Write as _;
    let mut probe: std::fs::File = std::fs::File::create(fixture.common().join("write-log-probe"))
        .expect("the probe file opens");
    probe
        .write_all(b"one synchronous write\n")
        .expect("the probe writes");
    probe.sync_all().expect("the probe reaches the write log");
}

/// The written space the add recorded for its new clone.
fn recorded_written_space(
    fixture: &Fixture,
    name: &str,
) -> u64 {
    let text: String =
        std::fs::read_to_string(fixture.home().join(format!("{name}.clone-written")))
            .expect("the add recorded what its new clone counts as written");
    return text
        .lines()
        .find_map(|line| return line.strip_prefix("written="))
        .and_then(|number| return number.parse().ok())
        .expect("the record holds a number");
}

/// The pool's history,
/// with the events the kernel logs for itself.
fn pool_history(fixture: &Fixture) -> String {
    let output: Output = fixture.openzfs("zpool", &["history", "-i", fixture.pool.as_str()]);
    assert!(output.status.success(), "zpool history answers");
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// What the pool logged after `before` was read,
/// found by `before`'s last line:
/// the history is a ring that drops its oldest lines,
/// so a length taken earlier points nowhere later.
fn logged_since(
    fixture: &Fixture,
    before: &str,
) -> String {
    let after: String = pool_history(fixture);
    // The answer ends with an empty line, and one line alone can be logged twice within its second.
    let lines: Vec<&str> = before.trim_end().lines().collect();
    let last: String = lines[lines.len().saturating_sub(3)..].join("\n");
    let (_older, since) = after
        .rsplit_once(last.as_str())
        .expect("the history still holds the last lines read before");
    return String::from(since);
}

/// The record of where the last add spent its time.
fn last_add_timing(fixture: &Fixture) -> String {
    let text: String = std::fs::read_to_string(fixture.common().join(ADD_TIMING_FILE))
        .expect("the add timing file reads");
    return String::from(text.lines().last().expect("the add wrote a timing record"));
}

/// One add held at the given steps,
/// each hold consumed so the next attempt waits again.
fn start_a_held_add(
    fixture: &Fixture,
    name: &str,
    holds: &str,
) -> (Child, PathBuf) {
    return start_a_held_add_asking(fixture, name, holds, Asking::ThePool);
}

fn start_a_held_add_asking(
    fixture: &Fixture,
    name: &str,
    holds: &str,
    asking: Asking,
) -> (Child, PathBuf) {
    let release: PathBuf = PathBuf::from(RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    fixture.prepare_repeated_capture(name);
    open_the_checkouts_write_log(fixture);
    let mut command: Command = fixture.add_command(name, None);
    command
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", holds)
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    if asking == Asking::TheWalk {
        command.env(NO_OBJECT_LIST_SWITCH, "1");
    }
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    return (child, release);
}

/// Commit on the main checkout at the capture hold and release the add up to its next hold.
fn commit_at_the_capture_hold(
    fixture: &Fixture,
    child: &Child,
    release: &Path,
) -> String {
    let held: String = wait_for_waiting_change(child, release, "");
    fixture.save_and_commit_the_proof_retry_file(
        b"committed while the add copied the checkout\n",
        "commit during the add",
    );
    std::fs::write(release, b"release\n").expect("the control releases the capture");
    return fixture.serve_the_real_handler_until_the_next_hold(child, release, held.as_str());
}

/// An add that has to start again destroys its untouched first clone without watching its folders or making a
/// second clone,
/// although ZFS counts written space in the clone since it made it.
#[test]
fn a_retry_destroys_a_clone_nobody_wrote_into_without_comparing_it() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some("untouched-retry"));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let (child, release) = start_a_held_add(&fixture, "untouched-retry", "capture,proof");
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let written: u64 = recorded_written_space(&fixture, "untouched-retry");
    println!("MEASUREMENT zfs-add untouched clone written={written}");
    assert_ne!(
        written, 0,
        "the control needs a clone that counts written space before anybody touched it"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let mut seen: String = at_proof;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add that started again failed: {said}"
    );
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "{said}"
    );
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    assert!(!said.contains("It is compared with"), "{said}");
    let timing: String = last_add_timing(&fixture);
    println!("MEASUREMENT zfs-add untouched settle timing {timing}");
    assert!(timing.contains("zfsProofUntouched"), "{timing}");
    assert!(
        !timing.contains("zfsProofWatch"),
        "no watch was set: {timing}"
    );
    assert!(
        !timing.contains("zfsProofCompare"),
        "nothing was compared: {timing}"
    );
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the settle: {since}"
    );
    assert!(
        !since.contains("cli-git-recovery-"),
        "no second clone was made: {since}"
    );
    assert_eq!(
        fixture.porcelain("untouched-retry"),
        "",
        "the worktree is clean"
    );
    fixture.clear_the_slot("untouched-retry");
    fixture.restore_the_proof_retry_file();
}

/// Write into the first clone while the add is held at `at`,
/// and require the settle to keep the clone,
/// its snapshot and the written bytes.
/// At `proof` the write is made before the settle reads anything;
/// at `untouched-before-unmount` it is made after the read of the mounted clone,
/// so only the read after the unmount can find it.
fn a_write_into_the_first_clone_keeps_it(
    name: &str,
    at: &str,
    file: &str,
    write: fn(&Path) -> Vec<u8>,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let holds: &str = match at {
        "proof" => "capture,proof",
        _later => "capture,proof,untouched-before-unmount",
    };
    let (child, release) = start_a_held_add(&fixture, name, holds);
    let mut held: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let written: u64 = recorded_written_space(&fixture, name);
    assert_ne!(
        written, 0,
        "the clone counts written space since it was made"
    );
    if at != "proof" {
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
        held = fixture.serve_the_real_handler_until_the_next_hold(
            &child,
            release.as_path(),
            held.as_str(),
        );
    }
    let slot: PathBuf = fixture.slot(name);
    let wrote: Vec<u8> = write(slot.join(file).as_path());
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    let again: Option<String> = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        held.as_str(),
    );
    assert_eq!(
        again, None,
        "the add started again, so it destroyed the clone somebody wrote into"
    );
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    println!(
        "MEASUREMENT zfs-add kept clone timing {}",
        last_add_timing(&fixture)
    );
    assert!(
        !output.status.success(),
        "the add destroyed a written clone: {said}"
    );
    assert!(said.contains("tree differs"), "{said}");
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stays mounted: {said}"
    );
    assert_eq!(
        std::fs::read(slot.join(file)).expect("the written file stands"),
        wrote,
        "{said}"
    );
    let record: BindingRecord = fixture.binding(name).expect("the binding stands");
    assert!(fixture.dataset_stands(fixture.clone(name).as_str()));
    assert!(fixture.snapshot_stands(record.origin_snapshot.as_str()));
    if at == "proof" {
        // A clone the read of the mounted clone already finds written into is never unmounted.
        let since: String = logged_since(&fixture, history_before.as_str());
        let own: String = format!("set {} (", fixture.clone(name));
        assert!(
            since.contains(own.as_str()),
            "the probe sees this clone: {since}"
        );
        assert!(
            !since
                .lines()
                .any(|line| return line.contains(own.as_str())
                    && line.trim_end().ends_with(":unmount")),
            "{since}"
        );
    }
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// A new file.
fn write_a_new_file(path: &Path) -> Vec<u8> {
    std::fs::write(path, b"a person's note\n").expect("the person's file");
    return b"a person's note\n".to_vec();
}

/// The same number of bytes,
/// every one changed.
fn overwrite_with_the_same_size(path: &Path) -> Vec<u8> {
    let replacement: Vec<u8> = std::fs::read(path)
        .expect("the file reads")
        .iter()
        .map(|byte| return !*byte)
        .collect();
    assert!(!replacement.is_empty(), "the file holds bytes to change");
    std::fs::write(path, replacement.as_slice()).expect("the overwrite");
    return replacement;
}

/// The same number of bytes,
/// changed through a shared mapping that is taken down without an `msync`.
fn overwrite_through_a_mapping(path: &Path) -> Vec<u8> {
    use std::os::fd::AsRawFd as _;
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .expect("the file opens");
    let replacement: Vec<u8> = std::fs::read(path)
        .expect("the file reads")
        .iter()
        .map(|byte| return !*byte)
        .collect();
    let length: usize = replacement.len();
    assert_ne!(length, 0, "the file holds bytes to change");
    // SAFETY: the mapping covers the file's own length of a descriptor open for reading and writing.
    let mapped: *mut libc::c_void = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            length,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            file.as_raw_fd(),
            0,
        )
    };
    assert_ne!(mapped, libc::MAP_FAILED, "the file maps");
    // SAFETY: the mapping is `length` bytes long, and so is the replacement.
    unsafe {
        std::ptr::copy_nonoverlapping(replacement.as_ptr(), mapped.cast::<u8>(), length);
        assert_eq!(libc::munmap(mapped, length), 0, "the mapping is taken down");
    }
    return replacement;
}

#[test]
fn a_file_written_into_the_first_clone_keeps_it() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-new-file",
        "proof",
        "person-note.txt",
        write_a_new_file,
    );
}

#[test]
fn a_same_sized_overwrite_in_the_first_clone_keeps_it() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-same-size",
        "proof",
        PROOF_RETRY_FILE,
        overwrite_with_the_same_size,
    );
}

#[test]
fn a_write_through_a_mapping_without_msync_keeps_the_first_clone() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-mapping",
        "proof",
        PROOF_RETRY_FILE,
        overwrite_through_a_mapping,
    );
}

#[test]
fn a_file_written_between_the_read_and_the_unmount_keeps_the_first_clone() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-late-file",
        "untouched-before-unmount",
        "person-note.txt",
        write_a_new_file,
    );
}

/// A snapshot somebody's timer took of the first clone does not end the add:
/// the settle destroys it with the clone and the add goes on.
#[test]
fn a_snapshot_of_the_first_clone_does_not_end_the_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-snapshot";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let (child, release) = start_a_held_add(&fixture, name, "capture,proof");
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_00:15:01_hourly",
        fixture.clone(name)
    );
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let mut seen: String = at_proof;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the snapshot ended the add: {said}"
    );
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// Stop one add at `step`,
/// run the next wrapper command and answer what it said,
/// having required it to roll the add back.
fn the_next_command_rolls_back_an_add_stopped_at(
    name: &str,
    step: &str,
) -> Option<(String, String)> {
    if !guest() {
        return None;
    }
    let mut fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    open_the_checkouts_write_log(&fixture);
    let mut command: Command = fixture.add_command(name, Some(step));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    assert_eq!(
        fixture
            .home()
            .join(format!("{name}.clone-written"))
            .exists(),
        step != "clone-made",
        "the record stands from the step after the clone was made"
    );
    fixture.select_recovery_program();
    let history_before: String = pool_history(&fixture);
    let next: Output =
        fixture.run_wrapper_at_with_handler(fixture.root.as_path(), &["status", "--porcelain"]);
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(next.status.success(), "{said}");
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    assert!(
        !fixture
            .home()
            .join(format!("{name}.clone-written"))
            .exists()
    );
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the rollback: {since}"
    );
    fixture.clear_the_slot(name);
    return Some((said, since));
}

/// An add killed between making its clone and recording what it counts as written leaves no record,
/// and the next command compares before it destroys.
#[test]
fn an_add_killed_before_it_recorded_the_new_clone_is_rolled_back_by_comparing() {
    let Some((said, history)) =
        the_next_command_rolls_back_an_add_stopped_at("untouched-killed-early", "clone-made")
    else {
        return;
    };
    assert!(
        said.contains("no record says what the first copy"),
        "{said}"
    );
    assert!(
        history.contains(":mount\n"),
        "the comparison mounts the clone: {history}"
    );
}

/// An add killed after the record is rolled back without mounting the clone at all.
#[test]
fn an_add_killed_after_it_recorded_the_new_clone_is_rolled_back_without_comparing() {
    let Some((said, history)) =
        the_next_command_rolls_back_an_add_stopped_at("untouched-killed-late", "clone")
    else {
        return;
    };
    assert!(!said.contains("It is compared with"), "{said}");
    assert!(!said.contains("no record says"), "{said}");
    assert!(!history.contains("cli-git-recovery-"), "{history}");
    assert!(
        !history.contains(":mount\n"),
        "no mount was asked for: {history}"
    );
}

/// An add killed after it asked for the mount leaves a request the root handler answers on its own.
/// The rollback waits for that mount before it asks about the clone,
/// so nothing mounts the clone behind its destroy,
/// and it destroys without comparing.
#[test]
fn a_rollback_waits_for_the_mount_a_killed_add_asked_for() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    let name: &str = "untouched-asked-mount";
    fixture.clear_the_slot(name);
    open_the_checkouts_write_log(&fixture);
    let mut command: Command = fixture.add_command(name, Some("mount-intent"));
    let killed: Output =
        output_of_the_started_child(spawn_owned(&mut command).expect("the add starts"));
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    assert!(
        !fixture.mounted_at(fixture.slot(name).as_path()),
        "nobody mounted the clone yet"
    );
    let release: PathBuf = PathBuf::from(RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut next: Command = fixture.add_command_runner();
    next.args(["status", "--porcelain"])
        .env(
            "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP",
            "untouched-before-unmount",
        )
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let child: Child = spawn_owned(&mut next).expect("the next command starts");
    let _held: String =
        fixture.serve_the_real_handler_until_the_next_hold(&child, release.as_path(), "");
    assert!(
        fixture.mounted_at(fixture.slot(name).as_path()),
        "the rollback waited for the mount the add asked for"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the rollback");
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "{said}");
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    assert!(!said.contains("It is compared with"), "{said}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    fixture.clear_the_slot(name);
}

/// A settle killed between its unmount and its destroy leaves the clone unmounted,
/// and the next add at the slot finishes the settle without comparing and makes the worktree.
#[test]
fn a_settle_killed_after_its_unmount_is_finished_by_the_next_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-killed-settle";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let (mut child, release) = start_a_held_add(&fixture, name, "capture,untouched-unmounted");
    let _at_unmounted: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    child.kill().expect("the held add is killed");
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    let slot: PathBuf = fixture.slot(name);
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the settle had unmounted the clone"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone still stands"
    );
    assert_eq!(
        fixture.binding(name).expect("the binding stands").phase,
        Phase::Settling
    );
    let next: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(
        next.status.success(),
        "the next add finishes the settle: {said}"
    );
    assert!(!said.contains("It is compared with"), "{said}");
    let timing: String = last_add_timing(&fixture);
    assert!(timing.contains("zfsProofUntouched"), "{timing}");
    assert!(!timing.contains("zfsProofCompare"), "{timing}");
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(!since.contains("cli-git-recovery-"), "{since}");
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// The service settles a clone whose worktree is gone and that nobody wrote into without mounting it,
/// and keeps one that somebody wrote into before the worktree went.
#[test]
fn the_service_destroys_an_untouched_gone_clone_without_mounting_it() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    let first: &str = "untouched-gone";
    fixture.clear_the_slot(first);
    open_the_checkouts_write_log(&fixture);
    let gone: ProofRefusedGoneClone =
        a_proof_refused_gone_clone_of_an_add_stopped_at(&fixture, first, false, "proof");
    assert_ne!(recorded_written_space(&fixture, first), 0);
    let history_before: String = pool_history(&fixture);
    let lines: Vec<String> = run_one_service_pass(&fixture);
    println!("service pass lines: {lines:?}");
    assert!(!fixture.dataset_stands(gone.clone.as_str()), "{lines:?}");
    assert!(fixture.binding(first).is_none(), "{lines:?}");
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the settle: {since}"
    );
    assert!(
        !since.contains("cli-git-settle-"),
        "the clone was never put at a private slot: {since}"
    );
    let second: &str = "untouched-gone-written";
    fixture.clear_the_slot(second);
    open_the_checkouts_write_log(&fixture);
    let kept: ProofRefusedGoneClone =
        a_proof_refused_gone_clone_of_an_add_stopped_at(&fixture, second, true, "proof");
    let kept_lines: Vec<String> = run_one_service_pass(&fixture);
    assert!(
        fixture.dataset_stands(kept.clone.as_str()),
        "{kept_lines:?}"
    );
    assert!(fixture.binding(second).is_some(), "{kept_lines:?}");
    for snapshot in &kept.snapshots {
        fixture.zfs_ok(&["destroy", snapshot.as_str()]);
    }
    fixture.clear_the_slot(second);
}

/// Serve the real handler until `child` ends,
/// with one pass for each clone that stands.
/// ZFS names the clone whose property changed in the event it raises.
/// Where a second clone stands,
/// the newest is not the one with a request waiting,
/// and a pass that names another clone is held once the handler's budget for the minute is spent.
fn serve_naming_every_clone(
    fixture: &Fixture,
    child: &Child,
) {
    let started: Instant = Instant::now();
    while !the_child_has_ended_without_reaping(child) {
        assert!(
            started.elapsed() < WAIT,
            "the command did not end before the bound"
        );
        let listed: Output = fixture.zfs(&[
            "list",
            "-H",
            "-o",
            "name",
            "-d",
            "1",
            "-t",
            "filesystem",
            fixture.container().as_str(),
        ]);
        for clone in String::from_utf8_lossy(listed.stdout.as_slice())
            .lines()
            .filter(|name| return *name != fixture.container())
        {
            fixture.run_the_real_handler_naming(Some(String::from(clone)));
        }
        std::thread::sleep(POLL);
    }
}

/// Run one wrapper command to its end while the handler answers for every clone.
fn run_naming_every_clone(
    fixture: &Fixture,
    arguments: &[&str],
) -> Output {
    let mut command: Command = fixture.add_command_runner();
    command.args(arguments);
    let child: Child = spawn_owned(&mut command).expect("the command starts");
    serve_naming_every_clone(fixture, &child);
    return output_of_the_started_child(child);
}

/// What one killed comparison leaves at a slot.
struct LeftComparison {
    /// The add's binding.
    record: BindingRecord,
    /// The comparison clone's dataset.
    second_clone: String,
}

/// The comparison clone's dataset name for one slot.
fn comparison_clone_of(
    fixture: &Fixture,
    name: &str,
) -> String {
    let digest = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(name.as_bytes());
    let hex: String = digest[..8]
        .iter()
        .map(|byte| return format!("{byte:02x}"))
        .collect();
    return format!("{}/cli-git-recovery-{hex}", fixture.container());
}

/// Kill an add once its clone is mounted,
/// run it again up to the second clone of its comparison and kill that too.
/// The add's clone is untouched,
/// and a second clone of its origin snapshot stands with its record.
fn leave_a_comparison_clone(
    fixture: &Fixture,
    name: &str,
) -> LeftComparison {
    fixture.clear_the_slot(name);
    open_the_checkouts_write_log(fixture);
    let mut command: Command = fixture.add_command(name, Some("mount"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "{}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let release: PathBuf = PathBuf::from(RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut resume: Command = fixture.add_command(name, None);
    resume
        .env(
            "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP",
            "recovery-compare-mounted",
        )
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let mut held: Child = spawn_owned(&mut resume).expect("the add resumes");
    let _waiting: String =
        fixture.serve_the_real_handler_until_the_next_hold(&held, release.as_path(), "");
    held.kill().expect("the comparing add is killed");
    let ended: Output = output_of_the_started_child(held);
    assert_eq!(ended.status.signal(), Some(libc::SIGKILL));
    let second_clone: String = comparison_clone_of(fixture, name);
    assert!(
        fixture.dataset_stands(second_clone.as_str()),
        "the killed comparison left its clone"
    );
    assert!(
        fixture
            .home()
            .join(format!("{name}.compare-clone"))
            .exists()
    );
    return LeftComparison {
        record: fixture
            .binding(name)
            .expect("the killed add left its binding"),
        second_clone,
    };
}

/// Unmount the add's clone and destroy it,
/// as a command leaves things that threw it away and could not destroy the snapshot.
fn destroy_the_adds_clone(
    fixture: &Fixture,
    name: &str,
) {
    let slot: PathBuf = fixture.slot(name);
    let mut unmount: Command = Command::new("/usr/bin/umount");
    unmount.arg(slot.as_path());
    let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
        .expect("the clone unmounts within the ceiling");
    assert!(unmounted.status.success(), "the add's clone unmounts");
    fixture.zfs_ok(&["destroy", fixture.clone(name).as_str()]);
}

/// Require that nothing of one thrown-away add is left.
fn nothing_is_left(
    fixture: &Fixture,
    name: &str,
    left: &LeftComparison,
    said: &str,
) {
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    assert!(
        !fixture.dataset_stands(left.second_clone.as_str()),
        "{said}"
    );
    assert!(
        !fixture.snapshot_stands(left.record.origin_snapshot.as_str()),
        "{said}"
    );
    assert!(
        !fixture
            .home()
            .join(format!("{name}.compare-clone"))
            .exists(),
        "{said}"
    );
    assert!(fixture.binding(name).is_none(), "{said}");
    assert_no_recovery_slot_or_handler_record(fixture);
}

/// Run `git status` after a killed comparison and require it to roll the whole add back.
fn the_next_command_clears_a_left_comparison(
    name: &str,
    clone_already_gone: bool,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    let left: LeftComparison = leave_a_comparison_clone(&fixture, name);
    if clone_already_gone {
        destroy_the_adds_clone(&fixture, name);
    }
    let next: Output = run_naming_every_clone(&fixture, &["status", "--porcelain"]);
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(next.status.success(), "{said}");
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    nothing_is_left(&fixture, name, &left, said.as_str());
    fixture.clear_the_slot(name);
}

#[test]
fn the_rollback_of_an_untouched_clone_clears_a_left_comparison_clone() {
    the_next_command_clears_a_left_comparison("left-compare-rollback", false);
}

#[test]
fn the_next_command_ends_an_add_whose_clone_went_before_its_comparison_clone() {
    the_next_command_clears_a_left_comparison("left-compare-clone-gone", true);
}

/// Leave the record at the proof settle a refused add stands in,
/// run the add again and require the settle to clear the left comparison clone.
/// With a marker that names a retry the retry settle runs,
/// and with none the fallback.
fn a_proof_settle_clears_a_left_comparison(
    name: &str,
    marker: Option<&str>,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let left: LeftComparison = leave_a_comparison_clone(&fixture, name);
    let mut record: BindingRecord = left.record.clone();
    record.phase = Phase::Settling;
    record.settle_reason = Some(SettleReason::Proof);
    std::fs::write(
        fixture.home().join(format!("{name}.binding")),
        record.encode(),
    )
    .expect("the changed binding writes");
    if let Some(next) = marker {
        let path: PathBuf = fixture.home().join(format!("{name}.settle"));
        std::fs::write(
            path.as_path(),
            format!(
                "nonce={}\nnext={next}\nattempt=1\nreason=a killed settle\n",
                record.nonce.as_str()
            ),
        )
        .expect("the settle marker writes");
        std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o600))
            .expect("the marker mode");
    }
    let slot: PathBuf = fixture.slot(name);
    let output: Output = run_naming_every_clone(
        &fixture,
        &["worktree", "add", slot.to_str().expect("a text path")],
    );
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "{said}");
    assert!(
        !fixture.dataset_stands(left.second_clone.as_str()),
        "{said}"
    );
    if marker.is_none() {
        assert!(
            !fixture.snapshot_stands(left.record.origin_snapshot.as_str()),
            "{said}"
        );
    } else {
        // The retry takes its new snapshot under the same name, so a new identity shows the old one went.
        let made_again: BindingRecord = fixture.binding(name).expect("the retried add's binding");
        assert_ne!(
            made_again.origin_snapshot_guid, left.record.origin_snapshot_guid,
            "{said}"
        );
    }
    assert!(
        !fixture
            .home()
            .join(format!("{name}.compare-clone"))
            .exists(),
        "{said}"
    );
    assert_no_recovery_slot_or_handler_record(&fixture);
    fixture.clear_the_slot(name);
}

#[test]
fn the_retry_settle_clears_a_left_comparison_clone() {
    a_proof_settle_clears_a_left_comparison("left-compare-retry", Some("retry"));
}

#[test]
fn the_fallback_clears_a_left_comparison_clone() {
    a_proof_settle_clears_a_left_comparison("left-compare-fallback", None);
}

/// The service settles a clone whose worktree is gone while a comparison clone of its origin snapshot stands,
/// both while the add's clone stands and after it went.
#[test]
fn the_gone_clone_settle_clears_a_left_comparison_clone() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    for (name, clone_already_gone) in [
        ("left-compare-gone", false),
        ("left-compare-gone-late", true),
    ] {
        let left: LeftComparison = leave_a_comparison_clone(&fixture, name);
        let slot: PathBuf = fixture.slot(name);
        if clone_already_gone {
            destroy_the_adds_clone(&fixture, name);
        } else {
            let mut unmount: Command = Command::new("/usr/bin/umount");
            unmount.arg(slot.as_path());
            let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
                .expect("the clone unmounts within the ceiling");
            assert!(unmounted.status.success(), "the add's clone unmounts");
        }
        std::fs::remove_dir_all(slot.as_path()).expect("the worktree folder is gone");
        std::fs::remove_dir_all(fixture.common().join("worktrees").join(name))
            .expect("the Git registration folder is gone");
        let mut record: BindingRecord = left.record.clone();
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        std::fs::write(
            fixture.home().join(format!("{name}.binding")),
            record.encode(),
        )
        .expect("the changed binding writes");
        let lines: Vec<String> = run_one_service_pass(&fixture);
        let said: String = lines.join("\n");
        nothing_is_left(&fixture, name, &left, said.as_str());
    }
}

//region Clones ZFS itself wrote into

/// Files removed from the checkout while this control still holds them open,
/// so the origin snapshot carries them as files waiting to be freed.
/// Mounting a clone of that snapshot frees them,
/// which raises what the clone counts as written with no entry of it changed.
fn hold_removed_files_in_the_checkout(fixture: &Fixture) -> Vec<std::fs::File> {
    use std::io::Write as _;
    let mut held: Vec<std::fs::File> = Vec::new();
    for number in 0..REMOVED_FILES {
        let path: PathBuf = fixture
            .common()
            .join(format!("removed-while-held-{number}"));
        let mut file: std::fs::File =
            std::fs::File::create(path.as_path()).expect("the file opens");
        file.write_all(&[b'x'; REMOVED_FILE_BYTES])
            .expect("the file is written");
        file.sync_all().expect("the file reaches the pool");
        std::fs::remove_file(path.as_path()).expect("the held file is removed");
        held.push(file);
    }
    return held;
}

/// How many files the control removes while holding them.
const REMOVED_FILES: usize = 100;

/// The bytes of each:
/// more than two records of the checkout's 32 KiB.
const REMOVED_FILE_BYTES: usize = 70_000;

/// What the clone counts as written now,
/// after the pool's sync.
fn written_now(
    fixture: &Fixture,
    name: &str,
) -> u64 {
    let synced: Output = fixture.openzfs("zpool", &["sync", fixture.pool.as_str()]);
    assert!(synced.status.success(), "zpool sync answers");
    let read: Output = fixture.zfs(&[
        "get",
        "-Hp",
        "-o",
        "value",
        "written",
        fixture.clone(name).as_str(),
    ]);
    return String::from_utf8_lossy(read.stdout.as_slice())
        .trim()
        .parse()
        .expect("the written space is a number");
}

/// An add that has to start again destroys a clone ZFS itself wrote into after it was made,
/// without making a second clone.
fn a_clone_zfs_itself_wrote_into_is_destroyed_without_comparing(asking: Asking) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = match asking {
        Asking::ThePool => "untouched-freed-pool",
        Asking::TheWalk => "untouched-freed-walk",
    };
    let _many: ManyEntries = ManyEntries::in_the_checkout(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let _held: Vec<std::fs::File> = hold_removed_files_in_the_checkout(&fixture);
    let (child, release) = start_a_held_add_asking(&fixture, name, "capture,proof", asking);
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let made_with: u64 = recorded_written_space(&fixture, name);
    let mounted: u64 = written_now(&fixture, name);
    println!("MEASUREMENT zfs-add freed files written when made={made_with} mounted={mounted}");
    assert!(
        mounted > made_with,
        "the control needs ZFS to have written into the mounted clone"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let mut seen: String = at_proof;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add that started again failed: {said}"
    );
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "{said}"
    );
    assert!(!said.contains("It is compared with"), "{said}");
    let timing: String = last_add_timing(&fixture);
    println!("MEASUREMENT zfs-add freed files settle timing {timing}");
    match asking {
        Asking::ThePool => {
            assert!(
                !timing.contains("zfsProofChangeTimes"),
                "no entry was walked: {timing}"
            );
            // The work counted: the pool was asked about the objects of the blocks it rewrote, and the
            // clone holds more entries than that.
            for key in [
                "zfsProofObjectsAskedMounted",
                "zfsProofObjectsAskedUnmounted",
            ] {
                let asked: usize = noted_number(timing.as_str(), key);
                println!("MEASUREMENT zfs-add {key}={asked} entries_beside={}", many_entries());
                assert!(asked > 0 && asked < MANY_ENTRIES / 2, "{timing}");
            }
        }
        Asking::TheWalk => {
            assert!(timing.contains("zfsProofChangeTimes"), "{timing}");
            assert!(!timing.contains("zfsProofObjectsAsked"), "{timing}");
        }
    }
    assert!(!timing.contains("zfsCompareReason"), "{timing}");
    assert!(
        !timing.contains("zfsProofWatch"),
        "no comparison watch was set: {timing}"
    );
    assert!(
        !timing.contains("zfsProofCompare"),
        "nothing was compared: {timing}"
    );
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the settle: {since}"
    );
    assert!(
        !since.contains("cli-git-recovery-"),
        "no second clone was made: {since}"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

#[test]
fn a_retry_destroys_a_clone_zfs_itself_wrote_into_without_comparing_it() {
    a_clone_zfs_itself_wrote_into_is_destroyed_without_comparing(Asking::ThePool);
}

#[test]
fn a_retry_destroys_a_clone_zfs_itself_wrote_into_by_walking_it() {
    a_clone_zfs_itself_wrote_into_is_destroyed_without_comparing(Asking::TheWalk);
}

/// Change the first clone while the add is held at `at`,
/// in a clone ZFS itself wrote into,
/// and require the settle to keep it,
/// with a timing record that says why it compared,
/// once by each way of answering.
fn a_change_in_a_clone_zfs_wrote_into_keeps_it(
    name: &str,
    at: &str,
    change: fn(&Path),
    stands: fn(&Path) -> bool,
) {
    for asking in [Asking::ThePool, Asking::TheWalk] {
        let named: String = match asking {
            Asking::ThePool => format!("{name}-pool"),
            Asking::TheWalk => format!("{name}-walk"),
        };
        one_change_keeps_the_clone(named.as_str(), at, change, stands, asking);
    }
}

fn one_change_keeps_the_clone(
    name: &str,
    at: &str,
    change: fn(&Path),
    stands: fn(&Path) -> bool,
    asking: Asking,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let _linked: LinkedPair = LinkedPair::in_the_checkout(&fixture);
    let _held: Vec<std::fs::File> = hold_removed_files_in_the_checkout(&fixture);
    let holds: &str = match at {
        "proof" => "capture,proof",
        _later => "capture,proof,untouched-before-unmount",
    };
    let (child, release) = start_a_held_add_asking(&fixture, name, holds, asking);
    let mut held: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    assert!(
        written_now(&fixture, name) > recorded_written_space(&fixture, name),
        "the control needs ZFS to have written into the mounted clone"
    );
    if at != "proof" {
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
        held = fixture.serve_the_real_handler_until_the_next_hold(
            &child,
            release.as_path(),
            held.as_str(),
        );
    }
    let slot: PathBuf = fixture.slot(name);
    change(slot.as_path());
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    let again: Option<String> = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        held.as_str(),
    );
    assert_eq!(
        again, None,
        "the add started again, so it destroyed the changed clone"
    );
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let timing: String = last_add_timing(&fixture);
    println!("MEASUREMENT zfs-add changed clone timing {timing}");
    assert!(
        !output.status.success(),
        "the add destroyed a changed clone: {said}"
    );
    assert!(said.contains("tree differs"), "{said}");
    assert!(said.contains("It is compared with"), "{said}");
    assert!(timing.contains("zfsCompareReason"), "{timing}");
    assert_eq!(
        timing.contains("zfsProofChangedObjects"),
        asking == Asking::ThePool,
        "{timing}"
    );
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the clone stays mounted: {said}"
    );
    assert!(stands(slot.as_path()), "the person's change stands: {said}");
    let record: BindingRecord = fixture.binding(name).expect("the binding stands");
    assert!(fixture.dataset_stands(fixture.clone(name).as_str()));
    assert!(fixture.snapshot_stands(record.origin_snapshot.as_str()));
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// The bytes of a person's new file.
const PERSONS_NOTE: &[u8] = b"a person's note\n";

/// Add a file.
fn add_a_file(slot: &Path) {
    std::fs::write(slot.join("person-note.txt"), PERSONS_NOTE).expect("the person's file");
}

fn the_added_file_stands(slot: &Path) -> bool {
    return std::fs::read(slot.join("person-note.txt")).ok().as_deref() == Some(PERSONS_NOTE);
}

/// Change every byte of the tracked file and keep its length.
fn change_a_file(slot: &Path) {
    let _written: Vec<u8> = overwrite_with_the_same_size(slot.join(PROOF_RETRY_FILE).as_path());
}

fn the_changed_file_stands(slot: &Path) -> bool {
    // The fixture's tracked file is text, so every complemented byte has its high bit set.
    return std::fs::read(slot.join(PROOF_RETRY_FILE))
        .is_ok_and(|bytes| return bytes.first().is_some_and(|byte| return *byte >= 0x80));
}

/// Rename the tracked file.
fn rename_a_file(slot: &Path) {
    std::fs::rename(
        slot.join(PROOF_RETRY_FILE),
        slot.join("renamed-by-a-person"),
    )
    .expect("the rename");
}

fn the_rename_stands(slot: &Path) -> bool {
    return slot.join("renamed-by-a-person").exists() && !slot.join(PROOF_RETRY_FILE).exists();
}

/// Make the tracked file executable.
fn make_a_file_executable(slot: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(
        slot.join(PROOF_RETRY_FILE),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("the mode is changed");
}

fn the_executable_bit_stands(slot: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    return std::fs::metadata(slot.join(PROOF_RETRY_FILE))
        .is_ok_and(|facts| return facts.permissions().mode() & 0o111 != 0);
}

/// The extended attribute a person gives the tracked file.
const PERSONS_ATTRIBUTE: &std::ffi::CStr = c"user.a-persons-note";

/// Give the tracked file an extended attribute.
fn give_a_file_an_attribute(slot: &Path) {
    let path: std::ffi::CString = path_for_the_kernel(slot.join(PROOF_RETRY_FILE).as_path());
    // SAFETY: both strings are NUL-terminated and the value's length is its own.
    let answer: libc::c_int = unsafe {
        libc::setxattr(
            path.as_ptr(),
            PERSONS_ATTRIBUTE.as_ptr(),
            PERSONS_NOTE.as_ptr().cast(),
            PERSONS_NOTE.len(),
            0,
        )
    };
    assert_eq!(
        answer,
        0,
        "the attribute is set: {}",
        std::io::Error::last_os_error()
    );
}

fn the_attribute_stands(slot: &Path) -> bool {
    let path: std::ffi::CString = path_for_the_kernel(slot.join(PROOF_RETRY_FILE).as_path());
    let mut value: [u8; 64] = [0; 64];
    // SAFETY: both strings are NUL-terminated and the buffer is valid for its length.
    let length: isize = unsafe {
        libc::getxattr(
            path.as_ptr(),
            PERSONS_ATTRIBUTE.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
        )
    };
    return usize::try_from(length).is_ok_and(|read| return &value[..read] == PERSONS_NOTE);
}

fn path_for_the_kernel(path: &Path) -> std::ffi::CString {
    use std::os::unix::ffi::OsStrExt as _;
    return std::ffi::CString::new(path.as_os_str().as_bytes()).expect("a path without NUL");
}

#[test]
fn a_file_added_to_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-added",
        "proof",
        add_a_file,
        the_added_file_stands,
    );
}

#[test]
fn a_file_changed_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-changed",
        "proof",
        change_a_file,
        the_changed_file_stands,
    );
}

#[test]
fn a_file_renamed_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-renamed",
        "proof",
        rename_a_file,
        the_rename_stands,
    );
}

#[test]
fn a_file_made_executable_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-executable",
        "proof",
        make_a_file_executable,
        the_executable_bit_stands,
    );
}

#[test]
fn a_file_given_an_attribute_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-attribute",
        "proof",
        give_a_file_an_attribute,
        the_attribute_stands,
    );
}

/// Remove the tracked file.
fn remove_a_file(slot: &Path) {
    std::fs::remove_file(slot.join(PROOF_RETRY_FILE)).expect("the removal");
}

fn the_removal_stands(slot: &Path) -> bool {
    return !slot.join(PROOF_RETRY_FILE).exists();
}

/// Change the tracked file and give it back the modification time it had.
fn change_a_file_and_give_it_its_old_time_back(slot: &Path) {
    let path: PathBuf = slot.join(PROOF_RETRY_FILE);
    let before: std::time::SystemTime = std::fs::metadata(path.as_path())
        .and_then(|facts| return facts.modified())
        .expect("the file's time");
    let _written: Vec<u8> = overwrite_with_the_same_size(path.as_path());
    std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .and_then(|file| return file.set_modified(before))
        .expect("the old time is set");
}

/// Two names of one file in the checkout's Git folder,
/// which every clone of the checkout carries.
/// The names are removed when the control ends.
struct LinkedPair(PathBuf);

impl LinkedPair {
    fn in_the_checkout(fixture: &Fixture) -> LinkedPair {
        let first: PathBuf = fixture.common().join("linked-first");
        std::fs::write(first.as_path(), PERSONS_NOTE).expect("the first name");
        std::fs::hard_link(first.as_path(), fixture.common().join("linked-second"))
            .expect("the second name");
        return LinkedPair(fixture.common().to_path_buf());
    }
}

impl Drop for LinkedPair {
    fn drop(&mut self) {
        for name in ["linked-first", "linked-second"] {
            let _removed: std::io::Result<()> = std::fs::remove_file(self.0.join(name));
        }
    }
}

/// Write through the second name of the pair.
fn change_a_file_through_its_second_link(slot: &Path) {
    let _written: Vec<u8> =
        overwrite_with_the_same_size(slot.join(".git").join("linked-second").as_path());
}

fn the_change_stands_under_the_first_name(slot: &Path) -> bool {
    return std::fs::read(slot.join(".git").join("linked-first"))
        .is_ok_and(|bytes| return bytes.first().is_some_and(|byte| return *byte >= 0x80));
}

/// How many files stand beside what the pool is asked about,
/// in the control that counts the work.
const MANY_ENTRIES: usize = 5_000;

/// The variable a measurement sets to stand more files there,
/// and read the two ways' times on a larger clone.
const MANY_ENTRIES_VARIABLE: &str = "CLI_GIT_TEST_ZFS_MANY_ENTRIES";

/// How many files this run stands beside what the pool is asked about.
fn many_entries() -> usize {
    return std::env::var(MANY_ENTRIES_VARIABLE)
        .ok()
        .and_then(|number| return number.parse().ok())
        .unwrap_or(MANY_ENTRIES);
}

/// Files in the checkout's Git folder that nothing changes,
/// removed when the control ends.
struct ManyEntries(PathBuf);

impl ManyEntries {
    fn in_the_checkout(fixture: &Fixture) -> ManyEntries {
        let folder: PathBuf = fixture.common().join("many-entries");
        std::fs::create_dir_all(folder.as_path()).expect("the folder");
        for number in 0..many_entries() {
            std::fs::write(folder.join(number.to_string()), b"entry\n").expect("one entry");
        }
        return ManyEntries(folder);
    }
}

impl Drop for ManyEntries {
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(self.0.as_path());
    }
}

/// The number the timing record notes under one key.
fn noted_number(
    timing: &str,
    key: &str,
) -> usize {
    let start: String = format!("\"{key}\":\"");
    let (_before, after) = timing
        .split_once(start.as_str())
        .unwrap_or_else(|| panic!("the record notes {key}: {timing}"));
    let (number, _rest) = after.split_once('"').expect("the note ends");
    return number.parse().expect("the note is a number");
}

#[test]
fn a_file_removed_from_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-removed",
        "proof",
        remove_a_file,
        the_removal_stands,
    );
}

#[test]
fn a_file_given_its_old_time_back_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-old-time",
        "proof",
        change_a_file_and_give_it_its_old_time_back,
        the_changed_file_stands,
    );
}

#[test]
fn a_change_through_a_second_hard_link_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-linked",
        "proof",
        change_a_file_through_its_second_link,
        the_change_stands_under_the_first_name,
    );
}

/// The pages of this write are not on disk when the settle starts.
#[test]
fn a_write_through_a_mapping_into_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-mapping",
        "proof",
        change_a_file_through_a_mapping,
        the_changed_file_stands,
    );
}

/// The walk of the change times has passed every entry when this write is made,
/// so only the watch it left and the read after the unmount can find it.
#[test]
fn a_file_added_after_the_change_times_were_read_keeps_the_clone() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-late-added",
        "untouched-before-unmount",
        add_a_file,
        the_added_file_stands,
    );
}

/// A write through a mapping raises no watch event,
/// so only the read of the written space after the unmount can find it.
fn change_a_file_through_a_mapping(slot: &Path) {
    let _written: Vec<u8> = overwrite_through_a_mapping(slot.join(PROOF_RETRY_FILE).as_path());
}

#[test]
fn a_write_through_a_mapping_after_the_change_times_were_read_keeps_the_clone() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-late-mapping",
        "untouched-before-unmount",
        change_a_file_through_a_mapping,
        the_changed_file_stands,
    );
}

/// Run one add that starts again with its untouched clone forced into the comparison,
/// by removing the record of what it counted when the add is held at the proof,
/// and call `at_proof` there and `while_comparing` while the second clone is mounted.
fn add_that_compares(
    fixture: &Fixture,
    name: &str,
    at_proof: fn(&Fixture, &str),
    while_comparing: fn(&Fixture, &str),
) -> Output {
    let (child, release) =
        start_a_held_add(fixture, name, "capture,proof,recovery-compare-mounted");
    let at_the_proof: String = commit_at_the_capture_hold(fixture, &child, release.as_path());
    std::fs::remove_file(fixture.home().join(format!("{name}.clone-written")))
        .expect("the record of the written space is removed");
    at_proof(fixture, name);
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let comparing: String = fixture.serve_the_real_handler_until_the_next_hold(
        &child,
        release.as_path(),
        at_the_proof.as_str(),
    );
    while_comparing(fixture, name);
    let held_second_clone: bool = fixture
        .zfs(&["holds", "-r", the_second_clone(fixture, name).as_str()])
        .stdout
        .windows(HELD_TAG.len())
        .any(|word| return word == HELD_TAG.as_bytes());
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the comparison");
    if held_second_clone {
        // The second clone stays beside the first, so a pass has to be served for the one that asked.
        serve_naming_every_clone(fixture, &child);
        return output_of_the_started_child(child);
    }
    let mut seen: String = comparing;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    return output_of_the_started_child(child);
}

/// Nothing is done.
fn nothing(
    _fixture: &Fixture,
    _name: &str,
) {
}

/// The name of the dataset of the second clone the comparison made.
fn the_second_clone(
    fixture: &Fixture,
    name: &str,
) -> String {
    let record: String =
        std::fs::read_to_string(fixture.home().join(format!("{name}.compare-clone")))
            .expect("the record of the second clone stands while it is compared");
    return record
        .lines()
        .find_map(|line| return line.strip_prefix("clone="))
        .map(String::from)
        .expect("the record names the clone");
}

/// A timer's snapshot of the first clone.
fn snapshot_the_first_clone(
    fixture: &Fixture,
    name: &str,
) {
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_17:15:00_hourly",
        fixture.clone(name)
    );
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
}

/// A timer's snapshot of the second clone.
fn snapshot_the_second_clone(
    fixture: &Fixture,
    name: &str,
) {
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_17:15:00_hourly",
        the_second_clone(fixture, name)
    );
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
}

/// The tag of the hold that keeps a snapshot of the second clone standing.
const HELD_TAG: &str = "cli-git-control";

/// A snapshot of the second clone nothing can destroy until the hold is released.
fn hold_a_snapshot_of_the_second_clone(
    fixture: &Fixture,
    name: &str,
) {
    snapshot_the_second_clone(fixture, name);
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_17:15:00_hourly",
        the_second_clone(fixture, name)
    );
    fixture.zfs_ok(&["hold", HELD_TAG, snapshot.as_str()]);
}

/// Require an add that compared and made its worktree as a ZFS clone.
fn assert_the_add_went_on(output: &Output) -> String {
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add ended: {said}");
    assert!(said.contains("It is compared with"), "{said}");
    return said;
}

/// A snapshot a timer takes of the second clone while it is compared does not end the add:
/// it goes with the clone.
#[test]
fn a_snapshot_of_the_second_clone_taken_while_it_is_compared_does_not_end_the_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-second-snapshot";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let output: Output = add_that_compares(&fixture, name, nothing, snapshot_the_second_clone);
    let said: String = assert_the_add_went_on(&output);
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// A snapshot a timer takes of the first clone before the proof does not end an add that compares it.
#[test]
fn a_snapshot_of_the_first_clone_taken_before_the_proof_does_not_end_an_add_that_compares() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-first-snapshot";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let output: Output = add_that_compares(&fixture, name, snapshot_the_first_clone, nothing);
    let said: String = assert_the_add_went_on(&output);
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// A second clone that cannot be removed after a comparison that found nothing does not end the add:
/// Git's own checkout finishes the worktree,
/// and the service removes the clone and its origin snapshot later.
#[test]
fn a_second_clone_that_will_not_go_is_handed_to_the_service() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-held-second";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let output: Output =
        add_that_compares(&fixture, name, nothing, hold_a_snapshot_of_the_second_clone);
    let said: String = assert_the_add_went_on(&output);
    assert!(
        said.contains("the commit service removes it later"),
        "{said}"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    let left: PathBuf = fixture.home().join("left-over-comparisons");
    let kept: PathBuf = std::fs::read_dir(left.as_path())
        .expect("the folder of what was handed over stands")
        .flatten()
        .next()
        .expect("one add was handed over")
        .path();
    let second: String = std::fs::read_to_string(kept.join(format!("{name}.compare-clone")))
        .expect("the record of the second clone is kept")
        .lines()
        .find_map(|line| return line.strip_prefix("clone="))
        .map(String::from)
        .expect("the record names the clone");
    assert!(fixture.dataset_stands(second.as_str()), "{said}");
    let held: String = format!("{second}@autosnap_2026-12-24_17:15:00_hourly");
    let kept_lines: Vec<String> = run_one_service_pass(&fixture);
    assert!(fixture.dataset_stands(second.as_str()), "{kept_lines:?}");
    fixture.zfs_ok(&["release", HELD_TAG, held.as_str()]);
    let lines: Vec<String> = run_one_service_pass(&fixture);
    assert!(!fixture.dataset_stands(second.as_str()), "{lines:?}");
    assert!(!kept.exists(), "{lines:?}");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

//endregion

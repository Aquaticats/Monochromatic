//! Guest controls of an add that starts again while a program holds its first copy.
//! A holder that leaves costs the add only its time,
//! and one that stays costs it the wait and leaves a finished worktree made from the held copy,
//! with the holder named in one line.
//! Each holder takes the copy at the last step before the add's first unmount of it,
//! so it holds at the moment the copy is thrown away,
//! and one takes it before the settle reads anything.

use super::*;

use std::process::Stdio;
use std::time::{
    Duration,
    Instant,
};

/// The step between the read of the mounted copy and its unmount.
const BEFORE_THE_THROW_AWAY: &str = "capture,proof,untouched-before-unmount";

/// How long a passing holder holds:
/// long enough for the add to meet it,
/// and well inside its wait.
const PASSING: &str = "4";

/// How long a passing holder keeps the add waiting at least,
/// which is the time it holds less the second the add may take to reach it.
const PASSING_AT_LEAST: Duration = Duration::from_secs(3);

/// How long a holder that stays holds;
/// the control ends it.
const STAYING: &str = "600";

/// The wait an add gives a holder that stays,
/// the same as a typed removal's.
const THE_WAIT: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT;

/// The words of the line that says the add waits.
const WAITING_WORDS: &str = "cannot yet throw away a copy it made";

/// Where a holder that needs a namespace of its own says it holds.
const HOLDS: &str = "/root/zfs-held-copy-ready";

/// What a holder does with the copy at the slot.
#[derive(Clone, Copy, Debug)]
enum Holding {
    /// Its working folder is the copy.
    ItsWorkingFolder,
    /// It has a file of the copy open and works elsewhere.
    AnOpenFile,
    /// Its mount namespace has a private copy of the mount,
    /// which the host's unmount does not reach.
    APrivateMount,
    /// It works in the copy inside a mount namespace whose copy of the mount follows the host's unmount.
    AFollowingNamespace,
    /// It works in the copy it has unmounted only from its own namespace,
    /// so the add's unmount goes through and the pool refuses the destroy.
    ADetachedMount,
}

/// Start a holder of the copy at `slot` for `seconds` and wait until it holds.
fn hold(
    holding: Holding,
    slot: &Path,
    seconds: &str,
) -> Child {
    let ready: &Path = Path::new(HOLDS);
    let _stale: std::io::Result<()> = std::fs::remove_file(ready);
    let mut command: Command;
    match holding {
        Holding::ItsWorkingFolder => {
            command = Command::new("sleep");
            command.arg(seconds).current_dir(slot);
        }
        Holding::AnOpenFile => {
            command = Command::new("sleep");
            command.arg(seconds).stdin(Stdio::from(
                std::fs::File::open(slot.join(PROOF_RETRY_FILE)).expect("a file of the copy opens"),
            ));
        }
        Holding::APrivateMount => {
            command = in_a_namespace("private", slot, seconds, "");
        }
        Holding::AFollowingNamespace => {
            command = in_a_namespace("slave", slot, seconds, "cd \"$1\" && ");
        }
        Holding::ADetachedMount => {
            command = in_a_namespace(
                "private",
                slot,
                seconds,
                "cd \"$1\" && umount --lazy \"$1\" && ",
            );
        }
    }
    let holder: Child = spawn_owned(&mut command).expect("the holder starts");
    if matches!(
        holding,
        Holding::APrivateMount | Holding::AFollowingNamespace | Holding::ADetachedMount
    ) {
        let deadline: Instant = Instant::now() + Duration::from_secs(20);
        while !ready.exists() {
            assert!(Instant::now() < deadline, "the holder never held");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    return holder;
}

/// A shell in a mount namespace of its own that does `first`,
/// says it holds and then sleeps.
fn in_a_namespace(
    propagation: &str,
    slot: &Path,
    seconds: &str,
    first: &str,
) -> Command {
    let mut command: Command = Command::new("unshare");
    command
        .args(["--mount", "--propagation", propagation, "sh", "-c"])
        .arg(format!("{first}: > {HOLDS} && exec sleep \"$2\""))
        .arg("holder")
        .arg(slot)
        .arg(seconds);
    return command;
}

/// How one add with a holder ended.
struct Ended {
    /// Whether it ended with 0.
    succeeded: bool,
    /// Its standard error.
    said: String,
    /// The time from the holder's start to the add's end.
    took: Duration,
    /// The holder's process number.
    holder: u32,
}

/// When a holder takes the first copy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Taking {
    /// Before the add settles the refused attempt,
    /// so the settle meets it at its first question.
    BeforeTheSettle,
    /// Between the read of the mounted copy and its unmount.
    BeforeTheThrowAway,
}

/// Start an add that has to start again,
/// hold its first copy at the moment asked for,
/// drive the add to its end and end the holder.
fn an_add_whose_first_copy_is_held(
    fixture: &Fixture,
    name: &str,
    holding: Holding,
    seconds: &str,
    taking: Taking,
) -> Ended {
    fixture.prepare_the_real_handler();
    let (child, release, _old_root_half) = start_a_held_add(fixture, name, BEFORE_THE_THROW_AWAY);
    let mut seen: String = commit_at_the_capture_hold(fixture, &child, release.as_path());
    if taking == Taking::BeforeTheThrowAway {
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
        seen = fixture.serve_the_real_handler_until_the_next_hold(
            &child,
            release.as_path(),
            seen.as_str(),
        );
    }
    let slot: PathBuf = fixture.slot(name);
    assert!(
        fixture.mounted_at(slot.as_path()),
        "the first copy is mounted when the holder takes it"
    );
    let mut holder: Child = hold(holding, slot.as_path(), seconds);
    let started: Instant = Instant::now();
    let number: u32 = holder.id();
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let took: Duration = started.elapsed();
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    println!("MEASUREMENT zfs-add held copy {holding:?} {seconds}s took={took:?} said={said}");
    let _killed: std::io::Result<()> = holder.kill();
    let _waited = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(holder, Duration::from_secs(20));
    return Ended {
        succeeded: output.status.success(),
        said,
        took,
        holder: number,
    };
}

/// The worktree is whole,
/// clean and holds the commit the add asked for.
fn assert_a_finished_worktree(
    fixture: &Fixture,
    name: &str,
    said: &str,
) {
    let record: BindingRecord = fixture.binding(name).expect("the binding stands");
    assert_eq!(record.phase, Phase::Filled, "{said}");
    assert!(fixture.mounted_at(fixture.slot(name).as_path()), "{said}");
    assert_eq!(fixture.porcelain(name), "", "{said}");
}

/// A holder that leaves costs the add its time and nothing else:
/// the copy is thrown away and a second one makes the worktree.
fn a_passing_holder_costs_only_its_time(
    name: &str,
    holding: Holding,
    taking: Taking,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    let ended: Ended = an_add_whose_first_copy_is_held(&fixture, name, holding, PASSING, taking);
    let said: &str = ended.said.as_str();
    assert!(ended.succeeded, "the add failed: {said}");
    assert!(said.contains(WAITING_WORDS), "the add waited: {said}");
    assert!(!said.contains("is still held"), "{said}");
    assert!(ended.took >= PASSING_AT_LEAST, "{:?}: {said}", ended.took);
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    assert_a_finished_worktree(&fixture, name, said);
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// A holder that stays is waited for,
/// named,
/// and left alone,
/// and the worktree is finished from the copy it holds.
fn a_holder_that_stays_is_named_and_the_worktree_is_finished(
    name: &str,
    holding: Holding,
    named: bool,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    let ended: Ended = an_add_whose_first_copy_is_held(
        &fixture,
        name,
        holding,
        STAYING,
        Taking::BeforeTheThrowAway,
    );
    let said: &str = ended.said.as_str();
    assert!(ended.succeeded, "the add failed: {said}");
    assert!(said.contains(WAITING_WORDS), "{said}");
    assert!(ended.took >= THE_WAIT, "{:?}: {said}", ended.took);
    let line: &str = said
        .lines()
        .find(|line| return line.contains("is still held"))
        .unwrap_or_else(|| panic!("the add says the copy is held: {said}"));
    // A process in a mount it detached shows its folder from that mount's own root, so no search can name it.
    if named {
        assert!(
            line.contains(format!("process {}", ended.holder).as_str()),
            "{line}"
        );
    }
    assert_a_finished_worktree(&fixture, name, said);
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

#[test]
fn a_working_folder_that_leaves_costs_the_add_only_its_time() {
    a_passing_holder_costs_only_its_time(
        "held-folder-passing",
        Holding::ItsWorkingFolder,
        Taking::BeforeTheThrowAway,
    );
}

#[test]
fn an_open_file_that_closes_costs_the_add_only_its_time() {
    a_passing_holder_costs_only_its_time(
        "held-file-passing",
        Holding::AnOpenFile,
        Taking::BeforeTheThrowAway,
    );
}

#[test]
fn a_private_mount_that_goes_costs_the_add_only_its_time() {
    a_passing_holder_costs_only_its_time(
        "held-private-passing",
        Holding::APrivateMount,
        Taking::BeforeTheThrowAway,
    );
}

#[test]
fn a_private_mount_that_goes_before_the_settle_costs_the_add_only_its_time() {
    a_passing_holder_costs_only_its_time(
        "held-early-passing",
        Holding::APrivateMount,
        Taking::BeforeTheSettle,
    );
}

#[test]
fn a_following_namespace_that_leaves_costs_the_add_only_its_time() {
    a_passing_holder_costs_only_its_time(
        "held-following-passing",
        Holding::AFollowingNamespace,
        Taking::BeforeTheThrowAway,
    );
}

#[test]
fn a_detached_mount_that_goes_costs_the_add_only_its_time() {
    a_passing_holder_costs_only_its_time(
        "held-detached-passing",
        Holding::ADetachedMount,
        Taking::BeforeTheThrowAway,
    );
}

#[test]
fn a_working_folder_that_stays_is_named_and_the_worktree_is_finished() {
    a_holder_that_stays_is_named_and_the_worktree_is_finished(
        "held-folder-staying",
        Holding::ItsWorkingFolder,
        true,
    );
}

#[test]
fn an_open_file_that_stays_is_named_and_the_worktree_is_finished() {
    a_holder_that_stays_is_named_and_the_worktree_is_finished(
        "held-file-staying",
        Holding::AnOpenFile,
        true,
    );
}

#[test]
fn a_private_mount_that_stays_is_named_and_the_worktree_is_finished() {
    a_holder_that_stays_is_named_and_the_worktree_is_finished(
        "held-private-staying",
        Holding::APrivateMount,
        true,
    );
}

#[test]
fn a_detached_mount_that_stays_still_gets_a_finished_worktree() {
    a_holder_that_stays_is_named_and_the_worktree_is_finished(
        "held-detached-staying",
        Holding::ADetachedMount,
        false,
    );
}

/// A holder that writes while the add waits and then leaves:
/// the copy counts more written space after the pause,
/// so it is not destroyed although the pool would now take it,
/// and the file stays.
#[test]
fn a_write_made_while_the_add_waits_keeps_the_copy() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "held-detached-writing";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let (child, release, _old_root_half) = start_a_held_add(&fixture, name, BEFORE_THE_THROW_AWAY);
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let seen: String = fixture.serve_the_real_handler_until_the_next_hold(
        &child,
        release.as_path(),
        at_proof.as_str(),
    );
    let slot: PathBuf = fixture.slot(name);
    let _stale: std::io::Result<()> = std::fs::remove_file(HOLDS);
    let mut command: Command = Command::new("unshare");
    command
        .args(["--mount", "--propagation", "private", "sh", "-c"])
        .arg(format!(
            "cd \"$1\" && umount --lazy \"$1\" && : > {HOLDS} && sleep 3 && echo note > held-note.txt && exec sleep 1"
        ))
        .arg("holder")
        .arg(slot.as_path());
    let mut holder: Child = spawn_owned(&mut command).expect("the holder starts");
    let deadline: Instant = Instant::now() + Duration::from_secs(20);
    while !Path::new(HOLDS).exists() {
        assert!(Instant::now() < deadline, "the holder never held");
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    let again: Option<String> = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    );
    assert_eq!(
        again, None,
        "the add destroyed the written copy and started again"
    );
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    println!("MEASUREMENT zfs-add held copy written said={said}");
    let _killed: std::io::Result<()> = holder.kill();
    let _waited = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(holder, Duration::from_secs(20));
    assert!(!output.status.success(), "{said}");
    assert!(said.contains("tree differs"), "{said}");
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    assert_eq!(
        std::fs::read_to_string(slot.join("held-note.txt")).expect("the written file stands"),
        "note\n",
        "{said}"
    );
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

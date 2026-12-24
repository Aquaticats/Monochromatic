//! What:
//!  Real-pool guest scenes of a removal whose unmount a process refuses:
//!  a holder that leaves while the removal waits,
//!  one that stays,
//!  a kill during the wait,
//!  and an open folder held in a mount namespace whose copy follows the host.
//! Why:
//!  Only the shipped handler shows that a second unmount request of one removal is answered
//!  after the first was rolled back (issue 7256),
//!  and only a typed command shows that it is the one that waits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holder = spawn('sleep', ['3'], { cwd: slot });
//! expect(wrapperGit(['worktree', 'remove', slot]).status).toBe(0);
//! ```

use super::zfs_refused_removal_guest::{
    a_holder_of_the_clone,
    end_the_holder,
    in_the_guest,
    remove_with_handler,
    wait_for_the_holder,
};
use super::zfs_removal_force_guest_fixture::{
    Arm,
    shown,
};
use super::zfs_sweep_guest::{
    Run,
    mount_row,
    sweep,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long the passing holder keeps its working folder in the clone:
/// long enough for the removal to reach its first unmount,
/// and well inside its wait.
const A_PASSING_HOLDERS_SECONDS: &str = "4";

/// How long the line that says the removal waits may take to appear.
const THE_NOTICES_DEADLINE: Duration = Duration::from_secs(60);

/// The words of the line that says the removal waits.
const WAITING_WORDS: &str = "is trying again for up to";

#[test]
fn zfs_momentary_holder_guest_a_holder_that_leaves_lets_the_removal_go_through() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(231);
    arm.attach_at_the_slot();
    let slot: PathBuf = arm.place.slot.clone();
    let mut command: Command = Command::new("sleep");
    command
        .arg(A_PASSING_HOLDERS_SECONDS)
        .current_dir(slot.as_path());
    let holder: Child = spawn_owned(&mut command).expect("the passing holder starts");
    wait_for_the_holder(&holder, slot.as_path());
    let started: Instant = Instant::now();
    let removed: std::process::Output = remove_with_handler(&arm);
    let said: String = Arm::said(&removed);
    println!(
        "MOMENTARY-HOLDER arm=leaves took={:?} said={said}",
        started.elapsed()
    );
    end_the_holder(holder);
    assert_eq!(removed.status.code(), Some(0), "{said}");
    assert!(said.contains(WAITING_WORDS), "the removal waited: {said}");
    assert!(mount_row(slot.as_path()).is_none(), "{said}");
    println!("MOMENTARY-HOLDER arm=leaves done");
    arm.tear_down();
}

#[test]
fn zfs_momentary_holder_guest_a_holder_that_stays_is_named_after_the_wait() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(232);
    arm.attach_at_the_slot();
    let slot: PathBuf = arm.place.slot.clone();
    let holder: Child = a_holder_of_the_clone(slot.as_path());
    wait_for_the_holder(&holder, slot.as_path());
    let number: u32 = holder.id();
    let started: Instant = Instant::now();
    let removed: std::process::Output = remove_with_handler(&arm);
    let took: Duration = started.elapsed();
    let said: String = Arm::said(&removed);
    println!("MOMENTARY-HOLDER arm=stays took={took:?} said={said}");
    end_the_holder(holder);
    assert_eq!(removed.status.code(), Some(1), "{said}");
    assert!(said.contains(WAITING_WORDS), "{said}");
    assert!(said.contains(&format!("process {number}")), "{said}");
    assert!(said.contains("mounted at its slot"), "{said}");
    assert!(mount_row(slot.as_path()).is_some(), "{said}");
    println!("MOMENTARY-HOLDER arm=stays done");
    arm.tear_down();
}

#[test]
fn zfs_momentary_holder_guest_a_kill_during_the_wait_leaves_a_removable_worktree() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(233);
    arm.attach_at_the_slot();
    let slot: PathBuf = arm.place.slot.clone();
    let holder: Child = a_holder_of_the_clone(slot.as_path());
    wait_for_the_holder(&holder, slot.as_path());
    let words: PathBuf = slot.with_file_name("killed-removal.log");
    let link: PathBuf = arm.the_git_a_person_types();
    let mut command: Command = arm.a_command_of_the_persons(arm.checkout.as_path(), link.as_path());
    command
        .args(["worktree", "remove", shown(slot.as_path())])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(words.as_path()).expect("the removal's words"));
    let sweeper: Child = arm.start_the_sweeper();
    let mut child: Child = spawn_owned(&mut command).expect("the removal starts");
    // The command keeps its open copy of the file of words, which would keep the checkout's dataset busy.
    drop(command);
    let deadline: Instant = Instant::now() + THE_NOTICES_DEADLINE;
    while !std::fs::read_to_string(words.as_path())
        .unwrap_or_default()
        .contains(WAITING_WORDS)
    {
        assert!(Instant::now() < deadline, "the removal never said it waits");
        std::thread::sleep(Duration::from_millis(50));
    }
    let _killed: std::io::Result<()> = child.kill();
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(child, THE_NOTICES_DEADLINE);
    arm.stop_the_sweeper(sweeper);
    end_the_holder(holder);
    let after: Run = sweep();
    assert_eq!(after.status, Some(0), "{}", after.said);
    assert!(mount_row(slot.as_path()).is_some(), "{}", after.said);
    let removed: std::process::Output = remove_with_handler(&arm);
    let said: String = Arm::said(&removed);
    println!("MOMENTARY-HOLDER arm=killed again said={said}");
    assert_eq!(removed.status.code(), Some(0), "{said}");
    assert!(mount_row(slot.as_path()).is_none(), "{said}");
    println!("MOMENTARY-HOLDER arm=killed done");
    arm.tear_down();
}

/// The shape a walker of the whole disk holds a worktree in:
/// a mount namespace of its own that follows the host,
/// an open folder of the clone and a working folder outside it.
#[test]
fn zfs_momentary_holder_guest_an_open_folder_behind_a_following_copy_is_named() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(234);
    arm.attach_at_the_slot();
    let slot: PathBuf = arm.place.slot.clone();
    let mut command: Command = Command::new("unshare");
    command
        .args(["--mount", "--propagation", "slave", "sh", "-c"])
        .arg("exec 3<\"$1\"; cd /; exec sleep 600")
        .args(["sh", shown(slot.as_path())]);
    let holder: Child = spawn_owned(&mut command).expect("the holder of an open folder starts");
    let number: u32 = holder.id();
    let descriptor: String = format!("/proc/{number}/fd/3");
    let deadline: Instant = Instant::now() + THE_NOTICES_DEADLINE;
    while std::fs::read_link(descriptor.as_str()).ok().as_deref() != Some(slot.as_path()) {
        assert!(Instant::now() < deadline, "the holder never opened the folder");
        std::thread::sleep(Duration::from_millis(50));
    }
    let removed: std::process::Output = remove_with_handler(&arm);
    let said: String = Arm::said(&removed);
    println!("MOMENTARY-HOLDER arm=follower said={said}");
    end_the_holder(holder);
    assert_eq!(removed.status.code(), Some(1), "{said}");
    assert!(said.contains(WAITING_WORDS), "{said}");
    assert!(said.contains(&format!("process {number}")), "{said}");
    assert!(mount_row(slot.as_path()).is_some(), "{said}");
    println!("MOMENTARY-HOLDER arm=follower done");
    arm.tear_down();
}

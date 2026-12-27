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
        assert!(
            Instant::now() < deadline,
            "the holder never opened the folder"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // A second holder of the same account in the host's own namespace,
    // with its working folder outside the clone and only a folder descriptor below the worktree.
    let mut own_command: Command = Command::new("sh");
    own_command
        .args(["-c", "exec 3<\"$1\"; cd /; exec sleep 600", "sh"])
        .arg(shown(slot.as_path()));
    let own_holder: Child = spawn_owned(&mut own_command).expect("the own-namespace holder starts");
    let own_number: u32 = own_holder.id();
    let own_descriptor: String = format!("/proc/{own_number}/fd/3");
    let own_deadline: Instant = Instant::now() + THE_NOTICES_DEADLINE;
    while std::fs::read_link(own_descriptor.as_str()).ok().as_deref() != Some(slot.as_path()) {
        assert!(
            Instant::now() < own_deadline,
            "the own-namespace holder never opened the folder"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let removed: std::process::Output = remove_with_handler(&arm);
    let said: String = Arm::said(&removed);
    println!("MOMENTARY-HOLDER arm=follower said={said}");
    end_the_holder(holder);
    end_the_holder(own_holder);
    assert_eq!(removed.status.code(), Some(1), "{said}");
    assert!(said.contains(WAITING_WORDS), "{said}");
    assert!(said.contains(&format!("process {number}")), "{said}");
    assert!(said.contains("(sleep)"), "{said}");
    assert!(
        said.contains(&format!("process {own_number} (sleep)")),
        "the holder with only a folder open is named with its program and process number: {said}"
    );
    assert!(mount_row(slot.as_path()).is_some(), "{said}");
    println!("MOMENTARY-HOLDER arm=follower done");
    arm.tear_down();
}

/// The shapes a refusal before the first mount call meets:
/// a namespace whose copy stays in the clone,
/// where the process the scan reads the namespace through is idle and another one uses the clone,
/// and beside it a user behind a copy that follows the host.
#[test]
fn zfs_momentary_holder_guest_a_refusal_before_the_mount_call_names_the_processes_that_use_the_clone()
 {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(235);
    arm.attach_at_the_slot();
    let slot: PathBuf = arm.place.slot.clone();
    let numbers: PathBuf = PathBuf::from("/root/momentary-holder-235-user");
    let mut command: Command = Command::new("unshare");
    command
        .args(["--mount", "--propagation", "private", "sh", "-c"])
        .arg("cd /; sh -c 'exec 3<\"$1\"; exec sleep 600' sh \"$1\" & echo $! > \"$2\"; exec sleep 600")
        .args(["sh", shown(slot.as_path()), shown(numbers.as_path())]);
    let idle: Child = spawn_owned(&mut command).expect("the private holder starts");
    let mut follower_command: Command = Command::new("unshare");
    follower_command
        .args(["--mount", "--propagation", "slave", "sh", "-c"])
        .arg("exec 3<\"$1\"; cd /; exec sleep 600")
        .args(["sh", shown(slot.as_path())]);
    let follower: Child = spawn_owned(&mut follower_command).expect("the following holder starts");
    let following_user: u32 = follower.id();
    let deadline: Instant = Instant::now() + THE_NOTICES_DEADLINE;
    let private_user: u32 = loop {
        let read: Option<u32> = std::fs::read_to_string(numbers.as_path())
            .ok()
            .and_then(|text| return text.trim().parse().ok());
        let opened = |number: u32| {
            return std::fs::read_link(format!("/proc/{number}/fd/3"))
                .ok()
                .as_deref()
                == Some(slot.as_path());
        };
        if let Some(number) = read
            && opened(number)
            && opened(following_user)
        {
            break number;
        }
        assert!(
            Instant::now() < deadline,
            "the holders never opened the folder"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    let removed: std::process::Output = remove_with_handler(&arm);
    let said: String = Arm::said(&removed);
    println!(
        "MOMENTARY-HOLDER arm=before-mount idle={} private-user={private_user} following-user={following_user} said={said}",
        idle.id()
    );
    let mut signal: Command = Command::new("kill");
    signal.arg(private_user.to_string());
    let sent: Child = spawn_owned(&mut signal).expect("the private holder's user is signalled");
    let ended: std::process::ExitStatus =
        wait_within(sent, THE_NOTICES_DEADLINE).expect("the signal is sent within the bound");
    assert!(ended.success(), "the private holder's user ends");
    end_the_holder(idle);
    end_the_holder(follower);
    assert_eq!(removed.status.code(), Some(1), "{said}");
    assert!(said.contains(WAITING_WORDS), "{said}");
    for user in [private_user, following_user] {
        assert!(
            said.contains(&format!("process {user} (")),
            "{user}: {said}"
        );
    }
    assert!(!said.contains("ended before the scan"), "{said}");
    assert!(mount_row(slot.as_path()).is_some(), "{said}");
    println!("MOMENTARY-HOLDER arm=before-mount done");
    arm.tear_down();
}

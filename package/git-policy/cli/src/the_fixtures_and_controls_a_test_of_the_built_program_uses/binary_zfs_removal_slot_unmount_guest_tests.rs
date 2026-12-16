//! What:
//!  The built handler's whole removal, from `git worktree remove` to the destroyed clone,
//!  against a real file-backed pool with the checkout mount shared:
//!  a removal with no holder,
//!  one while another mount namespace holds an idle copy,
//!  one while that namespace has a file open in its copy,
//!  an old private checkout and clone before and after the runbook command,
//!  and a removal cut off between the unmount and the destroy that is tried again.
//! Why:
//!  The host controls answer every kernel call with a scripted value,
//!  so only this arm shows the built package's own removal against a real pool and a real
//!  mount namespace that copies the host's shared mounts as Steam and a container do.
//!  It runs where `CLI_GIT_ZFS_REMOVAL_SLOT_UNMOUNT_GUEST` names the guest and prints `SKIP` elsewhere.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = arm.wrapperGit(['worktree', 'remove', slot]);
//! expect(cloneGone).toBe(true);
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    shown,
};
use super::zfs_sweep_guest::{
    DESIRED_STATE,
    NONCE,
    Run,
    command_ok,
    sweep,
    zfs_ok,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::process::Child;
use std::time::{
    Duration,
    Instant,
};

/// The variable the guest driver sets for this arm.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_SLOT_UNMOUNT_GUEST";

/// How long a follower namespace may take to appear with its copy of the clone.
const FOLLOWER_COPY_WAIT: Duration = Duration::from_secs(10);

/// How long a follower killed by this arm may take to be reaped.
const FOLLOWER_END_WAIT: Duration = Duration::from_secs(5);

/// Whether this run is inside the guest the arm names.
fn in_this_guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP worktree_clone_removal_proof_and_plan::removal_slot_unmount_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/etc/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// A stand-in for Steam and a container:
/// a user namespace and a mount namespace of its own whose copies follow the host.
struct Follower {
    child: Option<Child>,
    pid: u32,
}

impl Follower {
    /// Start one and wait until its table lists a copy of the clone at the slot.
    fn start(arm: &Arm) -> Follower {
        let mut command = std::process::Command::new("unshare");
        command.args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "slave",
            "sh",
            "-c",
            "exec sleep 300",
        ]);
        command
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        let child: Child =
            spawn_owned(&mut command).expect("the follower namespace starts");
        let pid: u32 = child.id();
        let follower: Follower = Follower {
            child: Some(child),
            pid,
        };
        let slot_text: String = arm.place.slot.display().to_string();
        let deadline = Instant::now() + FOLLOWER_COPY_WAIT;
        loop {
            if let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/mountinfo")) {
                let copied: bool = text.lines().any(|line| {
                    return line.split(' ').nth(4) == Some(slot_text.as_str())
                        && line.contains(arm.clone.as_str());
                });
                if copied {
                    return follower;
                }
            }
            assert!(
                Instant::now() < deadline,
                "the follower namespace did not receive a copy of the clone at the slot"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Whether this follower's table still lists a mount at the slot.
    fn has_copy_at(&self, slot: &std::path::Path) -> bool {
        let slot_text: String = slot.display().to_string();
        let Ok(text) = std::fs::read_to_string(format!("/proc/{}/mountinfo", self.pid)) else {
            return false;
        };
        return text.lines().any(|line| {
            return line.split(' ').nth(4) == Some(slot_text.as_str());
        });
    }

    /// Read one file through this follower's copy of the slot.
    fn open_in_copy(
        &self,
        slot: &std::path::Path,
        name: &str,
    ) -> std::fs::File {
        let path: String = format!(
            "/proc/{}/root{}/{}",
            self.pid,
            slot.display(),
            name
        );
        return std::fs::File::open(path.as_str())
            .unwrap_or_else(|error| panic!("the file {path} opens through the copy: {error}"));
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _killed = child.kill();
            let _waited = wait_within(child, FOLLOWER_END_WAIT);
        }
    }
}

/// One path's live propagation word.
fn propagation_of(path: &std::path::Path) -> String {
    let output: std::process::Output = std::process::Command::new("findmnt")
        .args([
            "--noheadings",
            "--output",
            "PROPAGATION",
            "--target",
            shown(path),
        ])
        .output()
        .expect("findmnt reads the mount table");
    assert!(
        output.status.success(),
        "findmnt answered: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// Run one removal through the built wrapper with the handler's sweeper beside it.
fn remove_with_handler(
    arm: &Arm,
    forces: &[&str],
) -> std::process::Output {
    let sweeper: Child = arm.start_the_sweeper();
    let mut arguments: Vec<&str> = vec!["worktree", "remove"];
    arguments.extend_from_slice(forces);
    arguments.push(shown(arm.place.slot.as_path()));
    let output: std::process::Output = arm.wrapper_git(arguments.as_slice());
    arm.stop_the_sweeper(sweeper);
    return output;
}

/// One scenario of the slot-unmount guest arm.
#[test]
fn zfs_removal_slot_unmount_guest_empty() {
    if !in_this_guest() {
        return;
    }
// Scenario 1: nobody holds a copy.
    let arm: Arm = Arm::make(101);
    arm.attach_at_the_slot();
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "shared",
        "the checkout is shared before the removal"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "the removal with no holder finishes: {said}"
    );
    assert!(!arm.exists(arm.clone.as_str()), "the clone dataset is gone: {said}");
    assert!(!arm.place.slot.exists(), "the slot is gone: {said}");
    assert!(
        !arm.place.common.join("worktrees").join(super::zfs_removal_force_guest_fixture::SLOT).exists(),
        "the Git registration is gone: {said}"
    );
    println!("SLOT-UNMOUNT arm=empty clone=gone worktree=gone");
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
#[test]
fn zfs_removal_slot_unmount_guest_follower_idle() {
    if !in_this_guest() {
        return;
    }
// Scenario 2: a namespace made after the clone holds an idle copy, as Steam and a container do.
    let arm: Arm = Arm::make(102);
    arm.attach_at_the_slot();
    let follower: Follower = Follower::start(&arm);
    assert!(
        follower.has_copy_at(arm.place.slot.as_path()),
        "the follower holds a copy of the clone at the slot before the removal"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "the removal while an idle copy follows the host finishes: {said}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone dataset is gone while the follower lives: {said}"
    );
    assert!(!arm.place.slot.exists(), "the slot is gone: {said}");
    assert!(
        !follower.has_copy_at(arm.place.slot.as_path()),
        "the follower's copy went with the host's unmount"
    );
    println!("SLOT-UNMOUNT arm=follower-idle clone=gone worktree=gone copy=gone");
    drop(follower);
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
#[test]
fn zfs_removal_slot_unmount_guest_follower_open() {
    if !in_this_guest() {
        return;
    }
// Scenario 3: that namespace has a file open in its copy.
    let arm: Arm = Arm::make(103);
    arm.attach_at_the_slot();
    arm.snapshot("arm-own-open");
    let follower: Follower = Follower::start(&arm);
    let mut held: std::fs::File = follower.open_in_copy(arm.place.slot.as_path(), "a.txt");
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(1),
        "a removal whose unmount is blocked by an open file cancels itself: {said}"
    );
    assert!(
        said.contains("cancelled itself") && said.contains("holder"),
        "the message names the holder that stopped the removal: {said}"
    );
    assert!(
        arm.exists(arm.clone.as_str()),
        "the clone dataset stands after the cancel: {said}"
    );
    assert!(
        arm.the_snapshots().contains(&String::from("arm-own-open")),
        "the clone's own snapshot stands after the cancel: {:?}",
        arm.the_snapshots()
    );
    assert!(
        arm.place.slot.join("a.txt").exists(),
        "the worktree still works at its slot"
    );
    let mut read: String = String::new();
    std::io::Read::read_to_string(&mut held, &mut read)
        .expect("the open file reads through the copy");
    drop(held);
    assert!(!read.is_empty(), "the open file was readable");
    assert!(
        arm.place.common.join("worktrees").join(super::zfs_removal_force_guest_fixture::SLOT).exists(),
        "the Git registration stands after the cancel"
    );
    assert!(
        arm.mounts_of_the_clone().iter().any(|row| return row.contains(shown(arm.place.slot.as_path()))),
        "the clone stays mounted at its slot after the cancel: {:?}",
        arm.mounts_of_the_clone()
    );
    println!("SLOT-UNMOUNT arm=follower-open refused=holder worktree=stands clone=stands");
    drop(follower);
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
#[test]
fn zfs_removal_slot_unmount_guest_old_private() {
    if !in_this_guest() {
        return;
    }
// Scenario 4: a checkout still private from an older boot, with a clone mounted before the change.
    // Before the runbook command, the handler's own propagation step makes the checkout shared.
    let arm: Arm = Arm::make(104);
    arm.attach_at_the_slot();
    command_ok(
        "mount",
        &["--make-private", shown(arm.checkout.as_path())],
    );
    command_ok(
        "mount",
        &["--make-private", shown(arm.place.slot.as_path())],
    );
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "private",
        "the old checkout is private before the handler runs"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "the removal repairs the old checkout and finishes without the command: {said}"
    );
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "shared",
        "the handler's propagation step made the old checkout shared"
    );
    assert!(!arm.exists(arm.clone.as_str()), "the clone is gone: {said}");
    println!("SLOT-UNMOUNT arm=old-private before=private after=shared clone=gone");
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
#[test]
fn zfs_removal_slot_unmount_guest_old_private_command() {
    if !in_this_guest() {
        return;
    }
// Scenario 4b: the same old checkout with the one runbook command before the removal.
    let arm: Arm = Arm::make(105);
    arm.attach_at_the_slot();
    command_ok(
        "mount",
        &["--make-private", shown(arm.checkout.as_path())],
    );
    command_ok(
        "mount",
        &["--make-private", shown(arm.place.slot.as_path())],
    );
    command_ok(
        "mount",
        &["--make-rshared", shown(arm.checkout.as_path())],
    );
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "shared",
        "the runbook command makes the old checkout shared"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "the removal after the runbook command finishes: {said}"
    );
    assert!(!arm.exists(arm.clone.as_str()), "the clone is gone: {said}");
    println!("SLOT-UNMOUNT arm=old-private-command after=shared clone=gone");
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
#[test]
fn zfs_removal_slot_unmount_guest_cut_after_unmount() {
    if !in_this_guest() {
        return;
    }
// Scenario 5: a removal cut off between the unmount and the destroy, then tried again.
    let arm: Arm = Arm::make(106);
    arm.attach_at_the_slot();
    arm.snapshot("arm-own-cut");
    zfs_ok(
        arm.sbin.as_str(),
        &[
            "set",
            format!("{DESIRED_STATE}=v1:{NONCE}:unmount").as_str(),
            arm.clone.as_str(),
        ],
    );
    let unmounted: Run = sweep();
    assert_eq!(
        unmounted.status,
        Some(0),
        "the handler's unmount turn answers the request: {}",
        unmounted.said
    );
    assert!(
        !arm.mounts_of_the_clone().iter().any(|row| return row.contains(shown(arm.place.slot.as_path()))),
        "the clone is unmounted from its slot before the cut: {:?}",
        arm.mounts_of_the_clone()
    );
    assert!(
        arm.exists(arm.clone.as_str()),
        "the clone dataset stands after the cut"
    );
    let retried: std::process::Output = remove_with_handler(&arm, &["--force"]);
    let said: String = Arm::said(&retried);
    assert_eq!(
        retried.status.code(),
        Some(0),
        "the retried removal finishes after the cut: {said}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone dataset is gone after the retry: {said}"
    );
    assert!(
        !arm.exists(format!("{}@arm-own-cut", arm.clone).as_str()),
        "the clone's own snapshot is gone after the retry: {said}"
    );
    assert!(!arm.place.slot.exists(), "the slot is gone after the retry: {said}");
    println!("SLOT-UNMOUNT arm=cut-after-unmount unmounted=yes retry=destroyed");
    arm.tear_down();

    println!("SLOT-UNMOUNT done");
}

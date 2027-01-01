//! What:
//!  The built handler's whole removal,
//!  from `git worktree remove` to the destroyed clone,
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
use git_policy_cli::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    HoldCloneSlotRequest,
    SLOT_IDENTITY_STORE_PATH,
    observe_the_clone_slot_under_root_control,
    publish_slot_identity_under_root_control,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::StagingClaim;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_file::write_claim;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::copy_owner_of_process;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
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

/// How long one `findmnt` query may take before the arm gives up on it.
const A_MOUNT_QUERY_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

/// Whether this run is inside the guest the arm names.
fn in_this_guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP worktree_clone_removal_proof_and_plan::removal_slot_unmount_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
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
        let child: Child = spawn_owned(&mut command).expect("the follower namespace starts");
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
    fn has_copy_at(
        &self,
        slot: &std::path::Path,
    ) -> bool {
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
        let path: String = format!("/proc/{}/root{}/{}", self.pid, slot.display(), name);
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
    let mut command: std::process::Command = std::process::Command::new("findmnt");
    command.args([
        "--noheadings",
        "--output",
        "PROPAGATION",
        "--target",
        shown(path),
    ]);
    let output: std::process::Output = output_of_within_bound(&mut command, A_MOUNT_QUERY_CEILING)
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

/// What:
///  One removal's own words followed by the last bounded lines the root sweeper wrote.
/// Why:
///  The root pass's lines live only in the guest's shared folder,
///  which the run's artifact does not hold,
///  so a scene that ends unexpectedly shows what root last answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = `${Arm.said(removed)}\n${sweeperLogTail(arm.pool)}`;
/// ```
fn said_with_the_sweeper_log(
    arm: &Arm,
    output: &std::process::Output,
) -> String {
    let said: String = Arm::said(output);
    return format!(
        "{said}\n{}",
        super::zfs_removal_force_guest_pool::the_sweeper_log_tail(arm.pool.as_str())
    );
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

/// One checkout made private and left that way from an older boot,
/// with the slot record written while the checkout was shared and the clone mounted by hand
/// under the private checkout,
/// so no service namespace holds a copy of the clone.
fn old_private_arm(number: usize) -> Arm {
    let arm: Arm = Arm::make(number);
    let request = HoldCloneSlotRequest {
        checkout: arm.checkout.as_path(),
        slot: super::zfs_removal_force_guest_fixture::SLOT,
        store: Path::new(SLOT_IDENTITY_STORE_PATH),
    };
    let observed = observe_the_clone_slot_under_root_control(&request)
        .expect("the empty slot is observed while the checkout is shared");
    publish_slot_identity_under_root_control(
        Path::new(SLOT_IDENTITY_STORE_PATH),
        super::zfs_removal_force_guest_fixture::SLOT,
        &observed.slot_identity,
        &observed.parent_identity,
    )
    .expect("the slot identity record is published");
    command_ok("mount", &["--make-private", shown(arm.checkout.as_path())]);
    command_ok(
        "mount",
        &[
            "-t",
            "zfs",
            arm.clone.as_str(),
            shown(arm.place.slot.as_path()),
        ],
    );
    arm.exchange_the_administration();
    return arm;
}

/// The one test these scenarios run in,
/// one after another,
/// because they share the guest's configuration file,
/// cache mount and slot identity store.
#[test]
fn zfs_removal_slot_unmount_guest() {
    if !in_this_guest() {
        return;
    }
    empty_scenario();
    follower_idle_scenario();
    follower_open_scenario();
    old_private_scenario();
    old_private_command_scenario();
    cut_after_unmount_scenario();
}

/// One scenario of the slot-unmount guest arm.
fn empty_scenario() {
    // Scenario 1: nobody holds a copy.
    let arm: Arm = Arm::make(201);
    arm.attach_at_the_slot();
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "shared",
        "the checkout is shared before the removal"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = said_with_the_sweeper_log(&arm, &removed);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "the removal with no holder finishes: {said}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone dataset is gone: {said}"
    );
    assert!(!arm.place.slot.exists(), "the slot is gone: {said}");
    assert!(
        !arm.place
            .common
            .join("worktrees")
            .join(super::zfs_removal_force_guest_fixture::SLOT)
            .exists(),
        "the Git registration is gone: {said}"
    );
    println!("SLOT-UNMOUNT arm=empty clone=gone worktree=gone");
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
fn follower_idle_scenario() {
    // Scenario 2: a namespace made after the clone holds an idle copy, as Steam and a container do.
    let arm: Arm = Arm::make(202);
    arm.attach_at_the_slot();
    let follower: Follower = Follower::start(&arm);
    assert!(
        follower.has_copy_at(arm.place.slot.as_path()),
        "the follower holds a copy of the clone at the slot before the removal"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = said_with_the_sweeper_log(&arm, &removed);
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
fn follower_open_scenario() {
    // Scenario 3: that namespace has a file open in its copy.
    let arm: Arm = Arm::make(203);
    arm.attach_at_the_slot();
    arm.snapshot("arm-own-open");
    let follower: Follower = Follower::start(&arm);
    let mut held: std::fs::File = follower.open_in_copy(arm.place.slot.as_path(), "a.txt");
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = said_with_the_sweeper_log(&arm, &removed);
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
        arm.place
            .common
            .join("worktrees")
            .join(super::zfs_removal_force_guest_fixture::SLOT)
            .exists(),
        "the Git registration stands after the cancel"
    );
    assert!(
        arm.mounts_of_the_clone()
            .iter()
            .any(|row| return row.contains(shown(arm.place.slot.as_path()))),
        "the clone stays mounted at its slot after the cancel: {:?}",
        arm.mounts_of_the_clone()
    );
    println!("SLOT-UNMOUNT arm=follower-open refused=holder worktree=stands clone=stands");
    drop(follower);
    arm.tear_down();
}

/// One scenario of the slot-unmount guest arm.
fn old_private_scenario() {
    // Scenario 4: a checkout still private from an older boot, with a clone mounted before the change.
    // Before the runbook command, the handler's own propagation step makes the checkout shared.
    let arm: Arm = old_private_arm(204);
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "private",
        "the old checkout is private before the handler runs"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = said_with_the_sweeper_log(&arm, &removed);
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
fn old_private_command_scenario() {
    // Scenario 4b: the same old checkout with the one runbook command before the removal.
    let arm: Arm = old_private_arm(205);
    command_ok("mount", &["--make-rshared", shown(arm.checkout.as_path())]);
    assert_eq!(
        propagation_of(arm.checkout.as_path()),
        "shared",
        "the runbook command makes the old checkout shared"
    );
    let removed: std::process::Output = remove_with_handler(&arm, &[]);
    let said: String = said_with_the_sweeper_log(&arm, &removed);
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
fn cut_after_unmount_scenario() {
    // Scenario 5: a removal cut off between the unmount and the destroy, then tried again.
    let arm: Arm = Arm::make(206);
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
    let staging: std::path::PathBuf = Path::new("/root/.cache").join(format!(
        "monochromatic-git-policy-cli-staging-{}",
        arm.clone_guid.file_name()
    ));
    std::fs::create_dir_all(staging.as_path()).expect("the staging folder is made");
    std::fs::set_permissions(staging.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the staging folder holds 0700");
    // What: a staging claim naming a separate live command and this request's nonce.
    // Why:  root's pass answers an unmount request only while the command that wrote it still waits
    //  or a destruction plan names the same request (issue 7031), and the cut kills that command before the retry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = spawn('sleep', ['60']);
    // writeStagingClaim(common, cloneGuid, NONCE, ownerToken(owner.pid));
    // owner.kill();
    // ```
    let mut owner_command: std::process::Command = std::process::Command::new("sleep");
    owner_command.arg("60");
    let mut owner: Child = spawn_owned(&mut owner_command).expect("the cut removal's owner starts");
    let owner_token: String = copy_owner_of_process(owner.id())
        .expect("the owner process has an owner token")
        .token();
    let staging_folder: std::fs::File =
        std::fs::File::open(staging.as_path()).expect("the staging folder opens");
    let identity: StagedFolderIdentity =
        StagedFolderIdentity::of(&staging_folder).expect("the staging folder identity reads");
    let first: std::path::PathBuf = arm
        .place
        .common
        .join("monochromatic-git-policy-cli-worktree-copy");
    let claims: std::path::PathBuf = first.join("staging");
    std::fs::create_dir_all(claims.as_path()).expect("the claims folder is made");
    for folder in [first.as_path(), claims.as_path()] {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
            .expect("the claims folder is private");
    }
    let claim: StagingClaim = StagingClaim {
        guid: arm.clone_guid,
        nonce: String::from(NONCE),
        owner: owner_token,
        attempt: Some(String::from("00112233445566778899aabbccddeeff")),
        attempt_ended: false,
        identity,
    };
    let claims_folder: std::fs::File =
        std::fs::File::open(claims.as_path()).expect("the claims folder opens");
    write_claim(&claims_folder, &claim).expect("the staging claim is written");
    drop(claims_folder);
    drop(staging_folder);
    let unmounted: Run = sweep();
    assert_eq!(
        unmounted.status,
        Some(0),
        "the handler's unmount turn answers the request: {}",
        unmounted.said
    );
    assert!(
        !arm.mounts_of_the_clone()
            .iter()
            .any(|row| return row.contains(shown(arm.place.slot.as_path()))),
        "the clone is unmounted from its slot before the cut: {:?}",
        arm.mounts_of_the_clone()
    );
    assert!(
        arm.exists(arm.clone.as_str()),
        "the clone dataset stands after the cut"
    );
    let _killed: std::io::Result<()> = owner.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> = wait_within(owner, FOLLOWER_END_WAIT);
    let retried: std::process::Output = remove_with_handler(&arm, &["--force"]);
    let said: String = said_with_the_sweeper_log(&arm, &retried);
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
    assert!(
        !arm.place.slot.exists(),
        "the slot is gone after the retry: {said}"
    );
    println!("SLOT-UNMOUNT arm=cut-after-unmount unmounted=yes retry=destroyed");
    arm.tear_down();

    println!("SLOT-UNMOUNT done");
}

//! What:
//!  Two real-pool guest scenes around issue 7031's refused removal:
//!  one where the command ends after its unmount is refused,
//!  and one where it is killed before any receipt arrives.
//! Why:
//!  A refused unmount used to leave its `unmount` request on the clone,
//!  so a later root pass carried the unmount out after the command ended.
//!  Each scene refuses the unmount once,
//!  removes the holder that refused it,
//!  runs the shipped handler's own sweep,
//!  and finds the worktree still mounted with its file.
//!  The killed scene then runs `cancel-worktree-removal`,
//!  which finishes the removal the kill left.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = arm.wrapperGit(['worktree', 'remove', shown(slot)]);
//! expect(said.status).toBe(1);
//! endTheHolder();
//! sweep();
//! expect(mountRow(slot)).toBeDefined();
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    shown,
};
use super::zfs_sweep_guest::{
    DESIRED_STATE,
    Run,
    mount_row,
    sweep,
    zfs,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::Path;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The guest variable the driver sets,
/// shared with the removal-force arms' fixture.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_FORCE_GUEST";

/// How long one holder starts before the scene gives up waiting for it.
const A_HOLDERS_START_DEADLINE: Duration = Duration::from_secs(10);

/// How long the wrapper's request property may take to appear.
const THE_REQUESTS_DEADLINE: Duration = Duration::from_secs(30);

/// How long a holder that is ended may take to be reaped.
const A_HOLDERS_END_DEADLINE: Duration = Duration::from_secs(10);

/// Whether this run is inside the guest the driver named.
pub(super) fn in_the_guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP worktree_clone_removal_proof_and_plan::refused_removal_guest: {GUEST_VARIABLE} is unset, so these arms run only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "these arms run only in the guest {name}");
    return true;
}

/// One child of this run that keeps a working directory inside the clone,
/// which refuses the clone's unmount while it lives.
pub(super) fn a_holder_of_the_clone(slot: &Path) -> Child {
    let mut command: Command = Command::new("sleep");
    command.arg("600").current_dir(slot);
    return spawn_owned(&mut command).unwrap_or_else(|error| {
        panic!("the holder whose working directory is the clone starts: {error}");
    });
}

/// Whether the holder's working directory resolved inside the clone.
fn the_holder_stands(
    holder: &Child,
    slot: &Path,
) -> bool {
    let cwd: String = format!("/proc/{}/cwd", holder.id());
    let Ok(found) = std::fs::read_link(cwd.as_str()) else {
        return false;
    };
    return found == slot;
}

/// Wait until the holder's working directory is the clone.
pub(super) fn wait_for_the_holder(
    holder: &Child,
    slot: &Path,
) {
    let deadline: Instant = Instant::now() + A_HOLDERS_START_DEADLINE;
    while !the_holder_stands(holder, slot) {
        assert!(
            Instant::now() < deadline,
            "the holder's working directory did not reach the clone"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// End the holder and reap it.
pub(super) fn end_the_holder(mut holder: Child) {
    let _killed: std::io::Result<()> = holder.kill();
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(holder, A_HOLDERS_END_DEADLINE);
}

/// Run one removal through the built wrapper with the handler's sweeper beside it.
pub(super) fn remove_with_handler(arm: &Arm) -> std::process::Output {
    let sweeper: Child = arm.start_the_sweeper();
    let output: std::process::Output =
        arm.wrapper_git(&["worktree", "remove", shown(arm.place.slot.as_path())]);
    arm.stop_the_sweeper(sweeper);
    return output;
}

/// Wait until the clone carries any `unmount` request.
fn wait_for_the_unmount_request(arm: &Arm) {
    let deadline: Instant = Instant::now() + THE_REQUESTS_DEADLINE;
    loop {
        let (_ok, value, _error): (bool, String, String) = zfs(
            arm.sbin.as_str(),
            "zfs",
            &[
                "get",
                "-H",
                "-o",
                "value",
                DESIRED_STATE,
                arm.clone.as_str(),
            ],
            None,
        );
        if value.trim().ends_with(":unmount") {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the removal wrote no unmount request in time: `{}`",
            value.trim()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// What:
///  A removal whose unmount is refused writes its request back before it returns,
///  and a later root pass leaves the mounted worktree alone.
/// Why:
///  This is the issue's own scene:
///  the command ends,
///  the holder goes,
///  and the next sweep would have unmounted the clone under a worktree a person still uses.
#[test]
fn zfs_refused_removal_guest_the_ended_command_leaves_the_worktree_mounted() {
    if !in_the_guest() {
        return;
    }
    println!("REFUSED-REMOVAL arm=ended phase=start");
    let arm: Arm = Arm::make(221);
    arm.attach_at_the_slot();
    let slot: std::path::PathBuf = arm.place.slot.clone();
    assert!(
        slot.join("a.txt").exists(),
        "the clone carries the checkout's file before the removal"
    );
    let holder: Child = a_holder_of_the_clone(slot.as_path());
    wait_for_the_holder(&holder, slot.as_path());
    let removed: std::process::Output = remove_with_handler(&arm);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(1),
        "the refused removal ends with status one: {said}"
    );
    assert!(
        said.contains("took its own `unmount` request back"),
        "the removal says it took its own request back: {said}"
    );
    assert!(
        said.contains("mounted at its slot"),
        "the removal says the clone is at its slot: {said}"
    );
    end_the_holder(holder);
    let after: Run = sweep();
    assert_eq!(
        after.status,
        Some(0),
        "the later root pass runs: {}",
        after.said
    );
    assert!(
        mount_row(slot.as_path()).is_some(),
        "the worktree is still mounted after the root pass: {}",
        after.said
    );
    assert_eq!(
        std::fs::read_to_string(slot.join("a.txt")).expect("the worktree's file reads"),
        "the arm's own file\n",
        "the worktree keeps its file"
    );
    println!("REFUSED-REMOVAL arm=ended request=withdrawn worktree=mounted file=kept");
    println!("REFUSED-REMOVAL arm=ended done");
    arm.tear_down();
}

/// What:
///  A removal killed after writing its unmount request leaves no plan;
///  root's later pass refuses to carry the unmount out,
///  the worktree stays mounted,
///  and `cancel-worktree-removal` finishes it.
/// Why:
///  A kill is not a command that ended cleanly,
///  and the request it left must not unmount the clone later either.
///  The cancel command is the way back.
#[test]
fn zfs_refused_removal_guest_the_killed_command_leaves_the_worktree_mounted() {
    if !in_the_guest() {
        return;
    }
    println!("REFUSED-REMOVAL arm=killed phase=start");
    let arm: Arm = Arm::make(222);
    arm.attach_at_the_slot();
    let slot: std::path::PathBuf = arm.place.slot.clone();
    let holder: Child = a_holder_of_the_clone(slot.as_path());
    wait_for_the_holder(&holder, slot.as_path());
    let link: std::path::PathBuf = arm.the_git_a_person_types();
    let mut command: Command = arm.a_command_of_the_persons(arm.checkout.as_path(), link.as_path());
    command
        .args(["worktree", "remove", shown(slot.as_path())])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child: Child = spawn_owned(&mut command).expect("the removal starts");
    wait_for_the_unmount_request(&arm);
    let _killed: std::io::Result<()> = child.kill();
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(child, A_HOLDERS_END_DEADLINE);
    end_the_holder(holder);
    let after: Run = sweep();
    assert_eq!(
        after.status,
        Some(0),
        "the later root pass runs: {}",
        after.said
    );
    assert!(
        after.said.contains("refused") && after.said.contains("removal-request"),
        "the root pass refuses the killed command's request: {}",
        after.said
    );
    assert!(
        mount_row(slot.as_path()).is_some(),
        "the worktree is still mounted after the root pass: {}",
        after.said
    );
    assert_eq!(
        std::fs::read_to_string(slot.join("a.txt")).expect("the worktree's file reads"),
        "the arm's own file\n",
        "the worktree keeps its file"
    );
    let sweeper: Child = arm.start_the_sweeper();
    let cancelled: std::process::Output = arm.wrapper_git(&[
        "monochromatic-git-policy-cli",
        "cancel-worktree-removal",
        "fix-flaky-test",
    ]);
    arm.stop_the_sweeper(sweeper);
    let report: String = Arm::said(&cancelled);
    assert_eq!(
        cancelled.status.code(),
        Some(0),
        "the cancel command finishes the killed removal with status zero: {report}"
    );
    assert!(
        report.contains("cancelled the removal of `fix-flaky-test`"),
        "the cancel command reports the reversal: {report}"
    );
    assert!(
        mount_row(slot.as_path()).is_some(),
        "the clone stands at its slot after the cancel command"
    );
    println!(
        "REFUSED-REMOVAL arm=killed request=refused worktree=mounted file=kept cancel=reversed"
    );
    println!("REFUSED-REMOVAL arm=killed done");
    arm.tear_down();
}

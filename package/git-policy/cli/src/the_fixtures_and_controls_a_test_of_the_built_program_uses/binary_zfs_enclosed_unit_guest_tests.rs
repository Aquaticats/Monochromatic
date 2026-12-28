//! What:
//!  The enclosed-unit guest arm of issue 7037:
//!  a systemd unit built like a Pi run's enclosure holds a copy of every worktree mount,
//!  its task works in one worktree,
//!  its mount namespace hides its own /proc so the handler's table read from inside cannot find mountinfo,
//!  and the removal of another worktree goes through while the unit runs.
//! Why:
//!  Only a real pool and a real unit's mount namespace show whether a holder that uses no file
//!  in the worktree blocks its removal;
//!  the hidden /proc makes the handler's preflight keep the namespace as one whose table it could not read,
//!  which is the blind read an enclosed unit's user-namespace mount table can give.
//!  The arm runs where `CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST` names the guest and prints `SKIP` elsewhere.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const unit = startEnclosedUnit(arm, otherWorktree);
//! const said = arm.wrapperGit(['worktree', 'remove', slot]);
//! expect(said.status).toBe(0);
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    shown,
};
use super::zfs_sweep_guest::command_ok;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::Path;
use std::process::{
    Command,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

/// The variable the guest driver sets for this arm.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_ENCLOSED_UNIT_GUEST";

/// The transient unit's name.
const UNIT_NAME: &str = "qk-enclosed-unit";

/// How long the unit may take to report its main process.
const UNIT_START_WAIT: Duration = Duration::from_secs(15);

/// The bound every command of this arm runs under.
const COMMAND_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

/// Whether this run is inside the guest the driver named.
fn in_this_guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP worktree_clone_removal_proof_and_plan::enclosed_unit_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// The running enclosed unit,
/// stopped when the scene ends however it ends.
struct EnclosedUnit {
    name: String,
}

impl Drop for EnclosedUnit {
    fn drop(&mut self) {
        let mut command: Command = Command::new("systemctl");
        command.args(["stop", self.name.as_str()]);
        let _stopped: std::io::Result<Output> =
            output_of_within_bound(&mut command, COMMAND_CEILING);
    }
}

/// The main process number the manager reports for the unit,
/// waiting until it answers one.
fn main_pid_of(unit: &str) -> String {
    let deadline: Instant = Instant::now() + UNIT_START_WAIT;
    loop {
        let mut command: Command = Command::new("systemctl");
        command.args(["show", "--property=MainPID", "--value", unit]);
        let answer: Output =
            output_of_within_bound(&mut command, COMMAND_CEILING).expect("systemctl show runs");
        let pid: String = String::from_utf8_lossy(answer.stdout.as_slice())
            .trim()
            .to_string();
        if !pid.is_empty() && pid != "0" {
            return pid;
        }
        assert!(
            Instant::now() < deadline,
            "the enclosed unit reported no main process in time"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Wait,
/// bounded,
/// for the unit to enter its working folder and hide its own /proc.
fn wait_for_the_units_started_scene(
    pid: &str,
    folder: &Path,
) -> std::path::PathBuf {
    let deadline: Instant = Instant::now() + UNIT_START_WAIT;
    loop {
        let cwd: std::io::Result<std::path::PathBuf> =
            std::fs::read_link(format!("/proc/{pid}/cwd"));
        let hidden: bool = !Path::new(format!("/proc/{pid}/root/proc/mountinfo").as_str()).exists();
        match cwd.as_ref() {
            Ok(found) if found == folder && hidden => return found.clone(),
            Ok(_) | Err(_) => {}
        }
        assert!(
            Instant::now() < deadline,
            "the unit's working folder becomes {} and its /proc hides in time; the folder was {cwd:?} and hidden was {hidden}",
            folder.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Start a unit enclosed the way the Pi launcher encloses a run,
/// with its task working in another worktree.
fn start_enclosed_unit(
    arm: &Arm,
    other_worktree: &Path,
) -> EnclosedUnit {
    let cache: std::path::PathBuf = arm.checkout.join(".cache");
    std::fs::create_dir_all(cache.as_path()).expect("the checkout's cache folder is made");
    let properties: String = format!(
        "{} {} {}",
        shown(other_worktree),
        shown(arm.place.common.as_path()),
        shown(cache.as_path())
    );
    let mut command: Command = Command::new("systemd-run");
    command.args([
        "--system",
        "--collect",
        "--property=PrivateUsers=yes",
        &format!("--unit={UNIT_NAME}"),
        &format!("--property=ReadOnlyPaths={}", shown(arm.checkout.as_path())),
        &format!("--property=ReadWritePaths={properties}"),
        &format!("--working-directory={}", shown(other_worktree)),
        "--",
        "/usr/bin/unshare",
        "--user",
        "--map-root-user",
        "--mount",
        "--propagation",
        "unchanged",
        "/bin/sh",
        "-c",
        "mount --make-rslave /proc; mount -t tmpfs tmpfs /proc; sleep 900",
    ]);
    let started: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("systemd-run starts the enclosed unit");
    assert!(
        started.status.success(),
        "systemd-run starts the enclosed unit: {}",
        String::from_utf8_lossy(started.stderr.as_slice())
    );
    let pid: String = main_pid_of(UNIT_NAME);
    let cwd: std::path::PathBuf = wait_for_the_units_started_scene(pid.as_str(), other_worktree);
    let table: String = std::fs::read_to_string(format!("/proc/{pid}/mountinfo"))
        .expect("the unit's mount table reads");
    let slot: String = arm.place.slot.display().to_string();
    assert!(
        table.lines().any(|line| {
            return line.split(' ').nth(4) == Some(slot.as_str())
                && line.contains(arm.clone.as_str());
        }),
        "the unit holds a copy of the clone at its slot: {table}"
    );
    assert_eq!(
        cwd, other_worktree,
        "the unit's only task works in the other worktree"
    );
    assert!(
        !Path::new(format!("/proc/{pid}/root/proc/mountinfo").as_str()).exists(),
        "the unit's own /proc is hidden, so the handler's table read from inside that namespace cannot find its mountinfo"
    );
    let namespaces: String = format!(
        "user={} mnt={} ours={}",
        std::fs::read_link(format!("/proc/{pid}/ns/user"))
            .map(|path| return path.display().to_string())
            .unwrap_or_default(),
        std::fs::read_link(format!("/proc/{pid}/ns/mnt"))
            .map(|path| return path.display().to_string())
            .unwrap_or_default(),
        std::fs::read_link("/proc/self/ns/user")
            .map(|path| return path.display().to_string())
            .unwrap_or_default()
    );
    println!("ENCLOSED-UNIT unit=started pid={pid} {namespaces}");
    return EnclosedUnit {
        name: String::from(UNIT_NAME),
    };
}

/// The enclosed-unit scene of issue 7037.
#[test]
fn zfs_enclosed_unit_guest() {
    if !in_this_guest() {
        return;
    }
    let arm: Arm = Arm::make(223);
    arm.attach_at_the_slot();
    let other: std::path::PathBuf = arm
        .checkout
        .join(".claude")
        .join("worktrees")
        .join("enclosed-run-worktree");
    command_ok(
        "git",
        &[
            "-C",
            shown(arm.checkout.as_path()),
            "worktree",
            "add",
            "--quiet",
            shown(other.as_path()),
            "HEAD",
        ],
    );
    let unit: EnclosedUnit = start_enclosed_unit(&arm, other.as_path());
    let sweeper = arm.start_the_sweeper();
    let removed: Output = arm.wrapper_git(&["worktree", "remove", shown(arm.place.slot.as_path())]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&removed);
    assert_eq!(
        removed.status.code(),
        Some(0),
        "the removal of a worktree the enclosed unit does not work in goes through: {said}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone dataset is gone while the unit runs: {said}"
    );
    assert!(
        !arm.place.slot.exists(),
        "the removed worktree's slot is gone: {said}"
    );
    assert!(
        other.exists(),
        "the unit's own worktree stands after the removal"
    );
    println!("ENCLOSED-UNIT arm=idle-copy worktree=gone clone=gone");
    drop(unit);
    arm.tear_down();
}

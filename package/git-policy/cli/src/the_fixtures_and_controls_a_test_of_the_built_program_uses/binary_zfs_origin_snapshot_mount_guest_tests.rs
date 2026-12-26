//! What:
//!  The root half's origin snapshot mount in the throwaway ZFS guest:
//!  a real snapshot mounted read-only at a private path by the installed handler,
//!  the snapshot's content read by the checkout's account,
//!  a write refused,
//!  another account refused,
//!  the mount seen in the real mount table,
//!  the handler killed between the mount and its receipt,
//!  a killed add's mount taken away by the next sweep,
//!  and the unmount taken by its own request.
//! Why:
//!  The unit controls drive a fake device and fake kernel calls;
//!  only a real OpenZFS pool proves the snapshot source mounts at all,
//!  that the attributes reach the mount table,
//!  and that the private folder's account can read it while another cannot.
//!  These arms run only where `CLI_GIT_ZFS_ORIGIN_SNAPSHOT_GUEST` names the guest,
//!  and every other machine prints one SKIP line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!process.env.CLI_GIT_ZFS_ORIGIN_SNAPSHOT_GUEST) return print('SKIP');
//! const receipt = sweep(); expect(mountRow(privatePath)).toContain('ro,nosuid,nodev,noexec');
//! ```

#![cfg(target_os = "linux")]

use crate::support_installed_name::installed_name;
use crate::support_observation_bound::wait_under_bound;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::support_observation_bound_what_the_wait_answers_with::{
    Answer,
    LineBound,
};
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ZfsDatasetReader,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use std::os::unix::fs::{
    MetadataExt as _,
    PermissionsExt as _,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The variable the add suite's guest driver sets.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_ADD_GUEST";

/// The pool the add suite's guest driver prepared.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_ADD_POOL";

/// The OpenZFS userspace the add suite's guest commands need.
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_ADD_SBIN";

/// The checkout parent the arm makes for the reading account.
const CHECKOUT_PARENT_VARIABLE: &str = "CLI_GIT_ZFS_ORIGIN_SNAPSHOT_PARENT";

/// The account that owns the checkout and may read the private mount.
const READING_ACCOUNT: &str = "frozenlooker";

/// Another account that must be refused the private mount.
const OTHER_ACCOUNT: &str = "otherlooker";

/// The file the checkout holds and the snapshot carries.
const SNAPSHOT_FILE: &str = "frozen.txt";

/// The bytes the snapshot file carries.
const SNAPSHOT_BYTES: &str = "bytes frozen in the origin snapshot\n";

/// The request property the handler reads on the clone.
const REQUEST_PROPERTY: &str = "org.monochromatic:git-worktree-origin-snapshot-mount-request";

/// The folder under `/run` the handler mounts into.
const MOUNTS_FOLDER: &str = "/run/git-worktree-clone-mount-sweeps/origin-snapshots";

/// The folder under `/run` the handler files receipts into.
const RECEIPTS_FOLDER: &str = "/run/git-worktree-origin-snapshot-mount-results";

/// The test-only stop switch that kills the handler between mount and receipt.
const STOP_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ORIGIN_SNAPSHOT_STOP_AFTER";

/// The container leaf the design gives the clones.
const CONTAINER_LEAF: &str = "fsn-clones";

/// The oldest origin snapshot prefix the sweep accepts.
const ORIGIN_PREFIX: &str = "git-worktree-clone-origin-";

/// How long one command of this arm may take.
const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;

/// The waits between two looks at a file a sweep writes.
const POLL: Duration = Duration::from_millis(100);

/// How long one sweep's receipt or mount row is waited for.
const WAIT: Duration = Duration::from_secs(60);

/// Whether this run is inside the guest,
/// or a skip line on every other machine.
fn guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP zfs_origin_snapshot_mount_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

fn required(variable: &str) -> String {
    return std::env::var(variable).unwrap_or_else(|_error| {
        panic!("{variable} is unset inside the guest, so this arm has no fixture to run against")
    });
}

fn output_of_command(command: &mut Command) -> Output {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child: Child = spawn_owned(command)
        .unwrap_or_else(|error| panic!("a command of this arm could not start: {error}"));
    let pid: libc::pid_t = child.id() as libc::pid_t;
    let answer: Answer = wait_under_bound(
        child,
        Some(pid),
        LineBound {
            kept: COMMAND_CEILING,
            stated: None,
        },
        b"",
    );
    answer.refuse_a_second_ending("a command this arm started", None);
    return Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

fn ensured_account(name: &str) -> u32 {
    let check: Output = output_of_command(Command::new("id").arg(name));
    if !check.status.success() {
        let made: Output = output_of_command(Command::new("useradd").args(["--create-home", name]));
        assert!(
            made.status.success(),
            "useradd {name} was refused: {}",
            String::from_utf8_lossy(made.stderr.as_slice())
        );
    }
    let home: PathBuf = PathBuf::from(format!("/home/{name}"));
    return std::fs::metadata(home.as_path())
        .unwrap_or_else(|error| panic!("{} cannot be read: {error}", home.display()))
        .uid();
}

fn zfs(
    sbin: &str,
    arguments: &[&str],
) -> (bool, String, String) {
    let path: String =
        format!("{sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
    let output: Output =
        output_of_command(Command::new("zfs").args(arguments).env("PATH", path).env(
            "LD_LIBRARY_PATH",
            format!("{}/lib", sbin.trim_end_matches("/sbin")),
        ));
    return (
        output.status.success(),
        String::from_utf8_lossy(output.stdout.as_slice()).to_string(),
        String::from_utf8_lossy(output.stderr.as_slice()).to_string(),
    );
}

fn zfs_ok(
    sbin: &str,
    arguments: &[&str],
) {
    let (ok, _out, error): (bool, String, String) = zfs(sbin, arguments);
    assert!(ok, "zfs {arguments:?} was refused: {error}");
}

fn zfs_ignored(
    sbin: &str,
    arguments: &[&str],
) {
    let _answer: (bool, String, String) = zfs(sbin, arguments);
}

fn run_as(
    account: &str,
    script: &str,
) -> Output {
    let mut command: Command = Command::new("su");
    command.args(["-s", "/bin/sh", account, "-c", script]);
    return output_of_command(&mut command);
}

/// What one handler run answered.
struct HandlerRun {
    status: Option<i32>,
    said: String,
}

fn run_handler(stop_after: Option<&str>) -> HandlerRun {
    super::super::zfs_sweep_guest::forget_the_sweep_window();
    let binary: PathBuf = installed_name("origin-snapshot");
    let mut command: Command = Command::new(binary);
    if let Some(step) = stop_after {
        command.env(STOP_VARIABLE, step);
    }
    let output: Output = output_of_command(&mut command);
    return HandlerRun {
        status: output.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        ),
    };
}

fn mount_row(folder: &Path) -> Option<String> {
    let table: String = std::fs::read_to_string("/proc/self/mountinfo")
        .expect("the arm reads this process's mount table");
    let wanted: String = folder.display().to_string();
    return table
        .lines()
        .find(|line| return line.split(' ').nth(4) == Some(wanted.as_str()))
        .map(|line| return String::from(line));
}

fn wait_for_mount_row(folder: &Path) -> Option<String> {
    let started: Instant = Instant::now();
    while started.elapsed() < WAIT {
        if let Some(row) = mount_row(folder) {
            return Some(row);
        }
        std::thread::sleep(POLL);
    }
    return None;
}

fn receipt_text(clone_guid: &str) -> Option<String> {
    let path: PathBuf = Path::new(RECEIPTS_FOLDER).join(clone_guid);
    return std::fs::read_to_string(path.as_path()).ok();
}

fn wait_for_receipt_nonce(
    clone_guid: &str,
    nonce: &str,
) -> String {
    let started: Instant = Instant::now();
    while started.elapsed() < WAIT {
        if let Some(text) = receipt_text(clone_guid)
            && text.contains(nonce)
        {
            return text;
        }
        std::thread::sleep(POLL);
    }
    panic!("no receipt under {RECEIPTS_FOLDER}/{clone_guid} carried nonce {nonce}");
}

fn request_text(
    operation: &str,
    nonce: &str,
    clone_guid: u64,
    snapshot_guid: u64,
    createtxg: u64,
    account: u32,
    owner_pid: i64,
    owner_birth: &str,
) -> String {
    return format!(
        "v1|{nonce}|{operation}|{clone_guid}|{snapshot_guid}|{createtxg}|{account}|{owner_pid}|{owner_birth}"
    );
}

fn set_request(
    sbin: &str,
    clone: &str,
    value: &str,
) {
    zfs_ok(
        sbin,
        &["set", format!("{REQUEST_PROPERTY}={value}").as_str(), clone],
    );
}

struct Owner {
    child: Child,
    pid: i64,
    birth: String,
}

impl Owner {
    fn started() -> Self {
        let mut command: Command = Command::new("sleep");
        command
            .arg("600")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child: Child = spawn_owned(&mut command).expect("the owner process starts");
        let pid: i64 = child.id() as i64;
        let birth: String = process_birth_identity(pid)
            .expect("the owner's birth identity reads")
            .expect("the owner process is alive");
        return Self {
            child,
            pid,
            birth,
        };
    }

    fn end(mut self) {
        let _killed: std::io::Result<()> = self.child.kill();
        let _reaped: std::io::Result<std::process::ExitStatus> =
            wait_within(self.child, COMMAND_CEILING);
    }
}

#[test]
fn the_origin_snapshot_mounts_read_only_at_a_private_path_and_goes_on_its_own_request() {
    if !guest() {
        return;
    }
    let pool: String = required(POOL_VARIABLE);
    let sbin: String = required(SBIN_VARIABLE);
    let parent_text: String = std::env::var(CHECKOUT_PARENT_VARIABLE)
        .unwrap_or_else(|_error| return String::from("/home/frozenlooker"));
    let reading_uid: u32 = ensured_account(READING_ACCOUNT);
    let _other_uid: u32 = ensured_account(OTHER_ACCOUNT);
    let checkout: PathBuf = PathBuf::from(parent_text.as_str()).join("Monochromatic");
    let account: u32 = std::fs::metadata(parent_text.as_str())
        .unwrap_or_else(|error| panic!("{parent_text} cannot be read: {error}"))
        .uid();
    assert_eq!(
        account, reading_uid,
        "the checkout parent belongs to {READING_ACCOUNT}"
    );

    let base: String = format!("{pool}/origin-snapshot");
    let checkout_dataset: String = format!("{base}/checkout");
    let container: String = format!("{base}/{CONTAINER_LEAF}");
    zfs_ignored(&sbin, &["destroy", "-r", "-f", base.as_str()]);
    zfs_ok(
        &sbin,
        &["create", "-p", "-o", "mountpoint=none", base.as_str()],
    );
    zfs_ok(
        &sbin,
        &[
            "create",
            "-o",
            format!("mountpoint={}", checkout.display()).as_str(),
            checkout_dataset.as_str(),
        ],
    );
    let _made: std::io::Result<()> =
        std::fs::create_dir_all(checkout.join(".claude").join("worktrees").as_path());
    let output: Output = output_of_command(Command::new("chown").args([
        "-R",
        READING_ACCOUNT,
        checkout.display().to_string().as_str(),
    ]));
    assert!(
        output.status.success(),
        "the checkout cannot be given to {READING_ACCOUNT}"
    );
    let _made_mount: Output = output_of_command(
        Command::new("mount").args(["--make-shared", checkout.display().to_string().as_str()]),
    );
    zfs_ok(
        &sbin,
        &[
            "create",
            "-o",
            "mountpoint=legacy",
            "-o",
            "canmount=off",
            "-o",
            "setuid=off",
            "-o",
            "devices=off",
            container.as_str(),
        ],
    );
    let file: PathBuf = checkout.join(SNAPSHOT_FILE);
    std::fs::write(file.as_path(), SNAPSHOT_BYTES.as_bytes())
        .expect("the snapshot file is written");
    let _chown_file: Output = output_of_command(
        Command::new("chown").args([READING_ACCOUNT, file.display().to_string().as_str()]),
    );
    std::fs::set_permissions(file.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("the snapshot file holds its mode");
    let snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}frozen");
    zfs_ok(&sbin, &["snapshot", snapshot.as_str()]);
    let slot: &str = "frozen-clone";
    let clone: String = format!("{container}/{slot}");
    zfs_ok(&sbin, &["clone", snapshot.as_str(), clone.as_str()]);

    let reader: ZfsDatasetReader = ZfsDatasetReader::open().expect("the guest's ZFS device opens");
    let snapshot_identity = reader
        .identity(snapshot.as_str())
        .expect("the snapshot reads");
    let clone_identity = reader.identity(clone.as_str()).expect("the clone reads");
    let snapshot_guid: u64 = snapshot_identity.stats.dds_guid;
    let createtxg: u64 = snapshot_identity.stats.dds_creation_txg;
    let clone_guid: u64 = clone_identity.stats.dds_guid;
    let clone_guid_text: String = clone_guid.to_string();

    super::super::zfs_sweep_guest::make_the_slot(checkout.as_path(), slot);
    super::super::zfs_sweep_guest::write_passing_probe_record();
    super::super::zfs_sweep_guest::prepare_the_store(checkout.as_path());
    super::super::zfs_sweep_guest::write_configuration(
        checkout.as_path(),
        Some(container.as_str()),
        Some(checkout_dataset.as_str()),
    );

    let owner: Owner = Owner::started();
    let nonce: &str = "0123456789abcdef0123456789abcdef";
    let mount_value: String = request_text(
        "mount",
        nonce,
        clone_guid,
        snapshot_guid,
        createtxg,
        account,
        owner.pid,
        owner.birth.as_str(),
    );
    set_request(&sbin, clone.as_str(), mount_value.as_str());
    let first: HandlerRun = run_handler(None);
    assert_eq!(
        first.status,
        Some(0),
        "the handler sweep exits successfully: {}",
        first.said
    );
    let private: PathBuf = Path::new(MOUNTS_FOLDER).join(nonce).join("snapshot");
    let row: String = wait_for_mount_row(private.as_path()).unwrap_or_else(|| {
        panic!(
            "the snapshot mount is not in the real mount table at {}",
            private.display()
        )
    });
    assert!(
        row.contains(" - zfs ") && row.contains(snapshot.as_str()),
        "the mount row names the snapshot source: {row}"
    );
    assert!(
        row.contains("ro")
            && row.contains("nosuid")
            && row.contains("nodev")
            && row.contains("noexec"),
        "the mount row carries read-only, nosuid, nodev and noexec: {row}"
    );
    println!("ORIGIN-SNAPSHOT mount-row={row}");
    let receipt: String = wait_for_receipt_nonce(clone_guid_text.as_str(), nonce);
    assert!(
        receipt.contains("operation mount") && receipt.contains("outcome done"),
        "the mount receipt is done: {receipt}"
    );
    assert!(
        receipt.contains(private.display().to_string().as_str()),
        "the receipt names the private path: {receipt}"
    );

    let read: Output = run_as(
        READING_ACCOUNT,
        format!("cat {}", private.join(SNAPSHOT_FILE).display()).as_str(),
    );
    assert!(
        read.status.success(),
        "the checkout's account reads the snapshot: {}",
        String::from_utf8_lossy(read.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(read.stdout.as_slice()).as_ref(),
        SNAPSHOT_BYTES
    );
    let wrote: Output = run_as(
        READING_ACCOUNT,
        format!(
            "sh -c 'echo changed >> {}'",
            private.join(SNAPSHOT_FILE).display()
        )
        .as_str(),
    );
    assert!(
        !wrote.status.success(),
        "a write to the snapshot mount is refused"
    );
    let written_error: String = String::from_utf8_lossy(wrote.stderr.as_slice()).to_string();
    assert!(
        written_error.to_lowercase().contains("read-only"),
        "the write refusal names the read-only filesystem: {written_error}"
    );
    let record_for_account: PathBuf =
        Path::new("/run/git-worktree-clone-mount-sweeps/origin-snapshots/records")
            .join(clone_guid_text.as_str());
    let record_read: Output = run_as(
        READING_ACCOUNT,
        format!("cat {}", record_for_account.display()).as_str(),
    );
    assert!(
        record_read.status.success(),
        "the owning account reads its record: {}",
        String::from_utf8_lossy(record_read.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(record_read.stdout.as_slice()).contains(nonce),
        "the owning account reads the nonce from its record"
    );
    let other: Output = run_as(
        OTHER_ACCOUNT,
        format!("cat {}", private.join(SNAPSHOT_FILE).display()).as_str(),
    );
    assert!(
        !other.status.success(),
        "another account is refused the private snapshot mount"
    );
    let nonce_folder: PathBuf = Path::new(MOUNTS_FOLDER).join(nonce);
    let other_nonce: Output = run_as(
        OTHER_ACCOUNT,
        format!("ls {}", nonce_folder.display()).as_str(),
    );
    assert!(
        !other_nonce.status.success(),
        "another account cannot enter the private folder or list the nonce"
    );
    let other_record: Output = run_as(
        OTHER_ACCOUNT,
        format!("cat {}", record_for_account.display()).as_str(),
    );
    assert!(
        !other_record.status.success(),
        "another account cannot read the record or its nonce"
    );
    println!(
        "ORIGIN-SNAPSHOT read-by-account=yes write-refused=yes other-account-refused=yes record-by-account=yes other-record-refused=yes"
    );

    // Another mount stands beside the wrapper's own, and the mount point is exchanged for a link to it.
    let other_mount: PathBuf = PathBuf::from("/root/origin-snapshot-other-mount");
    let _made_other: std::io::Result<()> = std::fs::create_dir_all(other_mount.as_path());
    let mounted_other: Output = output_of_command(
        Command::new("mount")
            .args(["-t", "tmpfs", "tmpfs"])
            .arg(other_mount.as_path()),
    );
    assert!(
        mounted_other.status.success(),
        "the other mount stands: {}",
        String::from_utf8_lossy(mounted_other.stderr.as_slice())
    );
    // The account must not be able to write into the root's private folder.
    let account_wrote: Output = run_as(
        READING_ACCOUNT,
        format!("touch {}/planted", nonce_folder.display()).as_str(),
    );
    let account_could_write: bool = account_wrote.status.success();
    let moved: PathBuf = nonce_folder.join("moved");
    // The account tries first, as the finding's steps do: it renames the mount point inside the folder.
    let account_moved: Output = run_as(
        READING_ACCOUNT,
        format!("mv {} {}", private.display(), moved.display()).as_str(),
    );
    if account_moved.status.success() {
        assert!(
            mount_row(moved.as_path()).is_some(),
            "the account's rename carried the wrapper's own mount"
        );
        let linked: Output = run_as(
            READING_ACCOUNT,
            format!("ln -s {} {}", other_mount.display(), private.display()).as_str(),
        );
        assert!(
            linked.status.success(),
            "the link to the other mount: {}",
            String::from_utf8_lossy(linked.stderr.as_slice())
        );
    } else {
        // The mount resides under the guest's shared /run, so the arm makes that mount private to move it.
        let private_propagation: Output = output_of_command(
            Command::new("mount")
                .args(["--make-private"])
                .arg(MOUNTS_FOLDER),
        );
        assert!(
            private_propagation.status.success(),
            "the mount holding the private folder is made private: {}",
            String::from_utf8_lossy(private_propagation.stderr.as_slice())
        );
        std::fs::create_dir_all(moved.as_path()).expect("the moved folder");
        let moved_mount: Output = output_of_command(
            Command::new("mount")
                .args(["--move"])
                .arg(private.as_path())
                .arg(moved.as_path()),
        );
        assert!(
            moved_mount.status.success(),
            "the wrapper's own mount moves: {}",
            String::from_utf8_lossy(moved_mount.stderr.as_slice())
        );
        let _removed_plain: std::io::Result<()> = std::fs::remove_dir(private.as_path());
        std::os::unix::fs::symlink(other_mount.as_path(), private.as_path())
            .expect("the link to the other mount");
    }
    let unmount_value: String = request_text(
        "unmount",
        nonce,
        clone_guid,
        snapshot_guid,
        createtxg,
        account,
        owner.pid,
        owner.birth.as_str(),
    );
    set_request(&sbin, clone.as_str(), unmount_value.as_str());
    let unmounting: HandlerRun = run_handler(None);
    assert_eq!(
        unmounting.status,
        Some(0),
        "the unmount sweep exits successfully: {}",
        unmounting.said
    );
    assert!(
        mount_row(other_mount.as_path()).is_some(),
        "the other mount still stands: the unmount never followed the link"
    );
    assert!(
        mount_row(moved.as_path()).is_none(),
        "the wrapper's own mount is the one unmounted by its recorded id"
    );
    assert!(
        !nonce_folder.exists(),
        "the private folder is removed after the unmount"
    );
    assert!(
        !account_could_write,
        "the checkout's account cannot write into the root's private folder"
    );
    let unmounted_other: Output =
        output_of_command(Command::new("umount").arg(other_mount.as_path()));
    assert!(
        unmounted_other.status.success(),
        "the other mount is unmounted by the arm after its check"
    );
    let _other_gone: std::io::Result<()> = std::fs::remove_dir(other_mount.as_path());
    let unmount_receipt: String = wait_for_receipt_nonce(clone_guid_text.as_str(), nonce);
    assert!(
        unmount_receipt.contains("operation unmount") && unmount_receipt.contains("outcome done"),
        "the unmount receipt is done: {unmount_receipt}"
    );
    println!("ORIGIN-SNAPSHOT unmounted-by-own-request=yes");

    // A handler killed between mounting and filing its receipt leaves the record without a mount id.
    let second_nonce: &str = "1123456789abcdef0123456789abcdef";
    let second_value: String = request_text(
        "mount",
        second_nonce,
        clone_guid,
        snapshot_guid,
        createtxg,
        account,
        owner.pid,
        owner.birth.as_str(),
    );
    set_request(&sbin, clone.as_str(), second_value.as_str());
    let killed: HandlerRun = run_handler(Some("mount"));
    assert_eq!(
        killed.status,
        Some(137),
        "the handler stops right after the mount: {}",
        killed.said
    );
    let second_private: PathBuf = Path::new(MOUNTS_FOLDER).join(second_nonce).join("snapshot");
    let standing: String = wait_for_mount_row(second_private.as_path())
        .expect("the mount made before the kill stands");
    assert!(standing.contains(" - zfs "), "{standing}");
    let record_path: PathBuf =
        Path::new("/run/git-worktree-clone-mount-sweeps/origin-snapshots/records")
            .join(clone_guid_text.as_str());
    let cut_record: String = std::fs::read_to_string(record_path.as_path())
        .expect("the record written before the mount is there");
    assert!(cut_record.contains("mountId=none"), "{cut_record}");
    let continued: HandlerRun = run_handler(None);
    assert_eq!(
        continued.status,
        Some(0),
        "the next sweep finishes the killed handler's turn: {}",
        continued.said
    );
    assert!(
        mount_row(second_private.as_path()).is_some(),
        "finishing a killed handler's turn keeps the standing mount"
    );
    let filed_again: String = wait_for_receipt_nonce(clone_guid_text.as_str(), second_nonce);
    assert!(
        filed_again.contains("operation mount") && filed_again.contains("outcome done"),
        "the receipt filed again is done: {filed_again}"
    );
    let record_after: String =
        std::fs::read_to_string(record_path.as_path()).expect("the record still stands");
    assert!(
        !record_after.contains("mountId=none"),
        "the record carries the mount id after the recovery sweep: {record_after}"
    );
    println!("ORIGIN-SNAPSHOT killed-between-mount-and-receipt=finished");

    // A killed add leaves its mount; the next sweep takes it away and files the line.
    owner.end();
    let cleanup: HandlerRun = run_handler(None);
    assert_eq!(
        cleanup.status,
        Some(0),
        "the sweep that finds the add gone exits successfully: {}",
        cleanup.said
    );
    assert!(
        cleanup.said.contains("no longer runs"),
        "the sweep says the add no longer runs: {}",
        cleanup.said
    );
    assert!(
        mount_row(second_private.as_path()).is_none(),
        "the next sweep takes away the killed add's mount"
    );
    assert!(
        !Path::new(MOUNTS_FOLDER).join(second_nonce).exists(),
        "the killed add's private folder is removed"
    );
    assert!(!record_path.exists(), "the killed add's record is removed");
    println!("ORIGIN-SNAPSHOT killed-add-mount-removed-by-next-sweep=yes");
    zfs_ignored(&sbin, &["destroy", "-r", "-f", base.as_str()]);
    // The store record names this arm's checkout, so take it away for the tests that
    // publish the design checkout's parent record after this arm.
    let _forgotten: std::io::Result<()> =
        std::fs::remove_dir_all(super::super::zfs_sweep_guest::STORE);
}

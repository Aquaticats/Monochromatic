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

/// The other filesystem the finding's link points at.
const OTHER_MOUNT: &str = "/root/origin-snapshot-other-mount";

/// The folder where the exchange helpers write their trigger,
/// readiness and answer files.
const EXCHANGE_FOLDER: &str = "/run/origin-snapshot-exchange";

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

/// Wait until one file exists and answer its bytes.
fn wait_for_file(path: &Path) -> String {
    let started: Instant = Instant::now();
    while started.elapsed() < WAIT {
        if let Ok(text) = std::fs::read_to_string(path) {
            return text;
        }
        std::thread::sleep(POLL);
    }
    panic!("the file {} was never written", path.display());
}

/// Write the exchange helper script and answer its path.
fn write_exchange_helper_script(folder: &Path) -> PathBuf {
    let script: PathBuf = folder.join("exchange.sh");
    let text: &str = "#!/bin/sh\nprintf '%s\\n' \"$$\" > \"$5.pid\"\n: > \"$5.ready\"\nn=0\nwhile [ ! -e \"$4\" ] && [ \"$n\" -lt 1200 ]; do sleep 0.05; n=$((n + 1)); done\nif [ ! -e \"$4\" ]; then exit 7; fi\nif mv \"$1\" \"$2\" 2>\"$5.err\"; then\n  if ln -s \"$3\" \"$1\" 2>>\"$5.err\"; then\n    printf 'exchange=done\\n' > \"$5\"\n  else\n    printf 'exchange=symlink-refused\\n' > \"$5\"\n    cat \"$5.err\" >> \"$5\"\n  fi\nelse\n  printf 'exchange=rename-refused\\n' > \"$5\"\n  cat \"$5.err\" >> \"$5\"\nfi\n";
    std::fs::write(script.as_path(), text.as_bytes())
        .expect("the exchange helper script is written");
    std::fs::set_permissions(script.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the exchange helper script holds its mode");
    return script;
}

/// Start one helper in a mount namespace made before the snapshot mount lands.
/// Why:
///  The kernel refuses a rename of a mount point only in the caller's own mount namespace
///  (`is_local_mountpoint` in `fs/namei.c`),
/// so a helper whose namespace was made earlier and made private sees no mount at the name,
/// may rename the folder,
/// and a standing mount in this arm's namespace goes with it.
fn start_exchange_helper(
    script: &Path,
    private: &Path,
    moved: &Path,
    trigger: &Path,
    result: &Path,
    kind: &str,
    uid: u32,
    gid: u32,
    account_makes_namespace: bool,
) -> Child {
    let mut command: Command = match kind {
        "root" => {
            let mut c: Command = Command::new("unshare");
            c.args(["--mount", "--propagation", "private", "sh"])
                .arg(script)
                .arg(private)
                .arg(moved)
                .arg(OTHER_MOUNT)
                .arg(trigger)
                .arg(result);
            c
        }
        _ if account_makes_namespace => {
            // The shell words the account's own namespace helper runs.
            let inner: String = format!(
                "unshare --user --map-root-user --mount --propagation private sh {} {} {} {} {} {}",
                script.display(),
                private.display(),
                moved.display(),
                OTHER_MOUNT,
                trigger.display(),
                result.display()
            );
            let mut c: Command = Command::new("su");
            c.args(["-s", "/bin/sh", READING_ACCOUNT, "-c", inner.as_str()]);
            c
        }
        _ => {
            let mut c: Command = Command::new("unshare");
            // The command that makes the namespace as root and then becomes the account.
            let inner: String = format!(
                "exec setpriv --reuid={uid} --regid={gid} --clear-groups sh {} {} {} {} {} {}",
                script.display(),
                private.display(),
                moved.display(),
                OTHER_MOUNT,
                trigger.display(),
                result.display()
            );
            c.args([
                "--mount",
                "--propagation",
                "private",
                "sh",
                "-c",
                inner.as_str(),
            ]);
            c
        }
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return spawn_owned(&mut command).expect("the exchange helper starts");
}

/// Give the arm's fixture back:
/// unmount what the arm mounted,
/// remove its folders and destroy its dataset.
/// Why:
///  A failed run leaves the snapshot mount,
/// the other mount and the private folders behind;
///  the next run on the same guest starts from a clean fixture only if the failed run cleaned them too.
fn clean_fixture(
    sbin: &str,
    base: &str,
    checkout: &Path,
) {
    if let Ok(listed) = std::fs::read_dir(EXCHANGE_FOLDER) {
        for entry in listed.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".pid")
                && let Ok(text) = std::fs::read_to_string(entry.path())
                && let Ok(pid) = text.trim().parse::<libc::pid_t>()
            {
                let _killed: libc::c_int = unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
    }
    let other: String = String::from(OTHER_MOUNT);
    let checkout_text: String = checkout.display().to_string();
    let table: String = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let mut points: Vec<String> = Vec::new();
    for line in table.lines() {
        let Some(point) = line.split(' ').nth(4) else {
            continue;
        };
        if point.starts_with(MOUNTS_FOLDER) || point == other || point == checkout_text {
            points.push(String::from(point));
        }
    }
    points.sort_by_key(|point| return std::cmp::Reverse(point.len()));
    for point in points {
        if let Ok(named) = std::ffi::CString::new(point.as_str()) {
            let _taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), libc::MNT_DETACH) };
        }
    }
    for folder in [
        "/run/git-worktree-clone-mount-sweeps",
        EXCHANGE_FOLDER,
        "/etc/monochromatic-git-policy-cli",
        "/run/git-worktree-clone-mount-probe",
        "/var/lib/monochromatic-git-policy-cli",
        "/run/git-worktree-origin-snapshot-mount-results",
        OTHER_MOUNT,
    ] {
        let _ = std::fs::remove_dir_all(folder);
    }
    let _ = std::fs::remove_dir_all(checkout);
    zfs_ignored(sbin, &["destroy", "-r", "-f", base]);
}

/// Cleans the fixture when a run ends,
/// by its own end or by a panic.
struct OriginFixtureCleanup {
    sbin: String,
    base: String,
    checkout: PathBuf,
}

impl Drop for OriginFixtureCleanup {
    fn drop(&mut self) {
        clean_fixture(
            self.sbin.as_str(),
            self.base.as_str(),
            self.checkout.as_path(),
        );
    }
}

/// Let one helper act,
/// and answer whether its exchange happened and what it said.
fn finish_exchange_helper(
    child: Child,
    trigger: &Path,
    result: &Path,
) -> (bool, String) {
    let _ = std::fs::write(trigger, b"go\n");
    let status: std::process::ExitStatus =
        wait_within(child, COMMAND_CEILING).expect("the exchange helper ends under the ceiling");
    let said: String = std::fs::read_to_string(result).unwrap_or_default();
    return (status.success() && said.starts_with("exchange=done"), said);
}

/// Stop one helper that the run does not need.
fn stop_exchange_helper(mut child: Child) {
    let _ = child.kill();
    let _ = wait_within(child, COMMAND_CEILING);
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
    let mut command: Command = if crate::zfs_zed_profile_is_enforced() {
        let mut wrapped: Command = Command::new("aa-exec");
        wrapped.args(["--profile", "zed", "--"]).arg(binary.as_path());
        wrapped
    } else {
        Command::new(binary)
    };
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
    clean_fixture(sbin.as_str(), base.as_str(), checkout.as_path());
    let _cleanup: OriginFixtureCleanup = OriginFixtureCleanup {
        sbin: sbin.clone(),
        base: base.clone(),
        checkout: checkout.clone(),
    };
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

    let account_userns: Output = run_as(
        READING_ACCOUNT,
        "unshare --user --map-root-user --mount --propagation private true",
    );
    let account_makes_namespace: bool = account_userns.status.success();
    if account_makes_namespace {
        println!(
            "ORIGIN-SNAPSHOT helper-namespace=account-user the account makes its own user and mount namespace"
        );
    } else {
        println!(
            "ORIGIN-SNAPSHOT helper-namespace=root-made-private-mount-namespace the account's own user namespace was refused: {}",
            String::from_utf8_lossy(account_userns.stderr.as_slice()).trim()
        );
    }
    let _ = std::fs::remove_dir_all(EXCHANGE_FOLDER);
    std::fs::create_dir_all(EXCHANGE_FOLDER).expect("the exchange helper folder is made");
    std::fs::set_permissions(EXCHANGE_FOLDER, std::fs::Permissions::from_mode(0o777))
        .expect("the exchange helper folder is writable by the account");
    let exchange_script: PathBuf = write_exchange_helper_script(Path::new(EXCHANGE_FOLDER));
    let nonce: &str = "0123456789abcdef0123456789abcdef";
    let private: PathBuf = Path::new(MOUNTS_FOLDER).join(nonce).join("snapshot");
    let nonce_folder: PathBuf = Path::new(MOUNTS_FOLDER).join(nonce);
    let moved: PathBuf = nonce_folder.join("moved");
    let other_mount: PathBuf = PathBuf::from(OTHER_MOUNT);
    let account_trigger: PathBuf = Path::new(EXCHANGE_FOLDER).join("account.trigger");
    let account_result: PathBuf = Path::new(EXCHANGE_FOLDER).join("account.result");
    let root_trigger: PathBuf = Path::new(EXCHANGE_FOLDER).join("root.trigger");
    let root_result: PathBuf = Path::new(EXCHANGE_FOLDER).join("root.result");
    let account_gid: u32 = std::fs::metadata(parent_text.as_str())
        .unwrap_or_else(|error| panic!("{parent_text} cannot be read: {error}"))
        .gid();
    let account_helper: Child = start_exchange_helper(
        exchange_script.as_path(),
        private.as_path(),
        moved.as_path(),
        account_trigger.as_path(),
        account_result.as_path(),
        "account",
        reading_uid,
        account_gid,
        account_makes_namespace,
    );
    let root_helper: Child = start_exchange_helper(
        exchange_script.as_path(),
        private.as_path(),
        moved.as_path(),
        root_trigger.as_path(),
        root_result.as_path(),
        "root",
        0,
        0,
        account_makes_namespace,
    );
    let account_ready: PathBuf = PathBuf::from(format!("{}.ready", account_result.display()));
    let root_ready: PathBuf = PathBuf::from(format!("{}.ready", root_result.display()));
    let _account_ready: String = wait_for_file(account_ready.as_path());
    let _root_ready: String = wait_for_file(root_ready.as_path());
    let owner: Owner = Owner::started();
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
    // The account tries first, as the finding's steps do: it renames the mount point inside its helper namespace.
    let (account_exchanged, account_said): (bool, String) = finish_exchange_helper(
        account_helper,
        account_trigger.as_path(),
        account_result.as_path(),
    );
    println!(
        "ORIGIN-SNAPSHOT account-exchange={} said={}",
        if account_exchanged {
            "succeeded"
        } else {
            "refused"
        },
        account_said.trim()
    );
    if !account_exchanged {
        // The account was refused the exchange, so root does the same exchange through its own helper.
        let (root_exchanged, root_said): (bool, String) =
            finish_exchange_helper(root_helper, root_trigger.as_path(), root_result.as_path());
        println!(
            "ORIGIN-SNAPSHOT root-exchange={} said={}",
            if root_exchanged {
                "succeeded"
            } else {
                "refused"
            },
            root_said.trim()
        );
        assert!(
            root_exchanged,
            "the root's exchange through a private mount namespace succeeds: {root_said}"
        );
    } else {
        stop_exchange_helper(root_helper);
    }
    assert!(
        mount_row(moved.as_path()).is_some(),
        "the wrapper's own mount followed the rename to {}: no mount row",
        moved.display()
    );
    assert!(
        std::fs::symlink_metadata(private.as_path())
            .map(|meta| return meta.file_type().is_symlink())
            .unwrap_or(false),
        "the link to the other mount stands at {}",
        private.display()
    );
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
    let other_row: Option<String> = mount_row(other_mount.as_path());
    assert!(
        other_row.is_some(),
        "the other mount is gone after the unmount request: the unmount followed the link at {}; handler said: {}",
        other_mount.display(),
        unmounting.said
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
        !account_exchanged,
        "the account's exchange is refused: {account_said}"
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

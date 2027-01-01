//! What:
//! Tests of remembering a checkout and judging it by a real mount,
//! run inside a private user and mount namespace of the test's own.
//! Why:
//! The mount table of `/proc/self/mountinfo` must agree with a real bind mount,
//! and a mount operation must never touch the mounts of the computer the tests run on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // remembered-checkout-on-its-real-mount.unit.test.ts
//! ```

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process starter that runs this test in its namespace.
use std::process::Command;

/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;
/// Import the pass step that reads the records and judges each checkout.
use crate::remembered_checkout_on_its_mount::checkouts_for_a_pass;
/// Import the checkout remembering step and the records of checkouts.
use crate::remembered_checkouts::{
    read_remembered_checkouts,
    record_file_of,
    remember_checkout,
};

/// The age at which a record of a disk that never comes back goes.
const FORGET_AFTER_SECONDS: i64 = 7 * 86_400;

/// What:
/// `MOUNT_NAMESPACE_VARIABLE` names the variable that tells the child of the real mount test it is inside its private
/// namespace.
/// Why:
/// The test starts itself under `unshare` and needs to know whether it is the parent or the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOUNT_NAMESPACE_VARIABLE = 'PODMAN_SHADOW_MOUNT_NAMESPACE_TEST';
/// ```
const MOUNT_NAMESPACE_VARIABLE: &str = "PODMAN_SHADOW_MOUNT_NAMESPACE_TEST";

/// What:
/// `fn now_seconds() -> i64` is the wall clock in seconds since 1970.
/// Why:
/// The record's age is compared with the wall clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nowSeconds = (): number => Math.floor(Date.now() / 1000);
/// ```
fn now_seconds() -> i64 {
    return std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| return i64::try_from(since.as_secs()).expect("a second"))
        .expect("a clock after 1970");
}

/// What:
/// `fn inside_private_mount_namespace() -> bool` says whether this process is the child the real mount test started.
/// Why:
/// The parent only starts the child and checks its exit status;
/// the child does the mount work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const insidePrivateMountNamespace = (): boolean => process.env[MOUNT_NAMESPACE_VARIABLE] === '1';
/// ```
fn inside_private_mount_namespace() -> bool {
    return std::env::var_os(MOUNT_NAMESPACE_VARIABLE).is_some();
}

/// What:
/// `fn mount_a_folder(folder: &Path)` bind mounts `folder` onto itself in this private namespace.
/// Why:
/// The mount point of the checkout under test must be a real entry in this process's mount table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountAFolder = (folder: string): void => { spawnSync('/usr/bin/mount', ['--bind', folder, folder], { stdio: 'inherit' }); };
/// ```
fn mount_a_folder(folder: &Path) {
    let made = Command::new("/usr/bin/mount")
        .arg("--bind")
        .arg(folder)
        .arg(folder)
        .status()
        .expect("start mount");
    assert!(made.success(), "mount --bind {}", folder.display());
}

/// What:
/// `fn unmount_a_folder(folder: &Path)` unmounts `folder` in this private namespace.
/// Why:
/// A disk that is no longer mounted is what an empty mount point folder and a removed checkout look like.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmountAFolder = (folder: string): void => { spawnSync('/usr/bin/umount', [folder], { stdio: 'inherit' }); };
/// ```
fn unmount_a_folder(folder: &Path) {
    let made = Command::new("/usr/bin/umount")
        .arg(folder)
        .status()
        .expect("start umount");
    assert!(made.success(), "umount {}", folder.display());
}

/// What:
/// `fn start_the_mount_test_in_a_namespace(test: &str)` runs this one test again inside a private user and mount
/// namespace.
/// Why:
/// A mount operation must never touch the mounts of the computer the tests run on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheMountTestInANamespace(test: string): void {
///   const exe = process.execPath;
///   const result = spawnSync('timeout', ['120', 'unshare', '--user', '--map-root-user', '--mount', '--propagation', 'private', '--', exe, '--exact', test, '--nocapture', '--test-threads=1'], { env: { ...process.env, [MOUNT_NAMESPACE_VARIABLE]: '1' }, encoding: 'utf8' });
///   if (result.status !== 0) throw new Error(result.stdout + result.stderr);
/// }
/// ```
fn start_the_mount_test_in_a_namespace(test: &str) {
    let checked = Command::new("/usr/bin/unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "--",
            "/bin/true",
        ])
        .output()
        .expect("start unshare to check the namespace");
    assert!(
        checked.status.success(),
        "this host refused a private user and mount namespace: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let executable: PathBuf = std::env::current_exe().expect("this test binary's path");
    let output = Command::new("/usr/bin/timeout")
        .arg("120")
        .arg("/usr/bin/unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "--",
        ])
        .arg(&executable)
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(MOUNT_NAMESPACE_VARIABLE, "1")
        .output()
        .expect("start the mount test in a private namespace");
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "the mount test failed in its private namespace:\n{stdout}\n{stderr}"
    );
    assert!(
        stdout.contains("1 passed"),
        "the child of the mount test ran no passing test:\n{stdout}\n{stderr}"
    );
}

#[test]
fn a_remembered_checkout_keeps_the_mount_point_of_a_real_mount() {
    if !inside_private_mount_namespace() {
        let running = std::thread::current();
        let test: String = running.name().expect("a test name").to_string();
        start_the_mount_test_in_a_namespace(&test);
        return;
    }
    let root = scratch();
    let disk: PathBuf = root.path().join("disk");
    std::fs::create_dir_all(&disk).expect("disk folder");
    mount_a_folder(&disk);
    let data: PathBuf = disk.join("data");
    std::fs::create_dir_all(&data).expect("data folder");
    mount_a_folder(&data);
    let state: PathBuf = root.path().join("state");
    let job: PathBuf = data.join("job");
    let checkout: PathBuf = job.join("checkout");
    std::fs::create_dir_all(checkout.join(".git")).expect("checkout");
    remember_checkout(&state, &checkout).expect("remember the checkout");
    let canonical: PathBuf = checkout.canonicalize().expect("canonical checkout");
    let records = read_remembered_checkouts(&state).expect("read records");
    assert_eq!(records.len(), 1, "{records:?}");
    let canonical_data: PathBuf = data.canonicalize().expect("canonical data");
    assert_eq!(records[0].mount_point, canonical_data.display().to_string());
    std::fs::remove_dir_all(&job).expect("remove the checkout with its job folder");
    unmount_a_folder(&data);
    let (checkouts, reasons) = checkouts_for_a_pass(&state, now_seconds(), FORGET_AFTER_SECONDS);
    assert!(checkouts.is_empty(), "{checkouts:?}");
    assert_eq!(reasons.len(), 1, "{reasons:?}");
    let record: PathBuf = record_file_of(&state, &canonical);
    assert!(record.exists(), "the record of the unmounted disk went");
}

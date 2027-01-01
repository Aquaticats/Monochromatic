//! What:
//!  Unit controls for claim owner liveness decisions.
//! Why:
//!  A live owner keeps its claim regardless of file age,
//!  while a released or earlier-boot owner ends it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await liveOwnerPid({ record, path, procRoot: fake })).toBe(77);
//! ```

/// Import the liveness function under test.
use super::live_owner_pid;
/// Import the claim record shape.
use crate::claim_identity_record::ClaimRecord;
/// Import filesystem setup calls.
use std::fs;
/// Import Unix symlink creation.
use std::os::unix::fs::symlink;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::{
    Builder,
    TempDir,
};

/// Inert own process id used by these fixtures.
const OWN_PID: u64 = 9001;
/// Inert owner process id used by these fixtures.
const OWNER_PID: u64 = 77;
/// Owner start ticks used by these fixtures.
const OWNER_TICKS: &str = "123456";
/// Namespace text used for this process.
const HERE_NAMESPACE: &str = "pid:[4026531836]";
/// Namespace text used for the foreign owner.
const THERE_NAMESPACE: &str = "pid:[4026539999]";
/// Boot id text used by these fixtures.
const BOOT_ID: &str = "boot-fixture";

/// Creates a disposable tree under the package build directory.
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix("claim-identity-liveness-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// Writes one fixture file after creating its parent directory.
fn write_fixture(
    root: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent");
    }
    fs::write(path, text).expect("fixture file");
}

/// Builds a stat text with the start ticks at field twenty-two.
fn stat_text(ticks: &str) -> String {
    let mut fields: Vec<String> = Vec::<String>::new();
    for index in 0..21 {
        if index == 0 {
            fields.push(String::from("S"));
        } else {
            fields.push(index.to_string());
        }
    }
    fields[19] = ticks.to_string();
    return format!("4321 (case) {}\n", fields.join(" "));
}

/// Plants one fake process entry.
fn plant_process(
    root: &Path,
    directory_id: u64,
    inner_pid: u64,
    ticks: &str,
    namespace: &str,
) {
    let entry: String = format!("{directory_id}");
    write_fixture(
        root,
        format!("{entry}/status").as_str(),
        format!("Name:\tcase\nNSpid:\t{directory_id}\t{inner_pid}\n").as_str(),
    );
    write_fixture(
        root,
        format!("{entry}/stat").as_str(),
        stat_text(ticks).as_str(),
    );
    let link_path: PathBuf = root.join(entry).join("ns").join("pid");
    fs::create_dir_all(link_path.parent().expect("link parent")).expect("link directory");
    symlink(namespace, link_path).expect("namespace link");
}

/// Creates a fake process tree with this process and boot id.
fn fake_environment(root: &Path) -> (PathBuf, PathBuf) {
    let proc_root: PathBuf = root.join("proc");
    let boot_id_path: PathBuf = root.join("boot_id");
    write_fixture(root, "boot_id", format!("{BOOT_ID}\n").as_str());
    plant_process(&proc_root, OWN_PID, OWN_PID, "1", HERE_NAMESPACE);
    return (proc_root, boot_id_path);
}

/// Builds an owned claim record.
fn owned_record(
    namespace: Option<&str>,
    boot: &str,
) -> ClaimRecord {
    return ClaimRecord::Owned {
        pid: OWNER_PID,
        birth: format!("linux:{OWNER_TICKS}@{boot}"),
        namespace: namespace.map(String::from),
    };
}

/// A visible foreign owner is alive while its id and start ticks match.
#[test]
fn keeps_visible_foreign_owner_alive() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let (proc_root, boot_id_path) = fake_environment(root);
    plant_process(&proc_root, 4242, OWNER_PID, OWNER_TICKS, THERE_NAMESPACE);
    let found = live_owner_pid(
        &owned_record(Some(THERE_NAMESPACE), BOOT_ID),
        "/claims/item.owner.1",
        OWN_PID,
        proc_root.as_path(),
        boot_id_path.as_path(),
    )
    .expect("liveness");
    assert_eq!(found, Some(OWNER_PID));
    fs::remove_dir_all(proc_root.join("4242")).expect("remove first process");
    plant_process(&proc_root, 4243, OWNER_PID, "999", THERE_NAMESPACE);
    let reused = live_owner_pid(
        &owned_record(Some(THERE_NAMESPACE), BOOT_ID),
        "/claims/item.owner.1",
        OWN_PID,
        proc_root.as_path(),
        boot_id_path.as_path(),
    )
    .expect("liveness");
    assert_eq!(reused, None);
}

/// Released and earlier-boot owners have no live owner.
#[test]
fn ends_released_and_earlier_boot_claims() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let (proc_root, boot_id_path) = fake_environment(root);
    let released: ClaimRecord = ClaimRecord::Released;
    assert_eq!(
        live_owner_pid(
            &released,
            "/claims/item.owner.1",
            OWN_PID,
            proc_root.as_path(),
            boot_id_path.as_path(),
        )
        .expect("released liveness"),
        None
    );
    let earlier: ClaimRecord = owned_record(Some(THERE_NAMESPACE), "an-earlier-boot");
    assert_eq!(
        live_owner_pid(
            &earlier,
            "/claims/item.owner.1",
            OWN_PID,
            proc_root.as_path(),
            boot_id_path.as_path(),
        )
        .expect("earlier boot liveness"),
        None
    );
}

/// A same-namespace owner is read straight from its process record.
#[test]
fn reads_same_namespace_owner_birth() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let (proc_root, boot_id_path) = fake_environment(root);
    plant_process(
        &proc_root,
        OWNER_PID,
        OWNER_PID,
        OWNER_TICKS,
        HERE_NAMESPACE,
    );
    let found = live_owner_pid(
        &owned_record(Some(HERE_NAMESPACE), BOOT_ID),
        "/claims/item.owner.1",
        OWN_PID,
        proc_root.as_path(),
        boot_id_path.as_path(),
    )
    .expect("same namespace liveness");
    assert_eq!(found, Some(OWNER_PID));
    write_fixture(proc_root.as_path(), "77/stat", "4321 node S 1\n");
    let error = live_owner_pid(
        &owned_record(Some(HERE_NAMESPACE), BOOT_ID),
        "/claims/item.owner.1",
        OWN_PID,
        proc_root.as_path(),
        boot_id_path.as_path(),
    )
    .expect_err("malformed stat fails");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert!(
        error
            .to_string()
            .contains("/claims/item.owner.1 names process 77")
    );
}

//! What:
//!  Unit controls for foreign process scanning and `NSpid` parsing.
//! Why:
//!  Torn status and stat entries must yield unknown rather than a false death.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(scanForOwner({ record, procRoot: fake })).toBe('alive');
//! ```

/// Import the scan functions and standing under test.
use super::{
    ForeignStanding,
    inner_pid_from_status,
    scan_for_owner,
};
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

/// Creates a disposable tree under the package build directory.
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix("claim-identity-scan-")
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
fn stat_text(
    pid: u64,
    state: &str,
    ticks: &str,
) -> String {
    let mut fields: Vec<String> = Vec::<String>::new();
    for index in 0..21 {
        if index == 0 {
            fields.push(state.to_string());
        } else {
            fields.push(index.to_string());
        }
    }
    fields[19] = ticks.to_string();
    return format!("{pid} (case) {}\n", fields.join(" "));
}

/// Plants one fake process entry.
fn plant_process(
    root: &Path,
    directory_id: u64,
    inner_pid: u64,
    ticks: &str,
    namespace: Option<&str>,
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
        stat_text(directory_id, "S", ticks).as_str(),
    );
    if let Some(target) = namespace {
        let link_path: PathBuf = root.join(entry).join("ns").join("pid");
        fs::create_dir_all(link_path.parent().expect("link parent")).expect("link directory");
        symlink(target, link_path).expect("namespace link");
    }
}

/// Owned record with the shared pid and ticks.
fn record(
    pid: u64,
    namespace: Option<&str>,
) -> ClaimRecord {
    return ClaimRecord::Owned {
        pid,
        birth: String::from("linux:123456@boot"),
        namespace: namespace.map(String::from),
    };
}

/// `NSpid` parsing takes the last id and rejects malformed lines.
#[test]
fn reads_inner_pid_from_first_nspid_line() {
    assert_eq!(
        inner_pid_from_status("Name:\tcase\nNSpid:\t4242\t77\n"),
        Some(77)
    );
    assert_eq!(inner_pid_from_status("NSpid:\t4242\n"), Some(4242));
    assert_eq!(inner_pid_from_status("NSpid:\t0\n"), None);
    assert_eq!(inner_pid_from_status("NSpid:\t-5\n"), None);
    assert_eq!(inner_pid_from_status("NSpid:\t77\t\n"), Some(77));
    assert_eq!(inner_pid_from_status("NSpid:\t9007199254740992\n"), None);
    assert_eq!(inner_pid_from_status("Name:\tcase\n"), None);
    assert_eq!(
        inner_pid_from_status("NSpid:\t1\t2\nNSpid:\t3\t4\n"),
        Some(2)
    );
}

/// Matching id and start ticks are alive;
/// reused start is gone;
/// unreadable stays unknown.
#[test]
fn judges_alive_gone_and_unknown_standings() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let proc: &Path = &root.join("proc");
    fs::create_dir_all(proc).expect("proc root");
    plant_process(proc, 4242, 77, "123456", Some("pid:[there]"));
    assert_eq!(
        scan_for_owner(&record(77, Some("pid:[there]")), proc).expect("scan"),
        ForeignStanding::Alive
    );
    fs::remove_dir_all(proc.join("4242")).expect("remove first process");
    plant_process(proc, 4243, 77, "999", Some("pid:[there]"));
    assert_eq!(
        scan_for_owner(&record(77, Some("pid:[there]")), proc).expect("scan"),
        ForeignStanding::Gone
    );
    fs::remove_dir_all(proc.join("4243")).expect("remove reused process");
    write_fixture(proc, "4244/status", "Name:\tcase\n");
    assert_eq!(
        scan_for_owner(&record(77, Some("pid:[there]")), proc).expect("scan"),
        ForeignStanding::Unknown
    );
}

/// A malformed birth skips reading the process directory.
#[test]
fn malformed_birth_is_unknown_without_listing() {
    let temp: TempDir = disposable_tree();
    let proc: &Path = temp.path();
    let malformed: ClaimRecord = ClaimRecord::Owned {
        pid: 77,
        birth: String::from("not-a-birth"),
        namespace: Some(String::from("pid:[there]")),
    };
    assert_eq!(
        scan_for_owner(&malformed, proc).expect("malformed birth"),
        ForeignStanding::Unknown
    );
    assert!(
        scan_for_owner(
            &record(77, Some("pid:[there]")),
            proc.join("missing").as_path()
        )
        .is_err()
    );
}

/// Missing status marks a vanished entry and never proves death.
#[test]
fn vanished_entry_keeps_standing_unknown() {
    let temp: TempDir = disposable_tree();
    let proc: &Path = temp.path();
    fs::create_dir_all(proc.join("4242").join("ns")).expect("proc entry");
    symlink("pid:[there]", proc.join("4242").join("ns").join("pid")).expect("namespace link");
    assert_eq!(
        scan_for_owner(&record(77, Some("pid:[there]")), proc).expect("scan"),
        ForeignStanding::Unknown
    );
}

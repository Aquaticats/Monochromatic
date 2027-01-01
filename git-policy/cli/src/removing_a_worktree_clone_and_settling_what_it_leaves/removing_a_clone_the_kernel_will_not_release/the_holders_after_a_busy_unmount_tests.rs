//! What:
//!  The controls of the scan the handler files after a busy unmount.
//! Why:
//!  A process of another account that holds a folder of the clone open in a mount namespace of its own
//!  makes the unmount answer busy while its copy of the mount would follow the host,
//!  and only root's handler can read its open files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(withPathHolders(scan, procRoot).holders).toContainEqual(theProcessWithAnOpenFolder);
//! ```

use super::scan_with_the_handlers_own_holders;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// Where the clone is mounted in every fixture namespace.
const POINT: &str = "/srv/wt/removed";

/// One fixture process of `namespace` with one open descriptor naming `open`.
fn a_process(
    records: &Path,
    number: u32,
    namespace: &str,
    open: &str,
) -> PathBuf {
    let process: PathBuf = records.join(number.to_string());
    std::fs::create_dir_all(process.join("ns")).expect("the fixture namespace folder");
    std::fs::create_dir_all(process.join("fd")).expect("the fixture descriptors");
    std::fs::create_dir_all(process.join("task").join(number.to_string()).join("ns"))
        .expect("the fixture thread");
    for link in ["cwd", "root", "exe"] {
        std::os::unix::fs::symlink("/", process.join(link)).expect("the fixture link");
    }
    std::os::unix::fs::symlink(
        "/",
        process.join("task").join(number.to_string()).join("cwd"),
    )
    .expect("the fixture thread's folder");
    std::os::unix::fs::symlink(namespace, process.join("ns").join("mnt"))
        .expect("the fixture namespace link");
    std::os::unix::fs::symlink(open, process.join("fd").join("3")).expect("the fixture descriptor");
    std::fs::write(process.join("maps"), "").expect("the fixture mappings");
    return process;
}

#[test]
fn a_process_of_another_holder_namespace_with_an_open_folder_is_filed_beside_its_namespace() {
    let records: PathBuf = fixture("busy-scan-other-namespace");
    a_process(&records, 301, "mnt:[30]", &format!("{POINT}/trash/a"));
    a_process(&records, 302, "mnt:[30]", "/srv/elsewhere");
    a_process(&records, 401, "mnt:[40]", "/srv/elsewhere");
    a_process(&records, 501, "mnt:[50]", POINT);
    let mount: HeldMount = HeldMount {
        mount_id: 8638,
        root: PathBuf::from("/"),
        mount_point: PathBuf::from(POINT),
    };
    let holder = |namespace: &str, number: u32| {
        return NamespaceHolder {
            namespace: String::from(namespace),
            task: records.join(number.to_string()),
            mounts: vec![mount.clone()],
        };
    };
    let scan: HolderScan = HolderScan {
        dataset: DatasetGuid::parse("7828944690444299989").expect("a GUID"),
        source: String::from("tank/wt/removed"),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce"),
        own_namespace: Some(String::from("mnt:[1]")),
        namespaces_scanned: 4,
        own_mounts: vec![mount.clone()],
        holders: vec![holder("mnt:[30]", 302), holder("mnt:[40]", 401)],
        incomplete: Vec::new(),
        time: String::from("2026-12-24T06:10:36.610Z"),
    };
    let named: HolderScan = scan_with_the_handlers_own_holders(&scan, records.as_path());
    let added: &[NamespaceHolder] = &named.holders[scan.holders.len()..];
    assert_eq!(added.len(), 1, "{added:?}");
    assert_eq!(added[0].namespace, "mnt:[30]");
    assert_eq!(added[0].task, records.join("301").join("task").join("301"));
}

/// What:
///  A scan whose own namespace and own mounts are empty still names a process of the handler's own
///  namespace that holds only an open folder below the clone.
/// Why:
///  The removal of 2026-12-26 reported only "a holder in another session"
///  while a `du` held open folders below the clone,
///  because a scan with no own namespace named no own-namespace holder.
#[test]
fn a_holder_by_an_open_folder_is_named_when_the_scan_lacks_its_own_namespace() {
    let records: PathBuf = fixture("busy-scan-own-open-folder");
    std::fs::create_dir_all(records.join("self").join("ns")).expect("the fixture self folder");
    std::os::unix::fs::symlink("mnt:[1]", records.join("self").join("ns").join("mnt"))
        .expect("the fixture self namespace link");
    std::fs::write(
        records.join("self").join("mountinfo"),
        format!("41 0 0:41 / {POINT} rw - zfs tank/wt/removed rw\n"),
    )
    .expect("the fixture mount table");
    let process: PathBuf = a_process(&records, 501, "mnt:[1]", &format!("{POINT}/folder"));
    std::os::unix::fs::symlink(
        "mnt:[1]",
        process.join("task").join("501").join("ns").join("mnt"),
    )
    .expect("the fixture thread's namespace link");
    let scan: HolderScan = HolderScan {
        dataset: DatasetGuid::parse("7828944690444299989").expect("a GUID"),
        source: String::from("tank/wt/removed"),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce"),
        own_namespace: None,
        namespaces_scanned: 1,
        own_mounts: Vec::new(),
        holders: Vec::new(),
        incomplete: Vec::new(),
        time: String::from("2026-12-26T14:30:00.000Z"),
    };
    let named: HolderScan = scan_with_the_handlers_own_holders(&scan, records.as_path());
    assert_eq!(named.holders.len(), 1, "{:?}", named.holders);
    assert_eq!(
        named.holders[0].task,
        records.join("501").join("task").join("501")
    );
}

//! What:
//!  The controls of which holders a refused unmount names:
//!  a copy of the mount that follows the host's unmount and that nothing uses is counted and not listed.
//! Why:
//!  A removal listed over eighty processes that held nothing,
//!  and the one that did hold the clone could not be found among them (issue 7256).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(report(scanWithEightyFollowers)).toContain('80 further mount namespace(s)');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::check_the_root_scan_before_a_delete;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

/// The clone the fixture scan is of.
const SOURCE: &str = "tank/wt/removed";

/// Where every fixture holder's copy stands.
const POINT: &str = "/srv/wt/removed";

/// The mount number every fixture holder's copy has in its own table.
const MOUNT_ID: u64 = 8638;

/// How many copies the seen refusal listed that held nothing.
const FOLLOWERS_SEEN: u64 = 80;

/// One holder namespace with a task folder of its own,
/// whose mount table carries `propagation` and whose working folder is `working_folder`.
fn a_holder(
    tasks: &Path,
    number: u64,
    propagation: &str,
    working_folder: &str,
) -> NamespaceHolder {
    let task: PathBuf = tasks.join(number.to_string());
    std::fs::create_dir_all(task.join("fd")).expect("the fixture task folder");
    std::fs::write(
        task.join("mountinfo"),
        format!("{MOUNT_ID} 25 0:52 / {POINT} rw,relatime {propagation} - zfs {SOURCE} rw\n"),
    )
    .expect("the fixture mount table");
    std::fs::write(task.join("maps"), "").expect("the fixture mappings");
    std::os::unix::fs::symlink("/", task.join("root")).expect("the fixture root link");
    std::os::unix::fs::symlink(working_folder, task.join("cwd"))
        .expect("the fixture working folder link");
    return NamespaceHolder {
        namespace: format!("mnt:[{number}]"),
        task,
        mounts: vec![HeldMount {
            mount_id: MOUNT_ID,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from(POINT),
        }],
    };
}

/// The words the refusal before a delete prints for a root scan naming `holders`.
fn refusal_of(
    root: &Path,
    holders: Vec<NamespaceHolder>,
) -> String {
    let scan: HolderScan = HolderScan {
        dataset: DatasetGuid::parse("7828944690444299989").expect("a GUID"),
        source: String::from(SOURCE),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce"),
        own_namespace: Some(String::from("mnt:[1]")),
        namespaces_scanned: holders.len(),
        own_mounts: vec![HeldMount {
            mount_id: MOUNT_ID,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from(POINT),
        }],
        holders,
        incomplete: Vec::new(),
        time: String::from("2026-12-24T06:10:36.610Z"),
    };
    let owner: u32 = std::fs::metadata(root).expect("the result folder").uid();
    let files: ScanFile = ScanFile::at(root.to_path_buf(), owner);
    files
        .publish_the_scan_file(&scan)
        .expect("the test account owns the result folder");
    return check_the_root_scan_before_a_delete(&files, scan.dataset, &scan.nonce, SOURCE)
        .expect_err("a namespace besides the reader's own stops a delete");
}

#[test]
fn eighty_copies_that_follow_and_are_not_used_are_one_number() {
    let root: PathBuf = fixture("eighty-followers");
    let mut holders: Vec<NamespaceHolder> = Vec::new();
    for number in 0..FOLLOWERS_SEEN {
        holders.push(a_holder(
            &root.join("tasks"),
            1000 + number,
            "shared:12",
            "/",
        ));
    }
    let said: String = refusal_of(&root, holders);
    assert!(
        said.contains(&format!(
            "{FOLLOWERS_SEEN} further mount namespace(s) hold a copy"
        )),
        "{said}"
    );
    assert!(!said.contains("mnt:[10"), "{said}");
    assert!(said.contains("named no holder"), "{said}");
}

/// The handler files a second entry for a namespace whose process it saw standing in the clone,
/// which this command may not be able to read for itself.
#[test]
fn a_process_the_handler_filed_is_named_though_its_copy_follows() {
    let root: PathBuf = fixture("handler-filed-user");
    let tasks: PathBuf = root.join("tasks");
    let base: NamespaceHolder = a_holder(&tasks, 3001, "shared:12 master:3", "/");
    let filed: NamespaceHolder = NamespaceHolder {
        namespace: base.namespace.clone(),
        ..a_holder(&tasks, 3002, "shared:12 master:3", "/")
    };
    let filed_task: String = filed.task.display().to_string();
    let base_task: String = base.task.display().to_string();
    let idle: NamespaceHolder = a_holder(&tasks, 3003, "master:12", "/");
    let said: String = refusal_of(&root, vec![base, idle, filed]);
    assert!(said.contains(&filed_task), "{said}");
    assert!(!said.contains(&base_task), "{said}");
    assert!(
        said.contains("1 further mount namespace(s) hold a copy"),
        "{said}"
    );
}

/// A process whose open files this command may not read is said as that and not as one that uses nothing.
#[test]
fn a_counted_copy_with_a_process_this_command_may_not_read_is_said() {
    let root: PathBuf = fixture("unread-follower");
    let tasks: PathBuf = root.join("tasks");
    let unread: NamespaceHolder = a_holder(&tasks, 3101, "master:12", "/");
    let descriptors: PathBuf = unread.task.join("fd");
    std::fs::set_permissions(&descriptors, std::fs::Permissions::from_mode(0o000))
        .expect("the descriptors close");
    let said: String = refusal_of(&root, vec![unread]);
    std::fs::set_permissions(&descriptors, std::fs::Permissions::from_mode(0o700))
        .expect("the descriptors open again");
    assert!(
        said.contains("could not read the open files of a process in 1 of them"),
        "{said}"
    );
    // What could not be read may be what holds the clone, so nothing says it is nobody or gone.
    assert!(!said.contains("ended before the scan"), "{said}");
    assert!(!said.contains("named no holder"), "{said}");
    assert!(
        said.contains("cannot say which process kept the clone busy"),
        "{said}"
    );
}

#[test]
fn a_copy_that_stays_or_is_used_or_cannot_be_read_is_named_and_the_followers_are_not() {
    let root: PathBuf = fixture("named-and-counted");
    let tasks: PathBuf = root.join("tasks");
    let follower: NamespaceHolder = a_holder(&tasks, 2001, "shared:12", "/");
    let slave: NamespaceHolder = a_holder(&tasks, 2002, "master:12", "/");
    let private: NamespaceHolder = a_holder(&tasks, 2003, "", "/");
    let user: NamespaceHolder = a_holder(&tasks, 2004, "shared:12", POINT);
    let unreadable: NamespaceHolder = a_holder(&tasks, 2005, "shared:12", "/");
    std::fs::remove_file(unreadable.task.join("mountinfo")).expect("the table is gone");
    let handlers_own: NamespaceHolder = NamespaceHolder {
        namespace: String::from("mnt:[1]"),
        ..a_holder(&tasks, 2006, "shared:12", "/")
    };
    let said: String = refusal_of(
        &root,
        vec![follower, slave, private, user, unreadable, handlers_own],
    );
    for named in ["mnt:[2003]", "mnt:[2004]", "mnt:[2005]", "mnt:[1]"] {
        assert!(said.contains(named), "{named}: {said}");
    }
    for counted in ["mnt:[2001]", "mnt:[2002]"] {
        assert!(!said.contains(counted), "{counted}: {said}");
    }
    assert!(
        said.contains("2 further mount namespace(s) hold a copy"),
        "{said}"
    );
}

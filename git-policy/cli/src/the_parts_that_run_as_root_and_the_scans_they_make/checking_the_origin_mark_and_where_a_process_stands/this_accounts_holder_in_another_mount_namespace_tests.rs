//! Controls for whether this account's own processes hold an exact ZFS source in another mount namespace:
//!  an exact source in a namespace that shares no mount number is a holder,
//!  a shared mount number or the same source on another filesystem is not,
//!  and a real process in a real second mount namespace is found while it lives
//!  and gone after the test ends it.

use super::a_holder_in_this_accounts_other_mount_namespace;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    CHILD_TEST_DEADLINE,
    ChildTest,
    ProgramRunningTheTest,
    started,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The exact ZFS source these table controls look for.
const SOURCE: &str = "pool/clones/one";

/// This command's own mounts:
///  two mounts with numbers no copy shares.
const OUR_MOUNTS: &str = "\
100 1 0:32 / / rw,relatime - zfs pool/root rw
101 100 0:33 / /home rw,relatime - zfs pool/home rw
";

/// Another namespace's mounts:
///  copied under their own numbers,
///  holding the clone.
const HELD_MOUNTS: &str = "\
200 100 0:32 / / rw,relatime - zfs pool/root rw
201 200 0:33 / /home rw,relatime - zfs pool/home rw
202 201 0:55 / /worktree rw,relatime - zfs pool/clones/one rw
";

/// Another namespace's mounts holding only a dataset whose name begins with the source.
const PREFIX_MOUNTS: &str = "\
200 100 0:32 / / rw,relatime - zfs pool/root rw
201 200 0:33 / /home rw,relatime - zfs pool/home rw
202 201 0:55 / /worktree rw,relatime - zfs pool/clones/one-extra rw
";

/// Another namespace's mounts with the same source text on another filesystem.
const OTHER_FILESYSTEM_MOUNTS: &str = "\
200 100 0:32 / / rw,relatime - zfs pool/root rw
201 200 0:33 / /home rw,relatime - zfs pool/home rw
202 201 0:55 / /worktree rw,relatime - tmpfs pool/clones/one rw
";

/// Another namespace's mounts whose copy follows the host's unmount through a shared parent.
const FOLLOWING_MOUNTS: &str = "\
200 100 0:32 / / rw,relatime - zfs pool/root rw
201 200 0:33 / /home rw,relatime - zfs pool/home rw
202 201 0:55 / /worktree rw,relatime shared:77 - zfs pool/clones/one rw
";

/// Another namespace's mounts whose copy follows the host's unmount as a slave.
const SLAVE_FOLLOWING_MOUNTS: &str = "\
200 100 0:32 / / rw,relatime - zfs pool/root rw
201 200 0:33 / /home rw,relatime - zfs pool/home rw
202 201 0:55 / /worktree rw,relatime master:77 - zfs pool/clones/one rw
";

/// Another namespace's mounts with a following copy and a second private copy of the clone.
const MIXED_MOUNTS: &str = "\
200 100 0:32 / / rw,relatime - zfs pool/root rw
201 200 0:33 / /home rw,relatime - zfs pool/home rw
202 201 0:55 / /worktree rw,relatime shared:77 - zfs pool/clones/one rw
203 201 0:55 / /private rw,relatime - zfs pool/clones/one rw
";

/// This command's own mounts with a clone mount,
///  so a same-namespace table shares one.
const OUR_MOUNTS_HOLDING: &str = "\
100 1 0:32 / / rw,relatime - zfs pool/root rw
101 100 0:33 / /home rw,relatime - zfs pool/home rw
102 101 0:55 / /worktree rw,relatime - zfs pool/clones/one rw
";

/// A fixture proc root with this command's table and one task's table.
fn a_proc_table(
    name: &str,
    ours: &str,
    theirs: Option<&str>,
) -> PathBuf {
    let proc_root: PathBuf = fixture(name).join("proc");
    std::fs::create_dir_all(proc_root.join("self").as_path()).expect("this command's own entry");
    std::fs::write(proc_root.join("self").join("mountinfo").as_path(), ours)
        .expect("this command's mount table");
    if let Some(text) = theirs {
        let task: PathBuf = proc_root.join("4242").join("task").join("4242");
        std::fs::create_dir_all(task.as_path()).expect("a task entry");
        std::fs::write(task.join("mountinfo").as_path(), text).expect("the task's mount table");
    }
    return proc_root;
}

#[test]
fn a_task_of_this_account_in_another_namespace_holding_the_exact_source_is_a_holder() {
    let proc_root: PathBuf = a_proc_table("holder-exact", OUR_MOUNTS, Some(HELD_MOUNTS));
    assert!(
        a_holder_in_this_accounts_other_mount_namespace(proc_root.as_path(), SOURCE),
        "a task in another namespace holding the exact source is a holder"
    );
}

/// What:
///  A namespace whose clone mounts all follow the host's unmount is no holder of the add's clone,
///  and a namespace with one private copy beside a following one still is.
/// Why:
///  An unmount at the slot under a shared parent takes the following copies with it,
///  so the add must ask for that unmount rather than keep the clone mounted and fill it from it.
#[test]
fn a_copy_that_follows_the_host_unmount_is_not_a_holder() {
    for (name, theirs) in [
        ("holder-following", FOLLOWING_MOUNTS),
        ("holder-slave-following", SLAVE_FOLLOWING_MOUNTS),
    ] {
        let proc_root: PathBuf = a_proc_table(name, OUR_MOUNTS, Some(theirs));
        assert!(
            !a_holder_in_this_accounts_other_mount_namespace(proc_root.as_path(), SOURCE),
            "{name} is a following copy the host's unmount reaches, not a holder"
        );
    }
    let mixed: PathBuf = a_proc_table("holder-mixed", OUR_MOUNTS, Some(MIXED_MOUNTS));
    assert!(
        a_holder_in_this_accounts_other_mount_namespace(mixed.as_path(), SOURCE),
        "a namespace with a private copy beside a following one is still a holder"
    );
}

#[test]
fn a_prefix_or_other_filesystem_or_shared_namespace_is_not_a_holder() {
    for (name, ours, theirs) in [
        ("holder-prefix", OUR_MOUNTS, PREFIX_MOUNTS),
        ("holder-filesystem", OUR_MOUNTS, OTHER_FILESYSTEM_MOUNTS),
        ("holder-shared", OUR_MOUNTS_HOLDING, OUR_MOUNTS_HOLDING),
    ] {
        let proc_root: PathBuf = a_proc_table(name, ours, Some(theirs));
        assert!(
            !a_holder_in_this_accounts_other_mount_namespace(proc_root.as_path(), SOURCE),
            "{name} is not another namespace holding this exact ZFS source"
        );
    }
    let missing: PathBuf = a_proc_table("holder-missing", OUR_MOUNTS, None);
    assert!(
        !a_holder_in_this_accounts_other_mount_namespace(missing.as_path(), SOURCE),
        "a process table with no readable task table shows no holder"
    );
}

/// What:
///  A task of another account is skipped even when its mount table holds a ZFS source.
/// Why:
///  The wrapper reads only this account's processes;
///  a holder of another account is the root handler's to find,
///  and this read must not name it or fail on its entry.
#[test]
fn a_task_of_another_account_is_skipped() {
    // What: `owner_of` answers the account a process entry belongs to.
    // Why:  the control needs process 1 to be another account's.
    //  In the gate's container it runs as the account the tests run as,
    //  so there it is a holder this read has to name and the control has no subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (statSync('/proc/1').uid === statSync('/proc/self').uid) return;
    // ```
    fn owner_of(entry: &str) -> u32 {
        return std::os::unix::fs::MetadataExt::uid(
            &std::fs::metadata(entry).expect("the process entry reads"),
        );
    }
    if owner_of("/proc/1") == owner_of("/proc/self") {
        eprintln!(
            "CONTROL NOT RUN: a_task_of_another_account_is_skipped (process 1 belongs to this account here)"
        );
        return;
    }
    let Ok(table) = std::fs::read_to_string("/proc/1/task/1/mountinfo") else {
        return;
    };
    let mounts = parse_mount_table(table.as_bytes());
    let Some(source) = mounts
        .iter()
        .find(|facts| return facts.filesystem_type == "zfs")
        .map(|facts| return facts.source.clone())
    else {
        let acknowledged: bool = std::env::var_os(ZFS_ABSENT_ACKNOWLEDGED_VARIABLE)
            .is_some_and(|value| return !value.is_empty());
        assert!(
            acknowledged,
            "this control needs a ZFS mount in another account's table; set {ZFS_ABSENT_ACKNOWLEDGED_VARIABLE}=1 to \
             state that this run has none"
        );
        eprintln!(
            "ZFS CONTROL NOT RUN: a_task_of_another_account_is_skipped \
             (another account's mount table holds no ZFS mount)"
        );
        return;
    };
    let proc_root: PathBuf = a_proc_table("holder-other-account", OUR_MOUNTS, None);
    std::os::unix::fs::symlink("/proc/1", proc_root.join("4243").as_path())
        .expect("another account's real proc entry");
    assert!(
        !a_holder_in_this_accounts_other_mount_namespace(proc_root.as_path(), source.as_str()),
        "a task of another account is skipped by this account's read"
    );
}

/// The environment variable that turns the waited test body into the holder child.
const HOLDER_CHILD_VARIABLE: &str = "CLI_GIT_TEST_ADD_HOLDER_CHILD";

/// The file the holder child writes once it is in its own mount namespace.
const HOLDER_READY_VARIABLE: &str = "CLI_GIT_TEST_ADD_HOLDER_READY";

/// The variable that acknowledges a host with no ZFS mount to copy into the child.
const ZFS_ABSENT_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED";

/// What:
///  The child body:
///  wait in a mount namespace of its own,
///  saying it is ready in the file it is given.
/// Why:
///   Only a real process in a real second mount namespace shows one thing:
///   the kernel's table is read this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env.HOLDER_CHILD) return; writeFileSync(ready, 'ready'); park();
/// ```
#[test]
#[ignore = "the body of the control that starts a holder in a mount namespace of its own"]
fn a_holder_process_waits_in_its_own_mount_namespace() {
    let Ok(ready) = std::env::var(HOLDER_READY_VARIABLE) else {
        return;
    };
    std::fs::write(ready, b"ready\n").expect("the word that the holder is waiting");
    std::thread::park();
}

/// Wait for the holder's readiness file or its early ending.
fn wait_for_the_holder(
    child: Child,
    ready: &Path,
) -> Child {
    let pid: u32 = child.id();
    let active = std::cell::RefCell::new(child);
    let finished: bool = wait_until(&|| {
        return active
            .borrow_mut()
            .try_wait()
            .expect("check the holder child's status")
            .is_some()
            || ready.exists();
    });
    let mut checked: Child = active.into_inner();
    let Some(status) = checked.try_wait().expect("check the holder child's exit") else {
        if !finished {
            let _killed: std::io::Result<()> = checked.kill();
            let _waited: std::io::Result<std::process::ExitStatus> =
                wait_within(checked, CHILD_TEST_DEADLINE);
            panic!("the holder {pid} never wrote {}", ready.display());
        }
        return checked;
    };
    let mut diagnostic: String = String::new();
    if let Some(mut stderr) = checked.stderr.take() {
        diagnostic = std::io::read_to_string(&mut stderr).unwrap_or_default();
    }
    panic!(
        "the holder {pid} exited before it was ready ({status}). {}",
        diagnostic.trim()
    );
}

/// What:
///  A real process in a real second mount namespace is found while it holds a copied ZFS mount,
///  and the same scan finds no holder after the test ends it.
/// Why:
///   The fixture tables write what the test believes the kernel writes;
///   only a real namespace shows the task's own mount table carries the mount under numbers of its own.
///   The namespace is made and ended by this control.
#[test]
fn a_real_holder_in_another_mount_namespace_is_found_and_gone_after_it_ends() {
    let own: String =
        std::fs::read_to_string("/proc/self/mountinfo").expect("this command's own mount table");
    let mounts = parse_mount_table(own.as_bytes());
    let Some(source) = mounts
        .iter()
        .find(|facts| return facts.filesystem_type == "zfs")
        .map(|facts| return facts.source.clone())
    else {
        let acknowledged: bool = std::env::var_os(ZFS_ABSENT_ACKNOWLEDGED_VARIABLE)
            .is_some_and(|value| return !value.is_empty());
        assert!(
            acknowledged,
            "this control needs a ZFS mount in this command's own table; set {ZFS_ABSENT_ACKNOWLEDGED_VARIABLE}=1 to \
             state that this run has none"
        );
        eprintln!(
            "ZFS CONTROL NOT RUN: a_real_holder_in_another_mount_namespace_is_found_and_gone_after_it_ends \
             (this command's mount table holds no ZFS mount)"
        );
        return;
    };
    let root: PathBuf = fixture("holder-real-namespace");
    let ready: PathBuf = root.join("ready");
    let child: Child = started(ChildTest {
        exact_test: "the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::this_accounts_holder_in_another_mount_namespace::tests::a_holder_process_waits_in_its_own_mount_namespace",
        environment: &[
            (HOLDER_CHILD_VARIABLE, std::ffi::OsStr::new("1")),
            (HOLDER_READY_VARIABLE, ready.as_os_str()),
        ],
        ignored: true,
        running_program: Some(ProgramRunningTheTest {
            program: "unshare",
            arguments_before_the_test_binary: &[
                "--user",
                "--map-root-user",
                "--mount",
                "--propagation",
                "private",
            ],
        }),
        standard_output: std::process::Stdio::null(),
        standard_error: std::process::Stdio::piped(),
        ..ChildTest::default()
    });
    let mut holder: Child = wait_for_the_holder(child, ready.as_path());
    let pid: u32 = holder.id();
    let theirs: PathBuf = std::fs::read_link(format!("/proc/{pid}/ns/mnt").as_str())
        .expect("the holder's mount namespace link");
    let ours: PathBuf =
        std::fs::read_link("/proc/self/ns/mnt").expect("this command's own mount namespace link");
    let proc_root: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc_root.join("self").as_path()).expect("this command's own entry");
    // The kernel gives a new mount the lowest free number, so a table with numbers of the control's own can name one the
    //  holder's namespace really has, and the two then look like one namespace.
    std::fs::write(
        proc_root.join("self").join("mountinfo").as_path(),
        own.as_str(),
    )
    .expect("this command's own table");
    std::os::unix::fs::symlink(
        format!("/proc/{pid}").as_str(),
        proc_root.join(pid.to_string()).as_path(),
    )
    .expect("the holder's real proc entry");
    let found: bool =
        a_holder_in_this_accounts_other_mount_namespace(proc_root.as_path(), source.as_str());
    let _killed: std::io::Result<()> = holder.kill();
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(holder, CHILD_TEST_DEADLINE);
    let gone: bool =
        a_holder_in_this_accounts_other_mount_namespace(proc_root.as_path(), source.as_str());
    assert_ne!(
        theirs, ours,
        "the holder child stands in a second mount namespace"
    );
    assert!(
        found,
        "a real task in another mount namespace holding a copied ZFS mount is found"
    );
    assert!(
        !gone,
        "the ended holder is gone and its namespace was made and ended by this control"
    );
}

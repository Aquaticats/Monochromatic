//! What:
//!  Controls for the read that says whether a process this account may not look into stands in a mount namespace of
//!  its own.
//! Why:
//!   The answer lets a removal go on past such a process,
//!  so it must be read from the one file the kernel still answers about one,
//!  and a table the reading cannot parse must never answer that the process is outside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(standsInItsOwnMountNamespace('/proc/4242', '/proc')).toBe(true);
//! ```

use super::stands_in_its_own_mount_namespace;
use crate::child_test_process::{
    ChildTest,
    ProgramRunningTheTest,
    started,
};
use crate::test_support::{
    fixture,
    wait_until,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The mount-table lines a fixture writes for this command's own namespace,
/// five fields and the separator the kernel writes between them and the file system's own words.
/// Why:
///  The reading takes the number each line starts with and nothing else,
///  so a fixture needs the first field to be the whole of what it stands for,
///  and the rest is the shape `proc(5)` gives a mount-table line
///  ("Mount info",
/// the fields `36 35 98:0 /mnt1 /mnt2 rw,noatime ...`).
///  These are a stand-in:
/// the numbers are made up for the fixture,
///  and no claim about the kernel rests on them.
const OUR_MOUNTS: &str = "\
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
299 1 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
";

/// The mount-table a process of another namespace shows:
/// the same file systems,
/// mounted with numbers of their own.
/// Why:
///  A namespace made from this one copies every mount,
///  and a copy is a mount of its own with a number of its own,
///  which is what the reading compares.
///  This is a stand-in with made-up numbers,
/// as `OUR_MOUNTS` is.
const THEIR_MOUNTS: &str = "\
300 299 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
301 300 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// What:
///  A stand-in table with one process whose mount table is `theirs`,
///  and this command's own table `ours`.
/// Why:
///  The reading compares two files,
///  and a fixture writes both without starting a process,
///  so a table that shares nothing and a table that shares a mount are each one written file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTable(twoMounts(), twoOtherMounts()); // path to the table
/// ```
fn a_table(
    name: &str,
    ours: &str,
    theirs: &str,
) -> PathBuf {
    let root: PathBuf = fixture(name);
    let table: PathBuf = root.join("proc");
    let process: PathBuf = table.join("4242");
    std::fs::create_dir_all(process.as_path()).expect("a process entry");
    std::fs::create_dir_all(table.join("self").as_path()).expect("this command's own entry");
    std::fs::write(process.join("mountinfo").as_path(), theirs).expect("the process's mount table");
    std::fs::write(table.join("self").join("mountinfo").as_path(), ours)
        .expect("this command's own mount table");
    return table;
}

#[test]
fn a_table_whose_mounts_are_all_another_namespaces_is_outside() {
    let table: PathBuf = a_table("mount-namespace-elsewhere", OUR_MOUNTS, THEIR_MOUNTS);
    assert!(
        stands_in_its_own_mount_namespace(table.join("4242").as_path(), table.as_path()),
        "a table that shares no mount with this command's is another namespace"
    );
}

#[test]
fn a_table_whose_mounts_are_this_commands_own_is_not_outside() {
    let table: PathBuf = a_table("mount-namespace-here", OUR_MOUNTS, OUR_MOUNTS);
    assert!(
        !stands_in_its_own_mount_namespace(table.join("4242").as_path(), table.as_path()),
        "one shared mount puts the process in this command's own namespace"
    );
}

/// What:
///  Two tables that share one mount keep the process with this command,
///  and every reading that did not happen says so.
/// Why:
///   A namespace that was copied and then changed still holds mounts of this one,
///  so one shared number is all it takes to know the process may stand where this command does.
///  A table the kernel refused,
///  a table with a line this reading cannot parse,
///  and an empty table are the same answer:
///  nothing was read,
///  so nothing is proved.
#[test]
fn one_shared_mount_keeps_the_process_with_this_command() {
    let shared: &str = "\
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";
    let table: PathBuf = a_table("mount-namespace-shared", OUR_MOUNTS, shared);
    assert!(
        !stands_in_its_own_mount_namespace(table.join("4242").as_path(), table.as_path()),
        "the shared mount number keeps the process inside this command's own namespace"
    );
    let missing: PathBuf = a_table("mount-namespace-missing", OUR_MOUNTS, OUR_MOUNTS);
    std::fs::remove_file(missing.join("4242").join("mountinfo").as_path())
        .expect("the process's mount table goes");
    assert!(
        !stands_in_its_own_mount_namespace(missing.join("4242").as_path(), missing.as_path()),
        "a refused table is never a proof"
    );
    let unreadable: PathBuf = a_table("mount-namespace-unparseable", OUR_MOUNTS, "");
    assert!(
        !stands_in_its_own_mount_namespace(unreadable.join("4242").as_path(), unreadable.as_path()),
        "an empty table is never a proof"
    );
}

#[test]
fn this_command_stands_in_its_own_namespace() {
    assert!(
        !stands_in_its_own_mount_namespace(Path::new("/proc/self"), Path::new("/proc")),
        "this command's own table is the table it is compared with"
    );
}

/// The variable that says a started child is the body below,
/// and the folder it stands in.
const STAND_IN_ANOTHER_MOUNT_NAMESPACE: &str = "CLI_GIT_TEST_MOUNT_NAMESPACE_CHILD";

/// What:
///  The child body:
///  wait in a mount namespace of its own,
///  saying it is ready in the file it is given.
/// Why:
///   Only a real process proves the kernel writes the table this reading compares:
///  a namespace made from this one copies every mount,
///  and the copies take numbers of their own.
///  It is inert unless the control set the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env.STAND_IN) return; writeFileSync(ready, 'ready'); park();
/// ```
#[test]
#[ignore = "the body of the control that starts a process in a mount namespace of its own"]
fn a_process_in_another_mount_namespace_waits() {
    let Ok(ready) = std::env::var(STAND_IN_ANOTHER_MOUNT_NAMESPACE) else {
        return;
    };
    std::fs::write(ready, b"ready\n").expect("the word that it is waiting");
    std::thread::park();
}

/// What:
///  A real process in a mount namespace of its own answers the read with yes.
/// Why:
///   The stand-in tables write what the control believes the kernel writes;
///  only a real namespace shows it,
///  and this is the fact the removal goes on past a hidden process on.
///  `unshare` gives an account without privilege a user namespace and a mount namespace inside it,
///  and the copy of every mount takes a number of its own,
///  so the child's table and this command's share none.
#[test]
fn a_real_process_in_another_mount_namespace_is_outside() {
    let root: PathBuf = fixture("mount-namespace-real");
    let ready: PathBuf = root.join("it-waits");
    let mut child: Child = started(ChildTest {
        exact_test: "worktree::worktree_process_mount_namespace::tests::a_process_in_another_mount_namespace_waits",
        environment: &[(STAND_IN_ANOTHER_MOUNT_NAMESPACE, ready.as_os_str())],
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
        standard_error: std::process::Stdio::null(),
        ..ChildTest::default()
    });
    assert!(
        wait_until(&|| {
            return ready.exists();
        }),
        "the child says it is waiting"
    );
    let entry: PathBuf = Path::new("/proc").join(child.id().to_string());
    let outside: bool = stands_in_its_own_mount_namespace(entry.as_path(), Path::new("/proc"));
    let _killed: std::io::Result<()> = child.kill();
    let _waited: std::io::Result<std::process::ExitStatus> = child.wait();
    assert!(
        outside,
        "a mount namespace made by `unshare` copies every mount under a number of its own"
    );
}

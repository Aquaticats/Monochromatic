//! What:
//!  Controls for the read that says whether a process this account may not look into stands where this worktree's
//!  path is not this worktree.
//! Why:
//!   The answer lets a removal go on past such a process,
//!  so it must be read from the one file the kernel still answers about one,
//!  a table the reading cannot parse must never answer that the process is outside,
//!  and a namespace that copied this command's mounts must never answer it either:
//!  the folder at the path is this worktree there,
//!  which is what the mount covering that path says by its device and its root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(standsInItsOwnMountNamespace('/proc/4242', '/proc', '/worktrees/one')).toBe(false);
//! ```

use super::stands_in_its_own_mount_namespace;
/// The wait for a child the control started and ends itself,
/// under a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    CHILD_TEST_DEADLINE,
    ChildTest,
    ProgramRunningTheTest,
    started,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The path the tables below are read for:
/// a worktree that no fixture has to make,
/// because the reading touches the filesystem for the two tables and for nothing else.
/// Why:
///  A mount covers a path by its text,
///  so the controls that are about two namespaces write tables whose mount points are this path's ancestors,
///  and only the one control that starts a real process works in a folder that exists.
const THE_WORKTREE: &str = "/worktrees/one";

/// The mount-table lines a fixture writes for this command's own namespace,
/// five fields and the separator the kernel writes between them and the file system's own words.
/// Why:
///  The reading takes the number each line starts with to find one mount,
///  the mount point to find the one that covers the path,
///  and the device and the root to tell one folder from another,
///  so a fixture needs those fields to be the whole of what they stand for,
///  and the rest is the shape `proc(5)` gives a mount-table line
///  ("Mount info",
/// the fields `36 35 98:0 /mnt1 /mnt2 rw,noatime ...`).
///  These are a stand-in:
/// the numbers are made up for the fixture,
///  and no claim about the kernel rests on them,
///  which is what the two controls that start a real process are for.
const OUR_MOUNTS: &str = "\
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
299 1 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
";

/// The mount table a process of a namespace copied from this one shows:
/// this command's own file systems and roots,
/// each mount under a number of its own.
/// Why:
///  A copy made by `unshare --mount` holds every mount of the namespace it was copied from,
///  and a mount of a copy is a mount of its own with a number of its own,
///  which is what makes the two tables share no number while the folder at the path is the same one.
///  This is a stand-in with made-up numbers,
///  as `OUR_MOUNTS` is.
const A_COPY_OF_OUR_MOUNTS: &str = "\
300 299 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
301 300 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// The mount table of a namespace that mounted a tmpfs over the worktree's parent:
/// this command's own file systems under numbers of their own,
/// and one mount of another file system at the folder holding the worktree.
/// Why:
///  This is the shape the rule was made for:
///  the worktree's path leads through another file system there,
///  so the folder at the path is not this worktree,
///  and the device is what says so while the root within it is `/` in both.
///  It is a stand-in with made-up numbers,
///  as `OUR_MOUNTS` is.
const ANOTHER_FILE_SYSTEM_OVER_THE_WORKTREES_PARENT: &str = "\
310 299 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
312 310 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
311 310 0:52 / /worktrees rw,relatime - tmpfs wz-over rw
";

/// The mount table of a namespace that mounted this command's own file system's root at another point:
/// the same device and the same root,
/// under a number of its own,
/// at the folder holding the worktree.
/// Why:
///  The two fields the reading compares cannot tell this mount from this command's own root mount,
///  so the answer is "not outside",
///  which keeps the worktree and loses nothing:
///  the control pins that limit of the reading rather than pretending the two fields name a mount.
///  It is a stand-in with made-up numbers,
///  as `OUR_MOUNTS` is.
const ONE_FILE_SYSTEM_AT_ANOTHER_POINT: &str = "\
320 299 0:32 / /worktrees rw,relatime - zfs zpcachyos/ROOT/cos/root rw,xattr
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// A mount table of a namespace that shows no mount covering the worktree's path at all,
/// as a namespace whose root is a folder of its own shows.
/// Why:
///  A table that cannot be matched proves nothing about the folder at the path,
///  and nothing proved is never "outside".
const A_TABLE_THAT_COVERS_NO_SUCH_PATH: &str = "\
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// What:
///  A stand-in table with one process whose mount table is `theirs`,
///  and this command's own table `ours`.
/// Why:
///  The reading compares two files,
///  and a fixture writes both without starting a process,
///  so a table that is a copy and a table that reaches the path through another file system are each one
///  written pair of files.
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

/// What:
///  The read of one stand-in pair of tables,
///  for the worktree path every one of these controls reads.
/// Why:
///  Seven controls differ only in the two tables,
///  so the path they are read for is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outside = standsInItsOwnMountNamespace(table.join('4242'), table, THE_WORKTREE);
/// ```
fn outside(
    name: &str,
    ours: &str,
    theirs: &str,
) -> bool {
    let table: PathBuf = a_table(name, ours, theirs);
    return stands_in_its_own_mount_namespace(
        table.join("4242").as_path(),
        table.as_path(),
        Path::new(THE_WORKTREE),
    );
}

#[test]
fn a_table_that_is_a_copy_of_this_commands_mounts_is_not_outside() {
    assert!(
        !outside("mount-namespace-copy", OUR_MOUNTS, A_COPY_OF_OUR_MOUNTS),
        "a namespace copied from this one holds this command's own file systems and roots, so the folder at the \
         worktree's path is this worktree"
    );
}

#[test]
fn a_table_whose_mounts_are_this_commands_own_is_not_outside() {
    assert!(
        !outside("mount-namespace-here", OUR_MOUNTS, OUR_MOUNTS),
        "one shared mount puts the process in this command's own namespace"
    );
}

#[test]
fn a_table_that_mounts_another_file_system_over_the_worktrees_parent_is_outside() {
    assert!(
        outside(
            "mount-namespace-another-file-system",
            OUR_MOUNTS,
            ANOTHER_FILE_SYSTEM_OVER_THE_WORKTREES_PARENT
        ),
        "a mount of another file system at the folder holding the worktree is not this worktree"
    );
}

#[test]
fn one_file_system_named_at_another_point_is_read_as_this_folder() {
    assert!(
        !outside(
            "mount-namespace-another-point",
            OUR_MOUNTS,
            ONE_FILE_SYSTEM_AT_ANOTHER_POINT
        ),
        "the device and the root cannot tell this mount from this command's own, so nothing proves the process \
         outside and the worktree stays"
    );
}

#[test]
fn a_table_that_covers_no_such_path_is_never_outside() {
    assert!(
        !outside(
            "mount-namespace-no-covering-mount",
            OUR_MOUNTS,
            A_TABLE_THAT_COVERS_NO_SUCH_PATH
        ),
        "a mount nobody found proves nothing about the folder at the path"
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
    assert!(
        !outside("mount-namespace-shared", OUR_MOUNTS, shared),
        "the shared mount number keeps the process inside this command's own namespace"
    );
    let missing: PathBuf = a_table("mount-namespace-missing", OUR_MOUNTS, OUR_MOUNTS);
    std::fs::remove_file(missing.join("4242").join("mountinfo").as_path())
        .expect("the process's mount table goes");
    assert!(
        !stands_in_its_own_mount_namespace(
            missing.join("4242").as_path(),
            missing.as_path(),
            Path::new(THE_WORKTREE)
        ),
        "a refused table is never a proof"
    );
    let unreadable: PathBuf = a_table("mount-namespace-unparseable", OUR_MOUNTS, "");
    assert!(
        !stands_in_its_own_mount_namespace(
            unreadable.join("4242").as_path(),
            unreadable.as_path(),
            Path::new(THE_WORKTREE)
        ),
        "an empty table is never a proof"
    );
}

#[test]
fn this_command_stands_in_its_own_namespace() {
    assert!(
        !stands_in_its_own_mount_namespace(
            Path::new("/proc/self"),
            Path::new("/proc"),
            Path::new(THE_WORKTREE)
        ),
        "this command's own table is the table it is compared with"
    );
}

/// The variable that says a started child is the body below,
/// and the file it says it is ready in.
const STAND_IN_ANOTHER_MOUNT_NAMESPACE: &str = "CLI_GIT_TEST_MOUNT_NAMESPACE_CHILD";

/// The variable that names the folder the same child works in.
const ITS_WORKING_FOLDER: &str = "CLI_GIT_TEST_MOUNT_NAMESPACE_FOLDER";

/// What:
///  The child body:
///  wait in a mount namespace of its own,
///  saying it is ready in the file it is given.
/// Why:
///   Only a real process proves the kernel writes the tables this reading compares:
///  a namespace made from this one copies every mount,
///  and the copies take numbers of their own while the folder at a path stays the one it was.
///  It works in the folder the control named because the shell it is started through changed into it,
///  and not by a call here.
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

/// Wait for the marker or the end of the process that must write it.
/// An early exit carries the program's own error and status.
/// A child that never reaches the marker must not survive the failed test.
fn wait_for_the_namespace_copy(
    child: Child,
    ready: &Path,
) -> Result<Child, String> {
    let pid = child.id();
    let active = std::cell::RefCell::new(child);
    let finished = wait_until(&|| {
        return active
            .borrow_mut()
            .try_wait()
            .expect("check the namespace child's status")
            .is_some()
            || ready.exists();
    });
    let mut checked = active.into_inner();
    if let Some(status) = checked
        .try_wait()
        .expect("check the namespace child's exit")
    {
        let stderr = checked
            .stderr
            .take()
            .expect("the namespace child's diagnostic pipe");
        let diagnostic = std::io::read_to_string(stderr).expect("read the namespace child's error");
        return Err(format!(
            "the namespace child {pid} exited before it was ready ({status}). {}",
            diagnostic.trim()
        ));
    }
    if !finished {
        let _stopped = checked.kill();
        let _collected = wait_within(checked, CHILD_TEST_DEADLINE);
        return Err(format!(
            "the namespace child {pid} never wrote {}",
            ready.display()
        ));
    }
    return Ok(checked);
}

/// The negative case also runs where the kernel permits making a mount namespace.
#[test]
fn an_exited_namespace_copy_reports_the_start_error() {
    let ready = fixture("an-unavailable-mount-namespace").join("never-ready");
    let rejected = "--reject-this-namespace-copy-control";
    let mut command = std::process::Command::new("unshare");
    command.arg(rejected);
    command.stderr(std::process::Stdio::piped());
    let child = spawn_owned(&mut command).expect("start the invalid invocation");
    let pid = child.id();
    let problem = wait_for_the_namespace_copy(child, ready.as_path())
        .expect_err("an invalid option must prevent startup");
    assert!(problem.contains(rejected), "{problem}");
    assert!(problem.contains(&pid.to_string()), "{problem}");
}

/// What:
///  A real process in a copy of this command's mount namespace,
///  its working folder in the worktree,
///  answers the read with no:
///  the folder at this path there is this worktree.
/// Why:
///   The stand-in tables write what the control believes the kernel writes;
///  only a real namespace shows it,
///  and the two fields the reading compares are the kernel's own answer here,
///  on whichever file system the fixture root stands on.
///  `unshare` gives an account without privilege a user namespace and a mount namespace inside it,
///  and the copy of every mount takes a number of its own while its device and its root stay this command's,
///  which is the state a removal must not read as another folder.
#[test]
fn a_real_process_in_a_copied_mount_namespace_is_not_outside() {
    let root: PathBuf = fixture("mount-namespace-real");
    let ready: PathBuf = root.join("it-waits");
    let started_copy: Child = started(ChildTest {
        exact_test: "the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::worktree_process_mount_namespace::tests::a_process_in_another_mount_namespace_waits",
        environment: &[
            (STAND_IN_ANOTHER_MOUNT_NAMESPACE, ready.as_os_str()),
            (ITS_WORKING_FOLDER, root.as_os_str()),
        ],
        ignored: true,
        running_program: Some(ProgramRunningTheTest {
            // `unshare` makes the namespace, and the child's own shell changes into the worktree before the test
            // binary is started: a directory belongs to the whole process, so no source of this crate may change
            // this one (`checking_the_source_tree_against_the_rules::no_test_changes_the_process_directory_tests`). `$@` is the test binary and
            // the words it is given, which follow the shell's own name.
            program: "unshare",
            arguments_before_the_test_binary: &[
                "--user",
                "--map-root-user",
                "--mount",
                "--propagation",
                "private",
                "sh",
                "-c",
                "cd \"$CLI_GIT_TEST_MOUNT_NAMESPACE_FOLDER\" && exec \"$@\"",
                "the-child",
            ],
        }),
        standard_output: std::process::Stdio::null(),
        standard_error: std::process::Stdio::piped(),
        ..ChildTest::default()
    });
    let mut child = wait_for_the_namespace_copy(started_copy, ready.as_path())
        .expect("the namespace copy is ready");
    let entry: PathBuf = Path::new("/proc").join(child.id().to_string());
    // What:     `readlink` of each `ns/mnt` link answers the namespace's own identifier, and the two are compared as
    //           text.
    // Why:      The control has to prove the child really stands in a copy of this command's namespace, which is the
    //           state the read is about; a child that shared this command's would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readlinkSync(`/proc/${pid}/ns/mnt`)).not.toBe(readlinkSync('/proc/self/ns/mnt'));
    // ```
    let theirs: PathBuf =
        std::fs::read_link(entry.join("ns").join("mnt")).expect("the child's namespace");
    let ours: PathBuf =
        std::fs::read_link(Path::new("/proc/self/ns/mnt")).expect("this command's own namespace");
    let outside: bool =
        stands_in_its_own_mount_namespace(entry.as_path(), Path::new("/proc"), root.as_path());
    let _killed: std::io::Result<()> = child.kill();
    // What: `wait_within` collects the ending of the child of this test binary this control killed, under
    //  `CHILD_TEST_DEADLINE`.
    // Why:  the namespace the child stood in is already read, and a child that never ends must fail this control at a
    //  stated ceiling instead of holding the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(child, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(child, CHILD_TEST_DEADLINE);
    assert_ne!(
        theirs, ours,
        "`unshare --mount` puts the child in a mount namespace of its own"
    );
    assert!(
        !outside,
        "a copy of this command's mount namespace reaches this worktree through the same device and root, so the \
         folder at its path is this worktree"
    );
}

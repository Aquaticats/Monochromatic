//! What:
//!  Controls for reading which user namespace the commit service stands in:
//!  a fixture process table whose `self/ns/user` link names the first namespace,
//!  one that names another namespace,
//!  one whose link cannot be read,
//!  and a real process started under `unshare --user --map-root-user`.
//! Why:
//!  The service must judge landed worktrees only in the machine's first user namespace,
//!  and must keep judging when the answer cannot be read;
//!  the fixture links cover the first and unreadable answers on any host,
//!  and the real child proves the kernel's own link answers another namespace inside a new one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(userNamespaceStanding(fixtureWithLink(THE_FIRST_USER_NAMESPACE))).toBe('first');
//! expect(userNamespaceStanding(fixtureWithLink('user:[4026532392]'))).toBe('another');
//! expect(userNamespaceStanding(emptyFixture)).toBe('unreadable');
//! ```

use super::{
    NamespaceStanding,
    THE_FIRST_PROCESS_NAMESPACE,
    THE_FIRST_USER_NAMESPACE,
    process_namespace_standing,
    user_namespace_standing,
};
/// Import the disposable fixture root every control here removes when it ends.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
/// Import the bounded removal of a fixture root.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Import the helper that runs one named test of this binary in a child that must pass.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    ProgramRunningTheTest,
    passed,
};
/// Import `OsStr` so the marker handed to the child is bytes the environment holds.
use std::ffi::OsStr;
/// Import `Path` for the process-table paths the controls build.
use std::path::Path;

/// The name of the variable that marks the child this control starts under `unshare`.
/// Why:
///  The same test runs in the outer process and in the unshared child,
///  and only the child sees this variable and asserts the answer of its own namespace.
const IS_THE_UNSHARED_CHILD: &str = "CLI_GIT_TEST_USER_NAMESPACE_CHILD";

/// The test's own full module path,
/// which the child start asks libtest to run exactly.
const THIS_TEST: &str = "extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::which_namespaces_the_service_stands_in::tests::a_real_process_in_another_user_namespace_is_told_so";

/// What:
///  A fixture process table whose `self/ns/user` link holds `target`.
/// Why:
///  The read asks only that link,
///  so a fixture link spells either answer without needing a real namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function procOf(name: string, target: string): string { mkdirSync(join(root, 'self/ns')); symlinkSync(target, join(root, 'self/ns/user')); return root; }
/// ```
fn proc_with_user_namespace_link(
    name: &str,
    target: &str,
) -> std::path::PathBuf {
    // What: the fixture folder this control removes when it ends.
    // Why:  every control keeps its files under its own disposable fixture root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture(name);
    // ```
    let root: std::path::PathBuf = fixture(name);
    // What: the folder that holds the `ns` link under `self`.
    // Why:  creating the parent lets the symbolic link be made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(root, 'self', 'ns'), { recursive: true });
    // ```
    let holder: std::path::PathBuf = root.join("self").join("ns");
    std::fs::create_dir_all(holder.as_path()).expect("the namespace folder of the fixture");
    // What: a symbolic link whose target is the namespace spelling the read compares.
    // Why:  `read_link` reads this target text without needing the target to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(target, join(holder, 'user'));
    // ```
    std::os::unix::fs::symlink(target, holder.join("user"))
        .expect("the fixture user namespace link");
    return root;
}

/// What:
///  The first namespace's spelling is read as `First`,
///  another inode as `Another`,
///  and a missing link as `Unreadable`.
/// Why:
///  The service judges in `First`,
///  leaves the worktree to another service in `Another`,
///  and keeps judging as today in `Unreadable`.
#[test]
fn the_link_spells_the_first_namespace_another_one_and_no_answer() {
    // What: a fixture table whose link spells the kernel's first user namespace inode.
    // Why:  it must answer `First`, which is the state where the sweep judges as today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = procWithLink('userns-first', THE_FIRST_USER_NAMESPACE);
    // ```
    let first: std::path::PathBuf =
        proc_with_user_namespace_link("userns-read-first", THE_FIRST_USER_NAMESPACE);
    assert_eq!(
        user_namespace_standing(first.as_path()),
        NamespaceStanding::First,
        "the first namespace's spelling is read as the first namespace"
    );
    remove(first.as_path());
    // What: a fixture table whose link spells a child user namespace's inode.
    // Why:  any readable namespace other than the first must answer `Another`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const another = procWithLink('userns-another', 'user:[4026532392]');
    // ```
    let another: std::path::PathBuf =
        proc_with_user_namespace_link("userns-read-another", "user:[4026532392]");
    assert_eq!(
        user_namespace_standing(another.as_path()),
        NamespaceStanding::Another,
        "a child namespace's inode is read as another namespace"
    );
    remove(another.as_path());
    // What: a fixture table with no namespace link at all.
    // Why:  an answer that cannot be read must count as the state that judges as today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = fixture('userns-read-absent');
    // ```
    let absent: std::path::PathBuf = fixture("userns-read-absent");
    assert_eq!(
        user_namespace_standing(absent.as_path()),
        NamespaceStanding::Unreadable,
        "a missing namespace link is an answer that cannot be read"
    );
    remove(absent.as_path());
}

/// What:
///  A real child started under `unshare --user --map-root-user` reads its own process table
///  and finds itself in another user namespace than the machine's first one.
/// Why:
///  The fixture links prove only that this read compares the kernel's spelling;
///  only a real child in a user namespace shows the kernel really gives another inode under it.
#[test]
fn a_real_process_in_another_user_namespace_is_told_so() {
    // What: whether this process is the child the outer half started under `unshare`.
    // Why:  the child runs the check and asserts; the outer starts it with a marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[IS_THE_UNSHARED_CHILD]) { assert(userNamespaceStanding('/proc') === 'another'); process.exit(0); }
    // ```
    if std::env::var_os(IS_THE_UNSHARED_CHILD).is_some() {
        assert_eq!(
            user_namespace_standing(Path::new("/proc")),
            NamespaceStanding::Another,
            "a process in a user namespace of its own is in another one than the machine's first"
        );
        return;
    }
    // What: the request for one child of this test binary started under `unshare`.
    // Why:  `unshare --user --map-root-user` gives the child a user namespace of its own
    //       without changing this process's namespace or any other test thread's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = [IS_THE_UNSHARED_CHILD, '1'];
    // passed({ exactTest: THIS_TEST, environment: [marker], runningProgram: { program: 'unshare', argumentsBeforeTheTestBinary: ['--user', '--map-root-user'] } });
    // ```
    let marker: (&str, &OsStr) = (IS_THE_UNSHARED_CHILD, OsStr::new("1"));
    let _passed: std::process::Output = passed(ChildTest {
        exact_test: THIS_TEST,
        environment: &[marker],
        running_program: Some(ProgramRunningTheTest {
            program: "unshare",
            arguments_before_the_test_binary: &["--user", "--map-root-user"],
        }),
        ..ChildTest::default()
    });
}
/// What:
///  The process namespace's link gives the same three answers,
///  from a fixture table.
/// Why:
///  A rootful container stands in the first user namespace and a process namespace of its own.
#[test]
fn the_process_link_spells_the_first_namespace_another_one_and_no_answer() {
    let root: std::path::PathBuf = fixture("pidns-read");
    let holder: std::path::PathBuf = root.join("self").join("ns");
    assert_eq!(
        process_namespace_standing(root.as_path()),
        NamespaceStanding::Unreadable
    );
    std::fs::create_dir_all(holder.as_path()).expect("the namespace folder of the fixture");
    std::os::unix::fs::symlink(THE_FIRST_PROCESS_NAMESPACE, holder.join("pid"))
        .expect("the first namespace's link");
    assert_eq!(
        process_namespace_standing(root.as_path()),
        NamespaceStanding::First
    );
    std::fs::remove_file(holder.join("pid")).expect("the link goes");
    std::os::unix::fs::symlink("pid:[4026532392]", holder.join("pid"))
        .expect("another namespace's link");
    assert_eq!(
        process_namespace_standing(root.as_path()),
        NamespaceStanding::Another
    );
    remove(root.as_path());
}

/// What:
///  A real child started in a process namespace of its own reads another process namespace than the first.
/// Why:
///  The fixture links prove only the comparison;
///  this shows the kernel's own link.
///  No procfs is mounted:
///  the outer one lists the child,
///  and its link names the child's namespace.
#[test]
fn a_real_process_in_a_process_namespace_of_its_own_is_told_so() {
    if std::env::var_os(IS_THE_UNSHARED_CHILD).is_some() {
        assert_eq!(
            process_namespace_standing(Path::new("/proc")),
            NamespaceStanding::Another
        );
        return;
    }
    let marker: (&str, &OsStr) = (IS_THE_UNSHARED_CHILD, OsStr::new("1"));
    let _passed: std::process::Output = passed(ChildTest {
        exact_test: THE_PROCESS_NAMESPACE_TEST,
        environment: &[marker],
        running_program: Some(ProgramRunningTheTest {
            program: "unshare",
            arguments_before_the_test_binary: &["--user", "--map-root-user", "--pid", "--fork"],
        }),
        ..ChildTest::default()
    });
}

/// The full path of the test that runs itself in a process namespace of its own.
const THE_PROCESS_NAMESPACE_TEST: &str = "extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::which_namespaces_the_service_stands_in::tests::a_real_process_in_a_process_namespace_of_its_own_is_told_so";

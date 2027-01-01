//! Controls for the name of a worktree's service instance.

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::*;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::{
    GitDirUnreachable,
    INSTANCE_LENGTH,
    try_instance_of,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// Two worktrees of one repository have two instances,
/// and one worktree has one however its directory is spelled.
#[test]
fn an_instance_belongs_to_one_worktrees_own_git_directory() {
    let root = fixture("instance-names");
    let main = root.join("main/.git");
    let linked = root.join("main/.git/worktrees/linked");
    std::fs::create_dir_all(&linked).expect("directories");
    assert_ne!(
        instance_of(main.as_path()),
        instance_of(linked.as_path()),
        "two worktrees, two instances"
    );
    assert_eq!(instance_of(main.as_path()), instance_of(main.as_path()));
    let spelled = root.join("main/.git/worktrees/../");
    assert_eq!(
        instance_of(main.as_path()),
        instance_of(spelled.as_path()),
        "a relative part names the same directory"
    );
    let link = root.join("link-to-main");
    std::os::unix::fs::symlink(&main, &link).expect("link");
    assert_eq!(
        instance_of(main.as_path()),
        instance_of(link.as_path()),
        "a link names the same directory"
    );
    remove(root.as_path());
}

/// The suite names a worktree's service in TypeScript (`e2e/service-launch-fixture.ts`);
/// this vector is pinned there too,
/// so the two cannot drift apart.
#[test]
fn the_name_of_a_path_that_cannot_be_resolved_is_pinned() {
    assert_eq!(
        instance_of(Path::new("/nonexistent/instance-vector")),
        "b82882c15388721fd60c7ae28508d85b"
    );
}

/// The name fits a unit name and a socket path whatever the directory is called.
#[test]
fn the_name_is_short_and_plain_for_any_directory() {
    let long = Path::new(control_home("someone", "a/very/long/path")).join("x".repeat(400));
    let name = instance_of(long.as_path());
    assert_eq!(name.len(), INSTANCE_LENGTH);
    assert!(
        name.bytes().all(|byte| {
            return byte.is_ascii_hexdigit();
        }),
        "{name}"
    );
    assert!(
        socket_path(Path::new("/run/user/1000"), name.as_str())
            .as_os_str()
            .len()
            < 108,
        "a socket path must fit sun_path"
    );
    assert!(
        socket_unit_instance(name.as_str()).len() < 255
            && service_unit_instance(name.as_str()).len() < 255
    );
}

/// The socket is the instance's,
/// under the runtime directory,
/// and never the shared one an earlier release listened on.
#[test]
fn the_socket_is_the_instances_own() {
    let runtime = Path::new("/run/user/1000");
    let socket = socket_for(runtime, Path::new("/work/repo/.git"));
    assert!(socket.starts_with("/run/user/1000/monochromatic-git-policy-cli"));
    assert_ne!(socket, runtime.join(LEGACY_SOCKET_RELATIVE));
    assert_eq!(
        socket,
        socket_path(runtime, instance_of(Path::new("/work/repo/.git")).as_str())
    );
}

/// A Git directory that resolves has the same name from the checked and the unchecked function,
/// so no existing instance changes name.
#[test]
fn the_checked_name_equals_the_unchecked_name_for_a_directory_that_resolves() {
    let root = fixture("instance-checked-same");
    let git_dir = root.join("main/.git");
    std::fs::create_dir_all(&git_dir).expect("directories");
    assert_eq!(
        try_instance_of(git_dir.as_path()),
        Ok(instance_of(git_dir.as_path()))
    );
    remove(root.as_path());
}

/// A Git directory that cannot be resolved is refused with its path and the cause,
/// where the unchecked function would hash the text as given.
#[test]
fn the_checked_name_refuses_a_directory_that_cannot_be_resolved() {
    let root = fixture("instance-checked-dangling");
    let link = root.join("link");
    std::os::unix::fs::symlink(root.join("no-such-target"), &link).expect("dangling link");
    for unreachable in [root.join("absent/.git"), link.join(".git")] {
        let refusal: GitDirUnreachable = try_instance_of(unreachable.as_path())
            .expect_err("no name for an unreachable directory");
        assert_eq!(refusal.path, unreachable);
        let text: String = refusal.to_string();
        assert!(
            text.contains(unreachable.to_string_lossy().as_ref())
                && text.contains("No such file or directory"),
            "{text}"
        );
    }
    remove(root.as_path());
}

/// What:
///  One socket address holds a name of exactly `LONGEST_SOCKET_PATH` bytes and refuses one byte more.
/// Why:
///   The check that refuses a too-long runtime directory counts this limit from the kernel's field size,
/// and a limit one byte wrong would either refuse a name that works or let through one that the manager cannot bind.
/// The kernel is the only authority,
/// so the boundary is bound here:
/// the shorter name listens and the longer one fails.
#[test]
fn one_socket_address_holds_a_name_of_the_longest_length_and_no_more() {
    // The name must have room to be 107 bytes long, which the fixture root under the build directory does not give it.
    let root: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("a home directory")
        .join("temp/agent")
        .join(format!("sq{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("the short scratch directory");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::track_for_this_thread(root.as_path());
    let fits: PathBuf = root.join("x".repeat(LONGEST_SOCKET_PATH - root.as_os_str().len() - 1));
    assert_eq!(
        fits.as_os_str().len(),
        LONGEST_SOCKET_PATH,
        "the name fills the address to its last byte"
    );
    let listener: std::os::unix::net::UnixListener =
        std::os::unix::net::UnixListener::bind(&fits).expect("a name of the longest length binds");
    drop(listener);
    std::fs::remove_file(&fits).expect("the name goes");
    let past: PathBuf = root.join("x".repeat(LONGEST_SOCKET_PATH + 1 - root.as_os_str().len() - 1));
    assert_eq!(past.as_os_str().len(), LONGEST_SOCKET_PATH + 1);
    let refused: std::io::Result<std::os::unix::net::UnixListener> =
        std::os::unix::net::UnixListener::bind(&past);
    let error: std::io::Error = refused
        .map(drop)
        .expect_err("one byte more than the address holds cannot bind");
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::InvalidInput,
        "the kernel refuses it for its length: {error}"
    );
    assert!(
        error.to_string().contains("SUN_LEN"),
        "the refusal names the address limit: {error}"
    );
    remove(root.as_path());
}

/// What:
///  The number the prose states for the longest runtime directory a socket path carries is the one the function returns.
/// Why:
///   Two places state it — this module's doc of `longest_runtime_directory` and `SPEC.md`,
///  "Where the service listens" — and a number in prose that no test holds drifted once already:
/// the change that introduced the address forms first said 39 where the code gives 40.
/// A control that reads both files makes the next drift fail the suite instead of a person.
#[test]
fn the_longest_runtime_directory_the_prose_states_is_the_one_the_function_returns() {
    let instance: &str = "0123456789abcdef0123456789abcdef";
    let longest: usize = longest_runtime_directory(instance);
    let doc: String = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_socket_paths_and_unit_names_of_one_service_instance/service_instance.rs"
    ))
    .expect("this module's source");
    let spec: String = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/SPEC.md"))
        .expect("the specification");
    for (where_, text, stated) in [
        (
            "the doc of longest_runtime_directory",
            &doc,
            format!("it is {longest} bytes"),
        ),
        (
            "SPEC.md, \"Where the service listens\"",
            &spec,
            format!("at most {longest} bytes"),
        ),
    ] {
        assert!(
            text.contains(stated.as_str()),
            "{where_} must state the number the function returns, as {stated:?}; the function returns {longest}"
        );
    }
    // The doc's other claim about it: how many bytes a session's own runtime directory has spare.
    let session: usize = "/run/user/1000".len();
    let spare: usize = longest.saturating_sub(session);
    assert!(
        doc.contains(format!("which is {spare} fewer").as_str()),
        "the doc must state {spare} fewer than a session's runtime directory, which is {session} bytes"
    );
}

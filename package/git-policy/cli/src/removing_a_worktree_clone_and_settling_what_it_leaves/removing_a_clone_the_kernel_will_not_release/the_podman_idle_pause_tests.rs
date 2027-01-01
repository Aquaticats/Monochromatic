//! What:
//!  The controls that decide when a holder namespace is Podman's idle pause process alone,
//!  and the words that name it and the command a person runs.
//! Why:
//!  Only a namespace whose one process carries Podman's marker may be named as Podman's,
//!  and a second process in the same namespace keeps the holder treatment every namespace had before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theOnlyPodmanIdlePause(task, namespace, proc)).toBe(4242);
//! ```

use super::{
    PODMAN_IDLE_PROCESS_WORD,
    PODMAN_SYSTEM_MIGRATE_SENTENCE,
    the_only_podman_idle_pause,
    the_podman_pause_holder_line,
    the_podman_pause_refusal_words,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// The namespace every fixture process stands in.
const A_NAMESPACE: &str = "mnt:[4026532001]";
/// The marker Podman writes in the environment of its idle pause process.
const MARKER: &[u8] = b"_PODMAN_PAUSE=1\0";

/// One fixture process in a namespace,
/// with Podman's marker in its environment when `pause` is true.
fn a_process(
    proc: &Path,
    pid: &str,
    namespace: &str,
    pause: bool,
) {
    let process: PathBuf = proc.join(pid);
    let thread: PathBuf = process.join("task").join(pid);
    std::fs::create_dir_all(thread.join("ns").as_path()).expect("the fixture thread is made");
    std::os::unix::fs::symlink(namespace, thread.join("ns/mnt"))
        .expect("the namespace link is made");
    let environment: Vec<u8> = if pause {
        MARKER.to_vec()
    } else {
        format!("HOME={}\0", control_home("user", "")).into_bytes()
    };
    std::fs::write(process.join("environ"), environment.as_slice())
        .expect("the process environment is written");
    std::fs::write(thread.join("environ"), environment.as_slice())
        .expect("the thread environment is written");
}

#[test]
fn one_pause_process_alone_is_named_with_the_command_that_frees_its_copy() {
    let root: PathBuf = fixture("podman-pause-only-one-process");
    let proc: PathBuf = root.join("proc");
    a_process(proc.as_path(), "4242", A_NAMESPACE, true);
    let task: PathBuf = proc.join("4242/task/4242");
    assert_eq!(
        the_only_podman_idle_pause(task.as_path(), A_NAMESPACE, proc.as_path()),
        Some(4242),
        "the namespace's one process carries Podman's marker"
    );
    let words: String =
        the_podman_pause_refusal_words(A_NAMESPACE, &[(77, String::from("/srv/slot"))], 4242);
    for part in [
        PODMAN_IDLE_PROCESS_WORD,
        "process 4242",
        A_NAMESPACE,
        "`/srv/slot` (mount 77)",
        PODMAN_SYSTEM_MIGRATE_SENTENCE,
    ] {
        assert!(words.contains(part), "the words say {part:?}: {words}");
    }
    let line: String =
        the_podman_pause_holder_line(A_NAMESPACE, "/srv/slot", 77, "/proc/4242/task/4242", 4242);
    for part in [
        PODMAN_IDLE_PROCESS_WORD,
        "process 4242",
        A_NAMESPACE,
        "mount 77",
        PODMAN_SYSTEM_MIGRATE_SENTENCE,
    ] {
        assert!(line.contains(part), "the scan line says {part:?}: {line}");
    }
}

#[test]
fn a_second_process_in_the_same_namespace_or_a_process_without_the_marker_is_no_pause_holder() {
    let root: PathBuf = fixture("podman-pause-second-process");
    let proc: PathBuf = root.join("proc");
    a_process(proc.as_path(), "4242", A_NAMESPACE, true);
    a_process(proc.as_path(), "4343", A_NAMESPACE, false);
    let task: PathBuf = proc.join("4242/task/4242");
    assert_eq!(
        the_only_podman_idle_pause(task.as_path(), A_NAMESPACE, proc.as_path()),
        None,
        "another process beside the idle one keeps the namespace as it was"
    );
    let ordinary: PathBuf = fixture("podman-pause-no-marker");
    let ordinary_proc: PathBuf = ordinary.join("proc");
    a_process(ordinary_proc.as_path(), "5151", A_NAMESPACE, false);
    let ordinary_task: PathBuf = ordinary_proc.join("5151/task/5151");
    assert_eq!(
        the_only_podman_idle_pause(
            ordinary_task.as_path(),
            A_NAMESPACE,
            ordinary_proc.as_path()
        ),
        None,
        "a process without Podman's marker is not named as Podman's"
    );
}

//! What:
//!  The controls of the read that recognises a rootless Podman idle pause process.
//! Why:
//!  The marker is Podman's own,
//!  so a task that carries it is named as Podman's and a task without it or whose environment cannot be read is not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(isPodmanIdlePauseProcess(task)).toBe(true);
//! ```

use super::a_podman_idle_pause_process;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::PathBuf;

/// One task folder with the environment text the test states.
fn task_with_environment(
    name: &str,
    environment: &[u8],
) -> PathBuf {
    let root: PathBuf = fixture(name);
    let task: PathBuf = root.join("4242");
    std::fs::create_dir_all(task.as_path()).expect("the fixture task folder is made");
    std::fs::write(task.join("environ"), environment).expect("the fixture environment is written");
    return task;
}

#[test]
fn a_task_with_podmans_own_marker_is_the_idle_pause_process() {
    let with_marker: Vec<u8> = format!(
        "HOME={}\0_PODMAN_PAUSE=1\0PATH=/usr/bin\0",
        control_home("user", "")
    )
    .into_bytes();
    let task: PathBuf =
        task_with_environment("podman-pause-marker-present", with_marker.as_slice());
    assert!(
        a_podman_idle_pause_process(task.as_path()),
        "Podman's own marker names its idle pause process"
    );
}

#[test]
fn a_task_without_the_marker_or_without_a_readable_environment_is_no_pause_process() {
    let without_marker: Vec<u8> = format!(
        "HOME={}\0PODMAN_PAUSE=1\0_PATH=/usr/bin\0",
        control_home("user", "")
    )
    .into_bytes();
    let ordinary: PathBuf =
        task_with_environment("podman-pause-marker-absent", without_marker.as_slice());
    assert!(
        !a_podman_idle_pause_process(ordinary.as_path()),
        "a substring or another name is not Podman's marker"
    );
    let missing: PathBuf = fixture("podman-pause-marker-missing");
    assert!(
        !a_podman_idle_pause_process(missing.as_path()),
        "a task whose environment cannot be read is no pause process"
    );
}

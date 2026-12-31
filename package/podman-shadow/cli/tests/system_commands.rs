//! What:
//! The agent refusal of `podman system migrate` and `podman system reset` in the built shadow:
//! an agent is refused while a container runs or while podman cannot say,
//! and the command runs when no container runs or when a person started it.

use monochromatic_empty_home as _;

#[path = "support/world.rs"]
mod world;

use std::process::Output;

use crate::world::{
    World,
    arguments_of,
    make_world,
    run_shadow,
    words,
};

#[test]
fn an_agent_is_refused_migrate_while_a_container_runs() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["system", "migrate"],
        &[
            ("CLAUDECODE", "1"),
            ("FAKE_PODMAN_PS_OUTPUT", "container-id-one\n"),
        ],
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(78), "{stderr}");
    assert!(output.stdout.is_empty());
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("refused podman system migrate"), "{stderr}");
    assert!(stderr.contains("1 container"), "{stderr}");
}

#[test]
fn an_agent_is_refused_reset_while_a_container_runs() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["system", "reset"],
        &[
            ("PI_CODING_AGENT", "1"),
            ("FAKE_PODMAN_PS_OUTPUT", "one\ntwo\n"),
        ],
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(78), "{stderr}");
    assert!(output.stdout.is_empty());
    assert!(stderr.contains("refused podman system reset"), "{stderr}");
    assert!(stderr.contains("2 container"), "{stderr}");
}

#[test]
fn an_agent_may_migrate_when_no_container_runs() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["system", "migrate"],
        &[("CODEX_THREAD_ID", "thread"), ("FAKE_PODMAN_PS_OUTPUT", "")],
    );

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(arguments_of(&output), words(&["system", "migrate"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn an_agent_may_read_the_help_while_a_container_runs() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["system", "migrate", "--help"],
        &[
            ("CLAUDECODE", "1"),
            ("FAKE_PODMAN_PS_OUTPUT", "container-id-one\n"),
        ],
    );

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(
        arguments_of(&output),
        words(&["system", "migrate", "--help"])
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_person_may_migrate_while_a_container_runs() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["system", "migrate"],
        &[("FAKE_PODMAN_PS_OUTPUT", "container-id-one\n")],
    );

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(arguments_of(&output), words(&["system", "migrate"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn an_agent_is_refused_when_podman_cannot_say_whether_containers_run() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["system", "migrate"],
        &[
            ("CLAUDE_CODE_ENTRYPOINT", "cli"),
            ("FAKE_PODMAN_PS_STATUS", "125"),
            ("FAKE_PODMAN_PS_OUTPUT", ""),
        ],
    );
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(78), "{stderr}");
    assert!(output.stdout.is_empty());
    assert!(
        stderr.contains("could not say whether containers run"),
        "{stderr}"
    );
}

#[test]
fn the_global_options_stand_before_the_ps_question() {
    let world: World = make_world();
    let output: Output = run_shadow(
        &world,
        &["--root", "/tmp/another-store", "system", "migrate"],
        &[
            ("MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING", "1"),
            ("FAKE_PODMAN_PS_OUTPUT", ""),
        ],
    );

    assert_eq!(
        arguments_of(&output),
        words(&["--root", "/tmp/another-store", "system", "migrate"]),
        "{:?}",
        output.stderr
    );
}

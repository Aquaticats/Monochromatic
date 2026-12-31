//! What:
//! The pause note quirk of the built shadow:
//! a call from a user namespace that cannot reach Podman's pause process does not start the real program,
//! leaves `pause.pid` and the pause process alone,
//! answers Podman's own status 125 and says how to call it from outside.
//! Why:
//! Podman 6.2.1 takes a pause process it cannot open or read for a stranger and deletes `pause.pid`
//! (`pkg/rootless/rootless_linux.c`,
//! `check_stale_pause_pid` and `is_pause_process`),
//! and a private runtime folder shows it without touching this account's own Podman state.

use monochromatic_empty_home as _;

#[path = "support/pause_note_fixtures.rs"]
mod fixtures;
#[path = "support/world.rs"]
mod world;

/// Import the file-system calls that read and remove the test's note.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::PathBuf;
/// Import the child,
/// command,
/// and output types of the controls.
use std::process::{
    Child,
    Command,
    Output,
};

/// Import Podman's own status for a command that failed.
use podman_shadow::constants::PODMAN_GENERIC_ERROR_EXIT_CODE;

/// Import the fixture processes and user namespace runners.
use crate::fixtures::{
    FixtureProcess,
    pause_pid_file,
    process_exists,
    put_real_podman_behind_the_shadow,
    run_as_root_in_a_user_namespace,
    run_in_child_user_namespace,
    run_with_pause_process_below_ours,
    start_other_process,
    start_pause_process,
};
/// Import the shared test world and its helpers.
use crate::world::{
    FAKE_MARKER,
    World,
    arguments_of,
    make_world,
    run_shadow,
    words,
    write_program,
};

/// What:
/// Two calls of the real podman from a user namespace of their own leave the note and the process as they were.
/// Why:
/// `ps` meets the note in the C code before Go starts.
/// `search` is left out there,
/// and meets it later in the Go code.
/// In the fresh folders of this test Podman gives up before it gets there,
/// so without the protection the call fails here with Podman's own words and the note stays.
/// With folders that Podman has used before it deletes the note
/// (`doc/troubleshooting/rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.md`).
/// Port 1 of this computer answers nobody,
/// so no site is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const call of [['ps'], ['search', '--limit', '1', '127.0.0.1:1/x']]) expect(noteAfter(call)).toBe(noteBefore);
/// ```
#[test]
fn a_call_from_a_foreign_user_namespace_keeps_the_pause_note() {
    for arguments in [vec!["ps"], vec!["search", "--limit", "1", "127.0.0.1:1/x"]] {
        let world: World = make_world();
        put_real_podman_behind_the_shadow(&world);
        let pause: FixtureProcess = start_pause_process(&world);
        let pid: u32 = pause.id();
        let pause_file: PathBuf = pause_pid_file(&world);
        let note: String = fs::read_to_string(&pause_file).expect("read pause.pid before the call");
        let output: Output = run_in_child_user_namespace(&world, &arguments, &[]);
        let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

        assert_eq!(
            fs::read_to_string(&pause_file).ok(),
            Some(note),
            "{arguments:?}: the note is not what it was: {stderr}"
        );
        assert_eq!(
            output.status.code(),
            Some(PODMAN_GENERIC_ERROR_EXIT_CODE),
            "{arguments:?}: {stderr}"
        );
        assert!(output.stdout.is_empty(), "{:?}", output.stdout);
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(
            stderr.contains("systemd-run --user --pipe --wait"),
            "{stderr}"
        );
        assert!(stderr.contains("outside"), "{stderr}");
        assert!(process_exists(pid), "the pause process ended");
    }
}

#[test]
fn a_call_from_the_ordinary_place_starts_the_real_program() {
    let world: World = make_world();
    let _pause: FixtureProcess = start_pause_process(&world);
    let output: Output = run_shadow(&world, &["ps"], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["ps"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

/// Writes a fake podman that records whether it received `XDG_RUNTIME_DIR`.
fn write_fake_podman_that_records_the_runtime_folder(world: &World) {
    let script: &str = "#!/bin/sh\nif [ -n \"${XDG_RUNTIME_DIR:-}\" ]; then printf set > \"$FAKE_RECORD_FILE\"; fi\nprintf fake-podman-ran\nfor word in \"$@\"; do printf '\\nARG:%s' \"$word\"; done\nprintf '\\n'\n";
    write_program(&world.fake_directory.join("podman"), script.as_bytes());
}

#[test]
fn help_and_version_keep_the_note_without_handing_over_the_runtime_folder() {
    for arguments in [vec!["--version"], vec!["--help"], vec!["build", "--help"]] {
        let world: World = make_world();
        let pause: FixtureProcess = start_pause_process(&world);
        let pid: u32 = pause.id();
        let pause_file: PathBuf = pause_pid_file(&world);
        let note: String = fs::read_to_string(&pause_file).expect("read pause.pid before the call");
        write_fake_podman_that_records_the_runtime_folder(&world);
        let record: PathBuf = world.workspace.join("xdg-was-set");
        let output: Output = run_in_child_user_namespace(
            &world,
            &arguments,
            &[(
                "FAKE_RECORD_FILE",
                record.to_str().expect("workspace path is text"),
            )],
        );
        assert_eq!(
            output.status.code(),
            Some(0),
            "{arguments:?}: {:?}",
            output.stderr
        );
        assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
        assert_eq!(arguments_of(&output), words(&arguments));
        assert!(
            output.stderr.is_empty(),
            "{arguments:?}: {:?}",
            output.stderr
        );
        assert!(
            !record.exists(),
            "{arguments:?}: the real podman would have opened the pause note with XDG_RUNTIME_DIR set"
        );
        assert_eq!(
            fs::read_to_string(&pause_file).expect("read pause.pid after the call"),
            note
        );
        assert!(process_exists(pid), "the pause process ended");
    }
}

#[test]
fn calls_that_need_no_pause_process_go_on() {
    let world: World = make_world();
    let pause: FixtureProcess = start_pause_process(&world);
    let pid: u32 = pause.id();
    let pause_file: PathBuf = pause_pid_file(&world);
    let note: String = fs::read_to_string(&pause_file).expect("read pause.pid before the calls");
    for arguments in [
        vec!["--version"],
        vec!["--help"],
        vec!["version"],
        vec!["mount", "--help"],
        vec!["image", "scp", "one", "two"],
    ] {
        let output: Output = run_in_child_user_namespace(&world, &arguments, &[]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{arguments:?}: {:?}",
            output.stderr
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER),
            "{arguments:?}: {:?}",
            output.stdout
        );
        assert_eq!(arguments_of(&output), words(&arguments), "{arguments:?}");
        assert!(
            output.stderr.is_empty(),
            "{arguments:?}: {:?}",
            output.stderr
        );
    }
    assert_eq!(
        fs::read_to_string(&pause_file).expect("read pause.pid after the calls"),
        note
    );
    assert!(process_exists(pid), "the pause process ended");
}

#[test]
fn a_call_as_uid_zero_inside_podman_unshare_starts_the_real_program() {
    let world: World = make_world();
    let _pause: FixtureProcess = start_pause_process(&world);
    let output: Output = run_as_root_in_a_user_namespace(&world, &["ps"]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["ps"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_call_from_inside_a_container_starts_the_real_program() {
    let world: World = make_world();
    let output: Output = run_with_pause_process_below_ours(&world, &["ps"]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["ps"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn no_pause_pid_at_all_starts_the_real_program() {
    let world: World = make_world();
    fs::remove_file(pause_pid_file(&world)).expect("remove pause.pid");
    let output: Output = run_in_child_user_namespace(&world, &["ps"], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["ps"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

/// What:
/// A note whose process is gone does not keep a call from the real podman,
/// and the shadow leaves the note as it is.
/// Why:
/// Podman takes such a note away itself,
/// and that is right.
/// A stand-in for the real program shows that the call reached it,
/// whatever version of Podman a computer has:
/// 4.9 of Ubuntu does not look at the note in this way yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['ps']).stdout).toContain(FAKE_MARKER); expect(read(note)).toBe(String(gonePid));
/// ```
#[test]
fn a_pause_pid_whose_process_is_gone_is_left_to_podman() {
    let world: World = make_world();
    let mut gone: Child = Command::new("/bin/true")
        .spawn()
        .expect("start a short process");
    let pid: u32 = gone.id();
    let _ = gone.wait().expect("wait for the short process");
    let pause_file: PathBuf = pause_pid_file(&world);
    fs::write(&pause_file, pid.to_string()).expect("write a gone process number");
    let output: Output = run_in_child_user_namespace(&world, &["ps"], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["ps"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(
        fs::read_to_string(&pause_file).expect("read pause.pid after the call"),
        pid.to_string()
    );
}

#[test]
fn a_pause_pid_of_another_number_in_use_is_left_to_podman() {
    let world: World = make_world();
    let other: FixtureProcess = start_other_process();
    let pid: u32 = other.id();
    let pause_file: PathBuf = pause_pid_file(&world);
    fs::write(&pause_file, pid.to_string()).expect("write another live process number");
    let output: Output = run_in_child_user_namespace(&world, &["ps"], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["ps"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(
        fs::read_to_string(&pause_file).expect("read pause.pid after the call"),
        pid.to_string()
    );
    assert!(process_exists(pid), "the other process ended");
}

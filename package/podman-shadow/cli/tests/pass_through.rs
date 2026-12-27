//! What:
//! The built shadow started as `podman` and as `podman-shadow`:
//! it replaces itself with the real podman,
//! keeps its output and status,
//! finds the real podman behind its own link,
//! and stops a forged guard at its cap.

#[path = "support/world.rs"]
mod world;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
    Stdio,
};

use crate::world::{
    FAKE_MARKER,
    SHADOW_BINARY,
    World,
    env_paths,
    make_world,
    run_fake,
    run_shadow,
    shadow_command,
};

#[test]
fn version_answers_as_the_real_program_with_no_words_of_ours() {
    let world: World = make_world();
    let direct: Output = run_fake(&world, &["--version"], &[]);
    let shadowed: Output = run_shadow(&world, &["--version"], &[]);

    assert_eq!(shadowed.stdout, direct.stdout);
    assert!(shadowed.stderr.is_empty(), "{:?}", shadowed.stderr);
    assert_eq!(shadowed.status.code(), Some(0));
}

/// What:
/// With nothing at all in its environment the shadow answers as the installed podman does.
/// Why:
/// Pants asks each `podman` for its version that way,
/// and passes over one that does not answer.
#[test]
fn version_answers_with_an_empty_environment() {
    let world: World = make_world();
    let direct: Output = Command::new("/usr/bin/podman")
        .arg("--version")
        .env_clear()
        .output()
        .expect("start the installed podman");
    let shadowed: Output = Command::new(world.shadow_directory.join("podman"))
        .arg("--version")
        .env_clear()
        .output()
        .expect("start the shadow");

    assert_eq!(direct.status.code(), Some(0));
    assert_eq!(shadowed.stdout, direct.stdout);
    assert!(shadowed.stderr.is_empty(), "{:?}", shadowed.stderr);
    assert_eq!(shadowed.status.code(), Some(0));
}

#[test]
fn standard_output_and_exit_status_are_the_real_programs_own() {
    let world: World = make_world();
    let variables = [("FAKE_PODMAN_EXIT", "9")];
    let direct: Output = run_fake(&world, &["ps", "--all"], &variables);
    let shadowed: Output = run_shadow(&world, &["run", "--rm", "alpine", "true"], &variables);

    assert_eq!(
        String::from_utf8_lossy(&shadowed.stdout),
        format!("{FAKE_MARKER}\nARG:run\nARG:--rm\nARG:alpine\nARG:true\n")
    );
    assert_eq!(shadowed.status.code(), Some(9));
    assert!(shadowed.stderr.is_empty(), "{:?}", shadowed.stderr);
    assert_eq!(direct.status.code(), Some(9));
}

#[test]
fn the_shadow_replaces_itself_in_its_own_process() {
    let world: World = make_world();
    let mut command: Command = shadow_command(&world, &["--version"]);
    command.env("FAKE_PODMAN_PRINT_PID", "1");
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let child = command.spawn().expect("start the shadow");
    let child_pid = child.id();
    let output: Output = child.wait_with_output().expect("wait for the shadow");
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();

    assert_eq!(
        stdout,
        format!("{FAKE_MARKER}\nARG:--version\nPID:{child_pid}\n")
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_copy_of_the_shadow_on_the_search_path_is_passed_over() {
    let world: World = make_world();
    let copy_directory: PathBuf = world
        .shadow_directory
        .parent()
        .expect("the world folder")
        .join("copy");
    fs::create_dir_all(&copy_directory).expect("make the copy folder");
    let copy: PathBuf = copy_directory.join("podman");
    fs::copy(SHADOW_BINARY, &copy).expect("copy the shadow");
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o755)).expect("make the copy runnable");
    let path = env_paths(&[
        &world.shadow_directory,
        &copy_directory,
        &world.fake_directory,
    ]);
    let mut command: Command = shadow_command(&world, &["--version"]);
    command.env("PATH", path);
    let output: Output = command.output().expect("start the shadow");
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();

    assert!(stdout.starts_with(FAKE_MARKER), "{stdout}");
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_guard_at_its_cap_refuses_to_start_anything() {
    let world: World = make_world();
    let shadow: PathBuf = world.shadow_directory.join("podman");
    let script: String = format!(
        "PODMAN_SHADOW_GUARD=$(printf 'e\\n%s\\n8\\n/a\\n/b' \"$$\"); export PODMAN_SHADOW_GUARD; exec \"$1\" --version"
    );
    let output: Output = Command::new("/bin/sh")
        .args(["-c", &script, "sh"])
        .arg(&shadow)
        .current_dir(&world.workspace)
        .env_clear()
        .env("PATH", env_paths(&[&world.fake_directory]))
        .env("HOME", &world.home)
        .env("XDG_RUNTIME_DIR", &world.runtime)
        .output()
        .expect("start the shadow under a forged guard");

    assert_eq!(output.status.code(), Some(126));
    assert!(output.stdout.is_empty());
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(stderr.contains("stopped after 8 hops"), "{stderr}");
    assert!(stderr.contains("126"), "{stderr}");
}

#[test]
fn missing_real_podman_ends_with_127_and_no_standard_output() {
    let world: World = make_world();
    let mut command: Command = shadow_command(&world, &["--version"]);
    command.env("PATH", env_paths(&[&world.shadow_directory]));
    let output: Output = command.output().expect("start the shadow");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(127));
    assert!(output.stdout.is_empty());
    assert!(stderr.contains("no real podman found on PATH"), "{stderr}");
}

#[test]
fn started_under_its_own_name_it_answers_help_and_version() {
    let version: Output = Command::new(SHADOW_BINARY)
        .arg("--version")
        .env_clear()
        .output()
        .expect("start podman-shadow");
    assert_eq!(
        String::from_utf8_lossy(&version.stdout),
        format!("podman-shadow {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(version.status.code(), Some(0));

    let help: Output = Command::new(SHADOW_BINARY)
        .arg("--help")
        .env_clear()
        .output()
        .expect("start podman-shadow");
    let text: String = String::from_utf8_lossy(&help.stdout).to_string();
    assert!(text.contains("Shadows podman"), "{text}");
    assert_eq!(help.status.code(), Some(0));
}

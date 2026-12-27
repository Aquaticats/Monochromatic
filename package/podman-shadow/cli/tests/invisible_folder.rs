//! What:
//! The invisible folder quirk of the built shadow:
//! a folder that is a mount in the test's private mount namespace and absent from the pause process's mount list
//! is refused for a build before Podman fails,
//! and the controls show a visible folder,
//! no pause process and help
//! are not refused.

#[path = "support/world.rs"]
mod world;

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Output,
};

use crate::world::{
    FAKE_MARKER,
    World,
    arguments_of,
    env_paths,
    make_world,
    words,
};

const PRIVATE_UNSHARE: &str = "/usr/bin/unshare";
const MOUNT: &str = "/usr/bin/mount";
const SLEEP: &str = "/usr/bin/sleep";

/// A live sleep process whose number is written into the fixture pause.pid.
struct PauseProcess {
    child: Child,
}

impl Drop for PauseProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Starts a pause process and writes its number into the world's pause.pid.
fn start_pause_process(world: &World) -> PauseProcess {
    let child: Child = Command::new(SLEEP)
        .arg("60")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start the pause process fixture");
    let pause: PathBuf = world.runtime.join("libpod").join("tmp").join("pause.pid");
    fs::write(&pause, child.id().to_string()).expect("write the pause.pid fixture");
    return PauseProcess {
        child,
    };
}

/// Runs the shadow in a private user and mount namespace,
/// optionally binding one folder onto itself before `cd` into it.
fn run_in_private_mount(
    world: &World,
    folder: &Path,
    bind_folder: bool,
    arguments: &[&str],
    variables: &[(&str, &str)],
) -> Output {
    let shadow: PathBuf = world.shadow_directory.join("podman");
    let script: String = if bind_folder {
        format!("{MOUNT} --bind \"$1\" \"$1\" || exit 99; cd \"$1\" || exit 98; shift; exec \"$@\"")
    } else {
        String::from("cd \"$1\" || exit 98; shift; exec \"$@\"")
    };
    let mut command: Command = Command::new(PRIVATE_UNSHARE);
    command.args([
        "--user",
        "--map-root-user",
        "--mount",
        "--propagation",
        "private",
        "/bin/sh",
        "-c",
        &script,
        "sh",
    ]);
    command.arg(folder);
    command.arg(&shadow);
    command.args(arguments);
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", env_paths(&[&world.fake_directory]));
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    for (name, value) in variables {
        command.env(name, value);
    }
    return command.output().expect("start the shadow under unshare");
}

#[test]
fn a_mount_missing_from_the_pause_process_is_refused_for_a_build() {
    let world: World = make_world();
    let _pause: PauseProcess = start_pause_process(&world);
    let folder: PathBuf = world.workspace.join("mounted folder");
    fs::create_dir_all(&folder).expect("make the mounted folder");
    let output: Output = run_in_private_mount(&world, &folder, true, &["build", "."], &[]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(78), "{stderr}");
    assert!(output.stdout.is_empty());
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(
        stderr.contains("not visible to Podman's pause process"),
        "{stderr}"
    );
    assert!(stderr.contains("mounted folder"), "{stderr}");
}

#[test]
fn a_mount_missing_from_the_pause_process_is_refused_for_a_run() {
    let world: World = make_world();
    let _pause: PauseProcess = start_pause_process(&world);
    let folder: PathBuf = world.workspace.join("mounted run folder");
    fs::create_dir_all(&folder).expect("make the mounted folder");
    let output: Output =
        run_in_private_mount(&world, &folder, true, &["run", "alpine", "true"], &[]);

    assert_eq!(output.status.code(), Some(78), "{:?}", output.stderr);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not visible"));
}

#[test]
fn the_common_mount_is_not_refused() {
    let world: World = make_world();
    let _pause: PauseProcess = start_pause_process(&world);
    let folder: PathBuf = world.workspace.join("ordinary folder");
    fs::create_dir_all(&folder).expect("make the ordinary folder");
    let output: Output = run_in_private_mount(&world, &folder, false, &["build", "."], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(arguments_of(&output), words(&["build", "."]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn no_refusal_when_the_pause_process_is_gone() {
    let world: World = make_world();
    let pause: PathBuf = world.runtime.join("libpod").join("tmp").join("pause.pid");
    fs::remove_file(&pause).expect("remove the pause.pid fixture");
    let folder: PathBuf = world.workspace.join("mounted without pause");
    fs::create_dir_all(&folder).expect("make the mounted folder");
    let output: Output = run_in_private_mount(&world, &folder, true, &["build", "."], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_help_request_is_not_refused() {
    let world: World = make_world();
    let _pause: PauseProcess = start_pause_process(&world);
    let folder: PathBuf = world.workspace.join("mounted help folder");
    fs::create_dir_all(&folder).expect("make the mounted folder");
    let output: Output = run_in_private_mount(&world, &folder, true, &["build", "--help"], &[]);

    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(arguments_of(&output), words(&["build", "--help"]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

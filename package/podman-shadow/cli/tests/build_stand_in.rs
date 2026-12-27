//! What:
//! The stand-in quirk of the built shadow:
//! inside a private mount namespace of the test,
//! a fixture `/usr/local` holds
//! `lib/secret-store/crun-for-a-step-of-a-build`,
//! so the fixed path this program checks exists only there.
//! Why:
//! The file is not written on the host;
//! a private user and mount namespace shows the real fixed path without changing anything outside the test.

#[path = "support/world.rs"]
mod world;

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};

use crate::world::{
    World,
    arguments_of,
    env_paths,
    make_world,
    words,
};

const BUILD_STEP_RUNTIME_PATH: &str = "/usr/local/lib/secret-store/crun-for-a-step-of-a-build";
const PRIVATE_UNSHARE: &str = "/usr/bin/unshare";
const MOUNT: &str = "/usr/bin/mount";

/// Runs the shadow in a private mount namespace with `local` bound over `/usr/local`.
fn run_with_fixture_usr_local(
    world: &World,
    local: &Path,
    arguments: &[&str],
    variables: &[(&str, &str)],
) -> Output {
    let shadow: PathBuf = world.shadow_directory.join("podman");
    let script: String = format!("{MOUNT} --bind \"$1\" /usr/local || exit 99; shift; exec \"$@\"");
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
    command.arg(local);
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

/// Makes a fixture `/usr/local` tree,
/// with or without the runtime program.
fn fixture_usr_local(
    world: &World,
    with_runtime: bool,
) -> PathBuf {
    let local: PathBuf = world.home.join("usr-local");
    let store: PathBuf = local.join("lib").join("secret-store");
    fs::create_dir_all(&store).expect("make the fixture /usr/local tree");
    if with_runtime {
        let file: PathBuf = store.join("crun-for-a-step-of-a-build");
        fs::write(&file, "#!/bin/sh\nexit 0\n").expect("write the runtime stand-in");
    }
    return local;
}

#[test]
fn a_build_in_a_terminal_with_stand_ins_names_the_runtime_before_the_command() {
    let world: World = make_world();
    let local: PathBuf = fixture_usr_local(&world, true);
    let output: Output = run_with_fixture_usr_local(
        &world,
        &local,
        &["build", "--tag", "local/x", "."],
        &[("SECRET_SHELL", "1")],
    );

    assert_eq!(
        arguments_of(&output),
        words(&[
            "--runtime",
            BUILD_STEP_RUNTIME_PATH,
            "build",
            "--tag",
            "local/x",
            ".",
        ])
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("--runtime"), "{stderr}");
}

#[test]
fn image_build_and_buildx_build_also_get_the_runtime() {
    for command_words in [
        vec!["image", "build", "."],
        vec!["buildx", "build", "."],
        vec!["builder", "build", "."],
    ] {
        let world: World = make_world();
        let local: PathBuf = fixture_usr_local(&world, true);
        let output: Output =
            run_with_fixture_usr_local(&world, &local, &command_words, &[("SECRET_SHELL", "1")]);
        let mut expected: Vec<&str> = vec!["--runtime", BUILD_STEP_RUNTIME_PATH];
        expected.extend(command_words.iter().copied());
        assert_eq!(arguments_of(&output), words(&expected), "{command_words:?}");
    }
}

#[test]
fn no_runtime_is_added_without_the_terminal_variable() {
    let world: World = make_world();
    let local: PathBuf = fixture_usr_local(&world, true);
    let output: Output = run_with_fixture_usr_local(&world, &local, &["build", "."], &[]);

    assert_eq!(arguments_of(&output), words(&["build", "."]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn no_runtime_is_added_when_the_runtime_file_is_not_there() {
    let world: World = make_world();
    let local: PathBuf = fixture_usr_local(&world, false);
    let output: Output =
        run_with_fixture_usr_local(&world, &local, &["build", "."], &[("SECRET_SHELL", "1")]);

    assert_eq!(arguments_of(&output), words(&["build", "."]));
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_build_that_names_a_runtime_keeps_it() {
    for given in [
        vec!["build", "--runtime", "/usr/bin/crun", "."],
        vec!["--runtime", "/usr/bin/crun", "build", "."],
        vec!["build", "--runtime=/usr/bin/crun", "."],
    ] {
        let world: World = make_world();
        let local: PathBuf = fixture_usr_local(&world, true);
        let output: Output =
            run_with_fixture_usr_local(&world, &local, &given, &[("SECRET_SHELL", "1")]);
        assert_eq!(arguments_of(&output), words(&given), "{given:?}");
        assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    }
}

#[test]
fn a_build_with_no_network_is_left_alone() {
    for given in [
        vec!["build", "--network=none", "."],
        vec!["build", "--network", "none", "."],
    ] {
        let world: World = make_world();
        let local: PathBuf = fixture_usr_local(&world, true);
        let output: Output =
            run_with_fixture_usr_local(&world, &local, &given, &[("SECRET_SHELL", "1")]);
        assert_eq!(arguments_of(&output), words(&given), "{given:?}");
        assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    }
}

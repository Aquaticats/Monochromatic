#![allow(dead_code)] // Each test binary includes this support module whole and uses the part it needs.

//! What:
//! The disposable world a test of the built `podman-shadow` runs in:
//! a folder holding a link named `podman` to the built binary,
//! a fake real `podman` behind it that prints its arguments,
//! a workspace folder,
//! and a home and runtime folder of the test's own.
//! Why:
//! Every test needs the same arrangement and differs only in the call and the variables;
//! one builder keeps them from touching this account's own files or Podman state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type World = { shadowDirectory: string; fakeDirectory: string; workspace: string; home: string; runtime: string };
//! function makeWorld(): World { /* create folders, link the shadow, write the fake podman */ }
//! ```

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// The built shadow binary,
/// which Cargo builds before running integration tests.
pub const SHADOW_BINARY: &str = env!("CARGO_BIN_EXE_podman-shadow");

/// The first text the fake podman prints,
/// so tests can tell its output from the shadow's own.
pub const FAKE_MARKER: &str = "fake-podman-ran";

/// The mode a fixture program needs to be runnable by this account.
pub const RUNNABLE_MODE: u32 = 0o755;

/// The fake real `podman` shell script:
/// it answers a `ps --quiet` question from `FAKE_PODMAN_PS_OUTPUT`,
/// and every other call with the marker and one `ARG:` line per argument.
const FAKE_PODMAN: &str = r#"#!/bin/sh
is_ps=0
previous=""
for word in "$@"; do
  if [ "$previous" = "ps" ] && [ "$word" = "--quiet" ]; then
    is_ps=1
  fi
  previous="$word"
done
if [ "$is_ps" = 1 ]; then
  printf '%s' "${FAKE_PODMAN_PS_OUTPUT:-}"
  exit "${FAKE_PODMAN_PS_STATUS:-0}"
fi
printf '%s' "fake-podman-ran"
for word in "$@"; do
  printf '\nARG:%s' "$word"
done
printf '\n'
if [ -n "${FAKE_PODMAN_PRINT_PID:-}" ]; then
  printf 'PID:%s\n' "$$"
fi
if [ -n "${FAKE_PODMAN_SIGNAL:-}" ]; then
  kill -TERM "$$"
fi
exit "${FAKE_PODMAN_EXIT:-0}"
"#;

/// One test world,
/// removed when the value is dropped.
pub struct World {
    /// Keeps the folders alive until the test ends.
    _guard: tempfile::TempDir,
    /// The folder holding the link named `podman` to the built shadow.
    pub shadow_directory: PathBuf,
    /// The folder holding the fake real `podman`.
    pub fake_directory: PathBuf,
    /// The folder a test runs the shadow in.
    pub workspace: PathBuf,
    /// The `HOME` the shadow is given.
    pub home: PathBuf,
    /// The `XDG_RUNTIME_DIR` the shadow is given.
    pub runtime: PathBuf,
}

/// Makes a fresh world with a live pause process number in its runtime folder.
pub fn make_world() -> World {
    fs::create_dir_all(env!("CARGO_TARGET_TMPDIR")).expect("make the test scratch root");
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a test world");
    let root: PathBuf = guard.path().to_path_buf();
    let shadow_directory: PathBuf = root.join("shadow");
    let fake_directory: PathBuf = root.join("fake");
    let workspace: PathBuf = root.join("workspace");
    let home: PathBuf = root.join("home");
    let runtime: PathBuf = root.join("run");
    for folder in [
        &shadow_directory,
        &fake_directory,
        &workspace,
        &home,
        &runtime,
    ] {
        fs::create_dir_all(folder).expect("make a world folder");
    }
    symlink(SHADOW_BINARY, shadow_directory.join("podman")).expect("link the shadow as podman");
    write_program(&fake_directory.join("podman"), FAKE_PODMAN.as_bytes());
    let state: PathBuf = runtime.join("libpod").join("tmp");
    fs::create_dir_all(&state).expect("make the rootless state folder");
    // A live process number in pause.pid keeps the two pause-process quirks out of the way
    // of tests that are about another quirk.
    let pause_pid: PathBuf = state.join("pause.pid");
    fs::write(&pause_pid, std::process::id().to_string()).expect("write pause.pid");
    return World {
        _guard: guard,
        shadow_directory,
        fake_directory,
        workspace,
        home,
        runtime,
    };
}

/// Writes one executable file.
pub fn write_program(
    path: &Path,
    content: &[u8],
) {
    fs::write(path, content).expect("write a fixture program");
    fs::set_permissions(path, fs::Permissions::from_mode(RUNNABLE_MODE))
        .expect("make the fixture program runnable");
}

/// The search path that finds the shadow's `podman` link,
/// then the fake real `podman`.
pub fn search_path(world: &World) -> OsString {
    return env_paths(&[&world.shadow_directory, &world.fake_directory]);
}

/// Joins the listed folders into one search path value.
pub fn env_paths(folders: &[&Path]) -> OsString {
    let mut all: Vec<PathBuf> = Vec::new();
    for folder in folders {
        all.push(folder.to_path_buf());
    }
    return std::env::join_paths(all).expect("join a search path");
}

/// What:
/// `pub fn shadow_command` builds the command that runs the built shadow as `podman`
/// in the world's workspace,
/// with a cleared environment and the world's own folders.
/// Why:
/// `env_clear` keeps a variable of the test process (`PI_CODING_AGENT`,
/// `SECRET_SHELL`,
/// a proxy)
/// from reaching the shadow and changing what the test measures.
pub fn shadow_command(
    world: &World,
    arguments: &[&str],
) -> Command {
    let mut command: Command = Command::new(world.shadow_directory.join("podman"));
    command.args(arguments);
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", search_path(world));
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
    return command;
}

/// Runs the built shadow as `podman` with the given extra variables.
pub fn run_shadow(
    world: &World,
    arguments: &[&str],
    variables: &[(&str, &str)],
) -> Output {
    let mut command: Command = shadow_command(world, arguments);
    for (name, value) in variables {
        command.env(name, value);
    }
    return command.output().expect("start the shadow");
}

/// Runs the fake real podman directly,
/// without the shadow in front.
pub fn run_fake(
    world: &World,
    arguments: &[&str],
    variables: &[(&str, &str)],
) -> Output {
    let mut command: Command = Command::new(world.fake_directory.join("podman"));
    command.args(arguments);
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", search_path(world));
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    for (name, value) in variables {
        command.env(name, value);
    }
    return command.output().expect("start the fake podman");
}

/// What:
/// `pub fn arguments_of` reads the `ARG:` lines the fake podman printed.
/// Why:
/// The tests compare the exact argument list the shadow handed to the real program.
pub fn arguments_of(output: &Output) -> Vec<String> {
    return String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| return line.strip_prefix("ARG:").map(str::to_string))
        .collect();
}

/// Turns a list of borrowed words into owned strings for easy comparison.
pub fn words(texts: &[&str]) -> Vec<String> {
    return texts
        .iter()
        .map(|word| return (*word).to_string())
        .collect();
}

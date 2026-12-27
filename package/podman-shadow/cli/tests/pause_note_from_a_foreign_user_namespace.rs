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

#[path = "support/world.rs"]
mod world;

/// Import the file-system calls that make and read the test's fixtures.
use std::fs;
/// Import the link call that puts the real Podman behind the shadow.
use std::os::unix::fs::symlink;
/// Import the call that gives a fixture process the `argv[0]` Podman's pause process carries.
use std::os::unix::process::CommandExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child,
/// command,
/// output and standard-stream types.
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
/// Import the sleeping call of the fixture's wait.
use std::thread;
/// Import the span of time the fixture wait is bounded by.
use std::time::{
    Duration,
    Instant,
};

/// Import Podman's own status for a command that failed.
use podman_shadow::constants::PODMAN_GENERIC_ERROR_EXIT_CODE;

/// Import the shared test world and its helpers.
use crate::world::{
    FAKE_MARKER,
    World,
    arguments_of,
    env_paths,
    make_world,
    run_shadow,
    words,
};

/// The user namespace tool every guarded call of these tests runs under.
const UNSHARE: &str = "/usr/bin/unshare";
/// The pause program Podman runs (`pkg/rootless/rootless_linux.c`,
/// `do_pause`).
const CATATONIT: &str = "/usr/bin/catatonit";
/// The real Podman a private runtime folder puts behind the shadow.
const REAL_PODMAN: &str = "/usr/bin/podman";
/// The `/proc/<pid>/comm` text Podman's pause process has when it runs `catatonit -P`.
const CATATONIT_NAME: &str = "catatonit";
/// The variable Podman's own pause process carries (`pkg/rootless/rootless_linux.c`,
/// `create_pause_process`).
const PAUSE_VARIABLE: &str = "_PODMAN_PAUSE";
/// How long a fixture process is given to show its name in `/proc/<pid>/comm`.
const NAME_DEADLINE_SECONDS: u64 = 5;
/// How long the test waits between two looks at the fixture's name.
const NAME_POLL_MILLISECONDS: u64 = 10;

/// A child process that is killed and waited for when it goes out of scope.
struct FixtureProcess {
    /// The child this fixture started.
    child: Child,
}

impl FixtureProcess {
    /// The process number written into `pause.pid`.
    fn id(&self) -> u32 {
        return self.child.id();
    }
}

impl Drop for FixtureProcess {
    /// Ends the fixture process and waits for it,
    /// so no process of the test stays behind.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Waits until `/proc/<pid>/comm` holds `wanted`,
/// so the fixture is ready before the shadow reads it.
fn wait_for_name(
    pid: u32,
    wanted: &str,
) {
    let comm_file: PathBuf = PathBuf::from(format!("/proc/{pid}/comm"));
    let deadline: Instant = Instant::now() + Duration::from_secs(NAME_DEADLINE_SECONDS);
    while Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(&comm_file)
            && text.trim() == wanted
        {
            return;
        }
        thread::sleep(Duration::from_millis(NAME_POLL_MILLISECONDS));
    }
    panic!("fixture process {pid} did not show the name {wanted}");
}

/// Starts a pause process fixture the way Podman's `do_pause` runs it,
/// and writes its number into the world's `pause.pid`.
fn start_pause_process(world: &World) -> FixtureProcess {
    let child: Child = Command::new(CATATONIT)
        .arg0(CATATONIT_NAME)
        .arg("-P")
        .env(PAUSE_VARIABLE, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the pause process fixture");
    let process: FixtureProcess = FixtureProcess {
        child,
    };
    wait_for_name(process.id(), CATATONIT_NAME);
    let pause: PathBuf = world.runtime.join("libpod").join("tmp").join("pause.pid");
    fs::write(&pause, process.id().to_string()).expect("write the fixture pause.pid");
    return process;
}

/// Starts a live process of another program,
/// for the stale-number control.
fn start_other_process() -> FixtureProcess {
    let child: Child = Command::new("/bin/sleep")
        .arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the other process fixture");
    return FixtureProcess {
        child,
    };
}

/// Replaces the world's fake Podman with the real one,
/// keeping the world's private folders.
fn put_real_podman_behind_the_shadow(world: &World) {
    let fake: PathBuf = world.fake_directory.join("podman");
    fs::remove_file(&fake).expect("remove the fake podman");
    symlink(REAL_PODMAN, &fake).expect("link the real podman into the world");
}

/// The world's search path with the shared folders both fake and real runs need.
fn world_search_path(world: &World) -> std::ffi::OsString {
    return env_paths(&[
        &world.shadow_directory,
        &world.fake_directory,
        Path::new("/usr/bin"),
        Path::new("/bin"),
    ]);
}

/// Fills a command with the world's cleared environment and private folders.
fn world_command(
    world: &World,
    command: &mut Command,
) {
    command.current_dir(&world.workspace);
    command.env_clear();
    command.env("PATH", world_search_path(world));
    command.env("HOME", &world.home);
    command.env("XDG_RUNTIME_DIR", &world.runtime);
    command.env("XDG_CONFIG_HOME", world.home.join(".config"));
}

/// Runs the shadow inside a child user namespace whose effective user id maps to this account's user id.
fn run_in_child_user_namespace(
    world: &World,
    arguments: &[&str],
    variables: &[(&str, &str)],
) -> Output {
    let uid: u32 = unsafe { libc::geteuid() };
    let gid: u32 = unsafe { libc::getegid() };
    let mut command: Command = Command::new(UNSHARE);
    command.args([
        "--user",
        &format!("--map-user={uid}"),
        &format!("--map-group={gid}"),
    ]);
    command.arg(world.shadow_directory.join("podman"));
    command.args(arguments);
    world_command(world, &mut command);
    for (name, value) in variables {
        command.env(name, value);
    }
    return command.output().expect("start the shadow in a child user namespace");
}

/// Runs the shadow as uid 0 inside a user namespace of its own.
fn run_as_root_in_a_user_namespace(
    world: &World,
    arguments: &[&str],
) -> Output {
    let mut command: Command = Command::new(UNSHARE);
    command.args(["--user", "--map-root-user"]);
    command.arg(world.shadow_directory.join("podman"));
    command.args(arguments);
    world_command(world, &mut command);
    return command.output().expect("start the shadow as root in a user namespace");
}

/// Runs the shadow in a user namespace whose pause process stands in a child user namespace,
/// as a container's Podman sees its own pause process.
fn run_with_pause_process_below_ours(
    world: &World,
    arguments: &[&str],
) -> Output {
    let uid: u32 = unsafe { libc::geteuid() };
    let gid: u32 = unsafe { libc::getegid() };
    let pause_file: PathBuf = world.runtime.join("libpod").join("tmp").join("pause.pid");
    let script: String = format!(
        "set -u\n\
         env {PAUSE_VARIABLE}=1 {UNSHARE} --user --map-user={uid} --map-group={gid} /bin/bash -c 'exec -a {CATATONIT_NAME} {CATATONIT} -P' >/dev/null 2>&1 &\n\
         child=$!\n\
         while [ \"$(cat /proc/$child/comm 2>/dev/null)\" != {CATATONIT_NAME} ]; do /bin/sleep 0.02; done\n\
         printf '%s' \"$child\" > \"$1\"\n\
         \"$2\" \"${{@:3}}\"\n\
         status=$?\n\
         kill \"$child\" 2>/dev/null || true\n\
         wait \"$child\" 2>/dev/null || true\n\
         exit $status\n"
    );
    let mut command: Command = Command::new(UNSHARE);
    command.args([
        "--user",
        &format!("--map-user={uid}"),
        &format!("--map-group={gid}"),
        "/bin/bash",
        "-c",
        &script,
        "sh",
    ]);
    command.arg(&pause_file);
    command.arg(world.shadow_directory.join("podman"));
    command.args(arguments);
    world_command(world, &mut command);
    return command.output().expect("start the shadow with a pause process in a child user namespace");
}

/// Whether the process of this number still stands in `/proc`.
fn process_exists(pid: u32) -> bool {
    return PathBuf::from(format!("/proc/{pid}")).exists();
}

/// What:
/// `fn pause_pid_file(world: &World) -> PathBuf` names the runtime folder's `pause.pid`.
/// Why:
/// Every test checks the file and its content after the call.
fn pause_pid_file(world: &World) -> PathBuf {
    return world.runtime.join("libpod").join("tmp").join("pause.pid");
}

#[test]
fn a_call_from_a_foreign_user_namespace_keeps_the_pause_note() {
    let world: World = make_world();
    put_real_podman_behind_the_shadow(&world);
    let pause: FixtureProcess = start_pause_process(&world);
    let pid: u32 = pause.id();
    let pause_file: PathBuf = pause_pid_file(&world);
    let note: String = fs::read_to_string(&pause_file).expect("read pause.pid before the call");
    let output: Output = run_in_child_user_namespace(&world, &["ps"], &[]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(PODMAN_GENERIC_ERROR_EXIT_CODE), "{stderr}");
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("systemd-run --user --pipe --wait"), "{stderr}");
    assert!(stderr.contains("outside"), "{stderr}");
    assert!(!stderr.contains("pause.pid file refers"), "{stderr}");
    assert_eq!(
        fs::read_to_string(&pause_file).expect("read pause.pid after the call"),
        note
    );
    assert!(process_exists(pid), "the pause process ended");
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
        assert_eq!(output.status.code(), Some(0), "{arguments:?}: {:?}", output.stderr);
        assert!(
            String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER),
            "{arguments:?}: {:?}",
            output.stdout
        );
        assert_eq!(arguments_of(&output), words(&arguments), "{arguments:?}");
        assert!(output.stderr.is_empty(), "{arguments:?}: {:?}", output.stderr);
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

#[test]
fn a_pause_pid_whose_process_is_gone_is_left_to_podman() {
    let world: World = make_world();
    put_real_podman_behind_the_shadow(&world);
    let mut gone: Child = Command::new("/bin/true").spawn().expect("start a short process");
    let pid: u32 = gone.id();
    let _ = gone.wait().expect("wait for the short process");
    let pause_file: PathBuf = pause_pid_file(&world);
    fs::write(&pause_file, pid.to_string()).expect("write a gone process number");
    let output: Output = run_in_child_user_namespace(&world, &["ps"], &[]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    // `pause.pid file refers` is Podman's own line at `pkg/rootless/rootless_linux.c:690`.
    assert!(stderr.contains("pause.pid file refers"), "{stderr}");
    assert!(!pause_file.exists(), "Podman did not remove the stale note");
    assert_eq!(output.status.code(), Some(PODMAN_GENERIC_ERROR_EXIT_CODE), "{stderr}");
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

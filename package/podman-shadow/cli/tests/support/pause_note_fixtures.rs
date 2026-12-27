//! What:
//! The fixture world and process runners of the pause note tests:
//! a pause process Podman itself would run,
//! the real Podman behind the shadow,
//! and child user namespaces that cannot reach the pause process or hold it below their own.
//! Why:
//! Every test runs against a private runtime folder and leaves this account's own Podman state alone.

/// Import the owned operating-system text type.
use std::ffi::OsString;
/// Import the file-system calls that make and read the fixtures.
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

/// Import the shared test world and its search path builder.
use crate::world::{
    World,
    env_paths,
};

/// The user namespace tool every guarded call of these tests runs under.
pub const UNSHARE: &str = "/usr/bin/unshare";
/// The pause program Podman runs (`pkg/rootless/rootless_linux.c`,
/// `do_pause`).
pub const CATATONIT: &str = "/usr/bin/catatonit";
/// The real Podman a private runtime folder puts behind the shadow.
pub const REAL_PODMAN: &str = "/usr/bin/podman";
/// The `/proc/<pid>/comm` text Podman's pause process has when it runs `catatonit -P`.
pub const CATATONIT_NAME: &str = "catatonit";
/// The variable Podman's own pause process carries (`pkg/rootless/rootless_linux.c`,
/// `create_pause_process`).
pub const PAUSE_VARIABLE: &str = "_PODMAN_PAUSE";
/// How long a fixture process is given to show its name in `/proc/<pid>/comm`.
const NAME_DEADLINE_SECONDS: u64 = 5;
/// How long the test waits between two looks at the fixture's name.
const NAME_POLL_MILLISECONDS: u64 = 10;
/// What:
/// How often the script below looks for the name of its pause process,
/// a fiftieth of a second apart,
/// before it gives up.
/// Why:
/// As long as `NAME_DEADLINE_SECONDS` in all.
/// Without an end the script waited for ever on a computer without `catatonit`,
/// and the whole test task was stopped after twenty minutes without a word
/// (run 52095850972 of GitHub on 2026-12-27).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_LOOKS_FOR_A_NAME = NAME_DEADLINE_SECONDS * 50;
/// ```
const MOST_LOOKS_FOR_A_NAME: u64 = NAME_DEADLINE_SECONDS * 50;
/// The status with which that script says that its pause process did not start,
/// which neither the shadow nor Podman uses.
const FIXTURE_DID_NOT_START: i32 = 97;

/// A child process that is killed and waited for when it goes out of scope.
pub struct FixtureProcess {
    /// The child this fixture started.
    child: Child,
}

impl FixtureProcess {
    /// The process number written into `pause.pid`.
    pub fn id(&self) -> u32 {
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

/// What:
/// Waits until a process shows its name and a command line.
/// Why:
/// The kernel gives a program that starts its name first and its command line a moment later.
/// In 7 of 300 starts on 2026-12-27 the name stood alone,
/// for up to 0.025 ms,
/// and for longer when many tests run and the process is put on hold just then.
/// The shadow takes a process without a command line for something it does not know,
/// and lets the real podman start.
/// Podman itself writes its note only when the process is there,
/// so no person meets that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (read(`/proc/${pid}/comm`).trim() !== wanted || read(`/proc/${pid}/cmdline`) === '') await delay(10);
/// ```
fn wait_for_name(
    pid: u32,
    wanted: &str,
) {
    let comm_file: PathBuf = PathBuf::from(format!("/proc/{pid}/comm"));
    let command_line_file: PathBuf = PathBuf::from(format!("/proc/{pid}/cmdline"));
    let deadline: Instant = Instant::now() + Duration::from_secs(NAME_DEADLINE_SECONDS);
    while Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(&comm_file)
            && text.trim() == wanted
            && fs::read(&command_line_file).is_ok_and(|line| return !line.is_empty())
        {
            return;
        }
        thread::sleep(Duration::from_millis(NAME_POLL_MILLISECONDS));
    }
    panic!("fixture process {pid} did not show the name {wanted}");
}

/// Starts a pause process fixture the way Podman's `do_pause` runs it,
/// and writes its number into the world's `pause.pid`.
pub fn start_pause_process(world: &World) -> FixtureProcess {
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
    let pause: PathBuf = pause_pid_file(world);
    fs::write(&pause, process.id().to_string()).expect("write the fixture pause.pid");
    return process;
}

/// Starts a live process of another program,
/// for the stale-number control.
pub fn start_other_process() -> FixtureProcess {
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
pub fn put_real_podman_behind_the_shadow(world: &World) {
    let fake: PathBuf = world.fake_directory.join("podman");
    fs::remove_file(&fake).expect("remove the fake podman");
    symlink(REAL_PODMAN, &fake).expect("link the real podman into the world");
}

/// The world's search path with the shared folders both fake and real runs need.
fn world_search_path(world: &World) -> OsString {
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
pub fn run_in_child_user_namespace(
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
    return command
        .output()
        .expect("start the shadow in a child user namespace");
}

/// Runs the shadow as uid 0 inside a user namespace of its own.
pub fn run_as_root_in_a_user_namespace(
    world: &World,
    arguments: &[&str],
) -> Output {
    let mut command: Command = Command::new(UNSHARE);
    command.args(["--user", "--map-root-user"]);
    command.arg(world.shadow_directory.join("podman"));
    command.args(arguments);
    world_command(world, &mut command);
    return command
        .output()
        .expect("start the shadow as root in a user namespace");
}

/// Runs the shadow in a user namespace whose pause process stands in a child user namespace,
/// as a container's Podman sees its own pause process.
pub fn run_with_pause_process_below_ours(
    world: &World,
    arguments: &[&str],
) -> Output {
    let uid: u32 = unsafe { libc::geteuid() };
    let gid: u32 = unsafe { libc::getegid() };
    let pause_file: PathBuf = pause_pid_file(world);
    let script: String = format!(
        "set -u\n\
         env {PAUSE_VARIABLE}=1 {UNSHARE} --user --map-user={uid} --map-group={gid} /bin/bash -c 'exec -a {CATATONIT_NAME} {CATATONIT} -P' >/dev/null 2>&1 &\n\
         child=$!\n\
         tries=0\n\
         while [ \"$(cat /proc/$child/comm 2>/dev/null)\" != {CATATONIT_NAME} ]; do\n\
           tries=$((tries + 1))\n\
           if [ $tries -gt {MOST_LOOKS_FOR_A_NAME} ]; then echo '{CATATONIT} did not start in a user namespace below this one' >&2; kill \"$child\" 2>/dev/null; exit {FIXTURE_DID_NOT_START}; fi\n\
           /bin/sleep 0.02\n\
         done\n\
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
    return command
        .output()
        .expect("start the shadow with a pause process in a child user namespace");
}

/// Whether the process of this number still stands in `/proc`.
pub fn process_exists(pid: u32) -> bool {
    return PathBuf::from(format!("/proc/{pid}")).exists();
}

/// What:
/// `fn pause_pid_file(world: &World) -> PathBuf` names the runtime folder's `pause.pid`.
/// Why:
/// Every test checks the file and its content after the call.
pub fn pause_pid_file(world: &World) -> PathBuf {
    return world.runtime.join("libpod").join("tmp").join("pause.pid");
}

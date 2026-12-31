//! What:
//! The lost conmon pid quirk of the built shadow:
//! when Podman's pause process is gone and a running container's `userdata/conmon.pid` is missing,
//! the shadow writes the one matching live conmon process number back with no trailing newline.
//! Why:
//! The process is a real child named `conmon` whose command line names the missing pid file,
//! so the check proves the conditions of the troubleshooting page rather than a stand-in for them.

use monochromatic_empty_home as _;

#[path = "support/world.rs"]
mod world;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::thread;
use std::time::{
    Duration,
    Instant,
};

use crate::world::{
    FAKE_MARKER,
    World,
    make_world,
    run_shadow,
};

/// Removes the pause process file so the shadow sees no pause process.
fn remove_pause_file(world: &World) {
    let pause: PathBuf = world.runtime.join("libpod").join("tmp").join("pause.pid");
    fs::remove_file(&pause).expect("remove the fixture pause.pid");
}

/// Makes a container run folder and answers its missing conmon pid file path.
fn container_pid_file(
    world: &World,
    id: &str,
) -> PathBuf {
    let userdata: PathBuf = world
        .runtime
        .join("containers")
        .join("overlay-containers")
        .join(id)
        .join("userdata");
    fs::create_dir_all(&userdata).expect("make the container userdata folder");
    return userdata.join("conmon.pid");
}

/// A child process that is killed and waited for when it goes out of scope.
struct FixtureProcess {
    child: Child,
}

impl FixtureProcess {
    fn id(&self) -> u32 {
        return self.child.id();
    }
}

impl Drop for FixtureProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Starts a child process that sleeps in a shell read with a chosen program name.
fn start_process(
    world: &World,
    program_name: &str,
    pid_file: &Path,
) -> FixtureProcess {
    let link: PathBuf = world.home.join(program_name);
    if !link.exists() {
        symlink("/bin/sh", &link).expect("make the process-name link");
    }
    let script: &str = "while IFS= read -r line; do :; done";
    let child: Child = Command::new(&link)
        .args(["-c", script, "sh", "--conmon-pidfile"])
        .arg(pid_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the fixture process");
    let process: FixtureProcess = FixtureProcess {
        child,
    };
    let comm_file: PathBuf = PathBuf::from(format!("/proc/{}/comm", process.id()));
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(&comm_file)
            && text.trim() == program_name
        {
            return process;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("fixture process was not named {program_name}");
}

#[test]
fn a_missing_conmon_pid_is_written_when_the_pause_process_is_gone() {
    let world: World = make_world();
    remove_pause_file(&world);
    let pid_file: PathBuf = container_pid_file(&world, "container-one");
    let child: FixtureProcess = start_process(&world, "conmon", &pid_file);
    let expected: String = child.id().to_string();
    let output: Output = run_shadow(&world, &["--version"], &[]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(
        fs::read_to_string(&pid_file).expect("read the repaired pid file"),
        expected
    );
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(String::from_utf8_lossy(&output.stdout).starts_with(FAKE_MARKER));
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("container-one"), "{stderr}");
    assert!(stderr.contains(&expected), "{stderr}");
}

#[test]
fn nothing_is_written_while_the_pause_process_is_alive() {
    let world: World = make_world();
    let pid_file: PathBuf = container_pid_file(&world, "container-two");
    let _child: FixtureProcess = start_process(&world, "conmon", &pid_file);
    let output: Output = run_shadow(&world, &["--version"], &[]);

    assert!(
        !pid_file.exists(),
        "the pid file was written while pause.pid is alive"
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn an_existing_pid_file_is_left_alone() {
    let world: World = make_world();
    remove_pause_file(&world);
    let pid_file: PathBuf = container_pid_file(&world, "container-three");
    fs::write(&pid_file, "123").expect("write the existing pid file");
    let _child: FixtureProcess = start_process(&world, "conmon", &pid_file);
    let output: Output = run_shadow(&world, &["--version"], &[]);

    assert_eq!(
        fs::read_to_string(&pid_file).expect("read the pid file"),
        "123"
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn a_process_that_is_not_named_conmon_is_not_written() {
    let world: World = make_world();
    remove_pause_file(&world);
    let pid_file: PathBuf = container_pid_file(&world, "container-four");
    let _child: FixtureProcess = start_process(&world, "other", &pid_file);
    let output: Output = run_shadow(&world, &["--version"], &[]);

    assert!(!pid_file.exists(), "a process not named conmon was written");
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

#[test]
fn namespace_handles_keep_the_repair_away() {
    let world: World = make_world();
    remove_pause_file(&world);
    let handles: PathBuf = world.runtime.join("libpod").join("tmp").join("ns_handles");
    fs::write(&handles, "").expect("write the ns_handles fixture");
    let pid_file: PathBuf = container_pid_file(&world, "container-five");
    let _child: FixtureProcess = start_process(&world, "conmon", &pid_file);
    let output: Output = run_shadow(&world, &["--version"], &[]);

    assert!(
        !pid_file.exists(),
        "the pid file was written with ns_handles present"
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
}

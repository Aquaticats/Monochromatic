//! What:
//! End-to-end tests of the Cargo last-use database check in the built shadow.
//! Why:
//! The unit tests cover the check on disposable Cargo homes,
//! and these tests run the built binary as `cargo` to show the check runs before a Pi run enters its private
//! Cargo namespace,
//! stays silent for a held lock,
//! survives a closed standard error,
//! and never reads the private `.global-cache` inside that namespace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair.e2e.test.ts
//! it('checks the shared database before entering the private namespace', async () => { ... });
//! ```

mod paths_of_a_replayed_build;

/// What:
/// `use rustix::fs::{FlockOperation, flock};` imports the lock operation and call.
/// Why:
/// One control holds Cargo's package-cache lock while the shadow runs and expects no stderr line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no bindings for flock(2).
/// ```
use rustix::fs::{
    FlockOperation,
    flock,
};
/// What:
/// `use std::fs;` imports the file-system calls that build the disposable fixtures.
/// Why:
/// Every test makes its own Cargo home,
/// repository and stand-in cargo there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::fs::File;` imports an open file handle.
/// Why:
/// The lock control keeps the lock file open and the closed-stderr control passes a pipe end as standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a numerical descriptor
/// ```
use std::fs::File;
/// What:
/// `use std::io::Read;` imports the trait that reads the child's standard output.
/// Why:
/// The closed-stderr control captures standard output after the child ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.readFileSync
/// ```
use std::io::Read;
/// What:
/// `use std::os::fd::FromRawFd;` imports the trait that turns a raw descriptor into an owned file.
/// Why:
/// The closed-stderr control makes a pipe and gives its write end to the child as standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node creates pipes through child_process.
/// ```
use std::os::fd::FromRawFd;
/// What:
/// `use std::os::unix::fs::{PermissionsExt, symlink};` imports the executable-mode setter and symbolic link call.
/// Why:
/// The shadow runs through a link named `cargo`,
/// and the stand-in cargo must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// The fixture keeps the paths it builds and names them in commands and assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;
/// What:
/// `use std::process::{Command, Output, Stdio};` imports the child-process builder,
/// captured output and the stream choice.
/// Why:
/// Each test starts the built shadow as `cargo` and reads its streams and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};
/// What:
/// `use std::thread::sleep;` imports the delay between polls of a child that should end.
/// Why:
/// The closed-stderr control polls its child against a deadline instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics.wait or await setTimeout
/// ```
use std::thread::sleep;
/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a monotonic moment.
/// Why:
/// The closed-stderr control keeps a deadline on its child and kills only its own child at that deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now and setTimeout
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use crate::paths_of_a_replayed_build::{built_executable, scratch_root};` imports the built program and scratch
/// folder a replayed test archive resolves at run time.
/// Why:
/// The test runs the binary under test and keeps its fixture in the build directory,
/// never in the system temporary directory or this machine's real Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { builtExecutable, scratchRoot } from './paths-of-a-replayed-build/mod.ts';
/// ```
use crate::paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The name of Cargo's last-use database inside a fixture Cargo home.
const GLOBAL_CACHE_DATABASE_FILE_NAME: &str = ".global-cache";
/// The suffix of its rollback journal.
const SQLITE_JOURNAL_SUFFIX: &str = "-journal";
/// The name of Cargo's download lock.
const PACKAGE_CACHE_LOCK_FILE_NAME: &str = ".package-cache";
/// The variable that marks a process inside a Pi run's private Cargo namespace.
const PRIVATE_NAMESPACE_ACTIVE_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_NAMESPACE_ACTIVE";
/// The variable the subagent driver gives a Pi run to request its private Cargo namespace.
const PRIVATE_STATE_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_CARGO_STATE";
/// The prefix this package's test task reads for a test the host cannot run.
const NOT_RUN_PREFIX: &str = "cargo-shadow tests: not run [";
/// How long a child in these tests may run before the test kills its own child.
const CHILD_DEADLINE: Duration = Duration::from_secs(10);

/// One test world:
/// the shadow linked as `cargo`,
/// a stand-in real cargo that logs its arguments and the private-namespace marker,
/// a repository to run in,
/// and a disposable Cargo home.
struct World {
    /// The temporary folder removed when the test ends.
    _guard: tempfile::TempDir,
    /// The folder holding the `cargo` link to the built shadow.
    shadow_directory: PathBuf,
    /// The folder holding the stand-in real cargo.
    fake_directory: PathBuf,
    /// The crate folder the shadow runs in.
    crate_directory: PathBuf,
    /// The disposable Cargo home the shadow checks.
    cargo_home: PathBuf,
    /// The file where the stand-in cargo logs its arguments.
    cargo_log: PathBuf,
}

/// What:
/// `fn make_world() -> World` builds one disposable Cargo home and repository for a test.
/// Why:
/// No test may touch this machine's real Cargo home,
/// so every run gets a fresh `CARGO_HOME`,
/// `HOME`,
/// build directory and target directory under the scratch folder.
fn make_world() -> World {
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
    let shadow_directory: PathBuf = guard.path().join("shadow");
    let fake_directory: PathBuf = guard.path().join("fake");
    let repository: PathBuf = guard.path().join("repository");
    let crate_directory: PathBuf = repository.join("crate");
    let cargo_home: PathBuf = guard.path().join("cargo-home");
    let home_directory: PathBuf = guard.path().join("home");
    let build_directory: PathBuf = guard.path().join("cargo-build-dir");
    let target_directory: PathBuf = guard.path().join("cargo-target");
    for directory in [
        &shadow_directory,
        &fake_directory,
        &crate_directory,
        &cargo_home,
        &home_directory,
        &build_directory,
        &target_directory,
    ] {
        fs::create_dir_all(directory).expect("make a fixture directory");
    }
    symlink(built_executable(), shadow_directory.join("cargo")).expect("link the shadow as cargo");
    let fake_cargo: PathBuf = fake_directory.join("cargo");
    fs::write(
        &fake_cargo,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$FAKE_CARGO_LOG\"\nprintf 'MARKER=%s\\n' \"${{{PRIVATE_NAMESPACE_ACTIVE_VARIABLE}-unset}}\"\nif [ -e \"$CARGO_HOME/.cargo-shadow-global-cache-verified\" ]; then printf 'RECORD=yes\\n'; else printf 'RECORD=no\\n'; fi\nif [ -e \"$CARGO_HOME/.global-cache\" ]; then printf 'GLOBAL=yes\\n'; else printf 'GLOBAL=no\\n'; fi\nexit 0\n"
        ),
    )
    .expect("write the stand-in cargo");
    fs::set_permissions(&fake_cargo, fs::Permissions::from_mode(0o755))
        .expect("make the stand-in executable");
    fs::write(
        crate_directory.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n\n[workspace]\n",
    )
    .expect("write the fixture manifest");
    fs::write(crate_directory.join("Cargo.lock"), "version = 4\n")
        .expect("write the fixture lockfile");
    let cargo_log: PathBuf = guard.path().join("fake-cargo.log");
    return World {
        _guard: guard,
        shadow_directory,
        fake_directory,
        crate_directory,
        cargo_home,
        cargo_log,
    };
}

/// What:
/// `fn write_damaged_database(world: &World)` writes a file that is not a SQLite database and its empty journal.
/// Why:
/// SQLite reports `SQLITE_NOTADB` for this file,
/// and an empty journal is left in place by SQLite's read-only check so the shadow's deletion removes it.
fn write_damaged_database(world: &World) {
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    fs::write(&database_path, b"not a sqlite database ".repeat(100))
        .expect("write the damaged database");
    let mut journal_name = database_path.as_os_str().to_os_string();
    journal_name.push(SQLITE_JOURNAL_SUFFIX);
    fs::write(PathBuf::from(journal_name), b"").expect("write the empty journal");
}

/// What:
/// `fn write_healthy_database(world: &World)` writes a valid SQLite last-use database into the fixture Cargo home.
/// Why:
/// A clean check of a healthy database must leave the shared Cargo home's listing unchanged when the command enters
/// the private Cargo namespace.
fn write_healthy_database(world: &World) {
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let connection: rusqlite::Connection =
        rusqlite::Connection::open(&database_path).expect("open the healthy fixture database");
    connection
        .execute_batch(
            "PRAGMA journal_mode=DELETE;\nCREATE TABLE healthy_control (id INTEGER PRIMARY KEY, payload TEXT NOT NULL);\nINSERT INTO healthy_control (payload) VALUES ('healthy-row');",
        )
        .expect("seed the healthy fixture database");
}

/// What:
/// `fn shadow_command(world: &World) -> Command` builds a command that starts the shadow as `cargo`.
/// Why:
/// Every fixture run uses a disposable Cargo home,
/// home,
/// build directory and target directory and the stand-in real cargo,
/// so no run reaches this machine's real Cargo home or cargo.
fn shadow_command(world: &World) -> Command {
    let path: String = format!(
        "{}:{}:/usr/bin:/bin",
        world.shadow_directory.display(),
        world.fake_directory.display()
    );
    let mut command: Command = Command::new(world.shadow_directory.join("cargo"));
    command
        .args(["metadata", "--no-deps"])
        .current_dir(&world.crate_directory)
        .env("CARGO_HOME", &world.cargo_home)
        .env(
            "CARGO_BUILD_BUILD_DIR",
            world._guard.path().join("cargo-build-dir"),
        )
        .env("CARGO_TARGET_DIR", world._guard.path().join("cargo-target"))
        .env("HOME", world._guard.path().join("home"))
        .env("PATH", path)
        .env("FAKE_CARGO_LOG", &world.cargo_log)
        .env_remove(PRIVATE_STATE_VARIABLE)
        .env_remove(PRIVATE_NAMESPACE_ACTIVE_VARIABLE);
    return command;
}

/// What:
/// `fn require_user_namespace()` asks this host for a private user and mount namespace and panics with this package's
/// not-run line when it refuses.
/// Why:
/// The real-namespace test must fail as not run on a host without user namespaces rather than look like a defect.
fn require_user_namespace() {
    // What: the script inside the fresh namespace succeeds only where inside id 0 maps to another outside id.
    // Why: this account's own id 0, as root on the machine, maps 0 to 0 and a mount would be made on the machine (issue 7132).
    let checked = Command::new("unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "--",
            "/bin/sh",
            "-c",
            "read inside outside rest < /proc/self/uid_map && [ \"$outside\" != 0 ] || { echo \"the fresh user namespace maps inside id $inside to outside id $outside\"; exit 1; }",
        ])
        .output();
    if checked
        .as_ref()
        .is_ok_and(|output| {
            return output.status.success();
        })
    {
        return;
    }
    // What: what the probe said, as text, so the not-run line gives what the machine lacks.
    // Why: a host without user namespaces and a root account that maps 0 to 0 answer differently.
    let said: String = checked
        .map(|output| {
            return String::from_utf8_lossy(&output.stderr).trim().to_string();
        })
        .unwrap_or_default();
    let test: String = std::thread::current()
        .name()
        .map(str::to_string)
        .unwrap_or_else(|| {
            return String::from(
                "the_check_runs_before_the_private_namespace_and_deletes_the_shared_database",
            );
        });
    panic!(
        "{NOT_RUN_PREFIX}{test}]: this host lets no unprivileged user and mount namespace for the private Cargo test ({said})"
    );
}

#[test]
fn the_private_namespace_marker_keeps_the_check_off_the_database() {
    let world: World = make_world();
    write_damaged_database(&world);
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let before: Vec<u8> =
        fs::read(&database_path).expect("read the damaged database before the run");

    let output: Output = shadow_command(&world)
        .env(PRIVATE_NAMESPACE_ACTIVE_VARIABLE, "1")
        .output()
        .expect("start the shadow inside the private namespace");

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "{stderr}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("MARKER=1"),
        "the stand-in cargo did not run with the private-namespace marker: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(
        fs::read(&database_path).expect("read the database after the run"),
        before,
        "a process with the private-namespace marker read and changed the damaged database"
    );
    assert!(
        !stderr.contains("last-use") && !stderr.contains("global-cache"),
        "a process with the private-namespace marker printed a database check line: {stderr}"
    );
}

#[test]
fn the_check_runs_before_the_private_namespace_and_deletes_the_shared_database() {
    require_user_namespace();
    let world: World = make_world();
    write_damaged_database(&world);
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let damaged: Vec<u8> =
        fs::read(&database_path).expect("read the damaged database before the run");
    let mut journal_name = database_path.as_os_str().to_os_string();
    journal_name.push(SQLITE_JOURNAL_SUFFIX);
    let journal_path: PathBuf = PathBuf::from(journal_name);
    let state_folder: PathBuf = world._guard.path().join("private-cargo-state");

    let output: Output = shadow_command(&world)
        .env(PRIVATE_STATE_VARIABLE, &state_folder)
        .output()
        .expect("start the shadow in the private Cargo namespace");

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(output.status.success(), "{stderr}");
    assert!(
        stdout.contains("MARKER=1"),
        "the private namespace did not carry its marker to cargo: {stdout}"
    );
    let shared_now: Option<Vec<u8>> = fs::read(&database_path).ok();
    assert!(
        shared_now.as_deref() != Some(damaged.as_slice()),
        "the shared damaged database was not deleted before the namespace started: {stderr}"
    );
    assert!(
        !journal_path.exists(),
        "the shared damaged journal was not deleted before the namespace started: {stderr}"
    );
    assert_eq!(
        stderr.lines().count(),
        1,
        "deleting the damaged database did not print exactly one line: {stderr}"
    );
    assert!(
        stderr.contains("removed damaged Cargo last-use database"),
        "{stderr}"
    );
}

#[test]
fn the_private_namespace_skips_the_private_database_and_leaves_the_shared_home_unchanged() {
    require_user_namespace();
    let world: World = make_world();
    write_healthy_database(&world);
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let before: Vec<u8> =
        fs::read(&database_path).expect("read the healthy shared database before the run");
    let state_folder: PathBuf = world._guard.path().join("private-cargo-state");

    let output: Output = shadow_command(&world)
        .env(PRIVATE_STATE_VARIABLE, &state_folder)
        .output()
        .expect("start the shadow in the private Cargo namespace");

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(output.status.success(), "{stderr}");
    assert!(
        stdout.contains("MARKER=1"),
        "the private namespace did not carry its marker to cargo: {stdout}"
    );
    assert!(
        stdout.contains("RECORD=no"),
        "the private namespace checked its private database and wrote a record: {stdout}"
    );
    assert!(
        stdout.contains("GLOBAL=yes"),
        "the private namespace changed its private database: {stdout}"
    );
    assert_eq!(
        stderr, "",
        "a healthy shared database or the private namespace printed a line: {stderr}"
    );
    assert_eq!(
        fs::read(&database_path).expect("read the healthy shared database after the run"),
        before,
        "the namespaced run changed the shared database"
    );
    assert!(
        !world
            .cargo_home
            .join(".cargo-shadow-global-cache-verified")
            .exists(),
        "a namespaced command wrote the verified record into the shared Cargo home"
    );
    assert!(
        !database_path
            .with_file_name(".global-cache-journal")
            .exists(),
        "a namespaced command left a shared journal"
    );
}

#[test]
fn leaves_the_damaged_database_alone_and_prints_nothing_while_cargo_lock_is_held() {
    let world: World = make_world();
    write_damaged_database(&world);
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let mut journal_name = database_path.as_os_str().to_os_string();
    journal_name.push(SQLITE_JOURNAL_SUFFIX);
    let journal_path: PathBuf = PathBuf::from(journal_name);
    let lock_path: PathBuf = world.cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME);
    fs::write(&lock_path, b"").expect("write Cargo's package-cache lock file");
    let held: File = File::open(&lock_path).expect("open the lock file");
    flock(&held, FlockOperation::NonBlockingLockExclusive).expect("hold Cargo's lock");

    let output: Output = shadow_command(&world)
        .output()
        .expect("start the shadow while Cargo holds the package-cache lock");

    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "{stderr}");
    assert!(
        stdout.contains("MARKER="),
        "the stand-in cargo did not run: {stdout}"
    );
    assert_eq!(stderr, "", "a held Cargo lock printed a line: {stderr}");
    assert!(database_path.exists(), "the locked database was deleted");
    assert!(journal_path.exists(), "the locked journal was deleted");
    drop(held);
}

#[test]
fn writes_its_line_without_aborting_when_standard_error_is_closed() {
    let world: World = make_world();
    write_damaged_database(&world);
    let database_path: PathBuf = world.cargo_home.join(GLOBAL_CACHE_DATABASE_FILE_NAME);
    let mut command: Command = shadow_command(&world);
    command.stdout(Stdio::piped());
    let mut pipe_fds: [i32; 2] = [0; 2];
    // `libc::pipe` makes a pipe whose read end is closed before the child starts,
    // so the child's write to standard error fails with `EPIPE`.
    let piped: i32 = unsafe { libc::pipe(pipe_fds.as_mut_ptr()) };
    assert_eq!(piped, 0, "make the closed stderr pipe");
    let read_fd: i32 = pipe_fds[0];
    let write_fd: i32 = pipe_fds[1];
    let closed: i32 = unsafe { libc::close(read_fd) };
    assert_eq!(closed, 0, "close the read end of the stderr pipe");
    // `File::from_raw_fd` takes ownership of the write end, which `Stdio::from` gives to the child.
    let stderr_file: File = unsafe { File::from_raw_fd(write_fd) };
    command.stderr(Stdio::from(stderr_file));

    let mut child = command
        .spawn()
        .expect("start the shadow with closed stderr");
    let started: Instant = Instant::now();
    let status = loop {
        if let Some(found) = child.try_wait().expect("poll the shadow") {
            break found;
        }
        if started.elapsed() >= CHILD_DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the shadow did not end within {CHILD_DEADLINE:?}");
        }
        sleep(Duration::from_millis(10));
    };
    let mut stdout: String = String::new();
    if let Some(mut out) = child.stdout.take() {
        out.read_to_string(&mut stdout)
            .expect("read the shadow's stdout");
    }

    assert!(
        status.success(),
        "the shadow ended {status:?} when standard error was closed"
    );
    assert!(
        stdout.contains("MARKER="),
        "the stand-in cargo did not run: {stdout}"
    );
    assert!(
        !database_path.exists(),
        "the damaged database was not removed: {stdout}"
    );
}

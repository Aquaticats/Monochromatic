//! What:
//! Integration tests of the private Cargo namespace's interaction with the shared Cargo home.
//! Why:
//! SQLite writes the private `.global-cache` database's rollback journal beside the database path,
//! so a namespace that mounts only the database file leaves `.global-cache-journal` in the shared home,
//! where an outside Cargo or SQLite open can roll a private journal into the shared database.
//! The tests drive the built `cargo-shadow` as `cargo` with a disposable Cargo home,
//! widen the journal window with `strace`'s delayed `unlink`,
//! and check the shared home from outside the namespace,
//! including layouts where `registry` and `build` are real child mounts made inside the test's own private mount
//! namespace.

mod paths_of_a_replayed_build;

use std::ffi::{
    CString,
    OsString,
};
use std::fs::{
    self,
    File,
};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::os::unix::process::CommandExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

use cargo_shadow::private_build_home::{
    PRIVATE_STATE_VARIABLE,
    REEXECUTED_AS_CARGO_VARIABLE,
    REENTER_VARIABLE,
};
use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The global-cache database file and its SQLite rollback journal.
const GLOBAL_CACHE_FILE: &str = ".global-cache";
const JOURNAL_FILE: &str = ".global-cache-journal";
/// The private lock files the namespace has always kept away from the shared home.
const PACKAGE_CACHE_FILE: &str = ".package-cache";
const PACKAGE_CACHE_MUTATE_FILE: &str = ".package-cache-mutate";

/// How long a run may take;
/// an offline `cargo metadata` of a dependency-free workspace finishes at once,
/// and on a loaded host one run in this suite was measured at 7.6 seconds.
/// The sibling namespace control allows 120 seconds for the same reason:
/// this bound only ends a hang.
const RUN_BOUND: Duration = Duration::from_secs(120);
/// How long the parent sleeps between checks of the child and its trace.
const POLL: Duration = Duration::from_millis(5);
/// The injected delay on `unlink`,
/// measured long enough to poll for the event and short enough for the suite.
const JOURNAL_UNLINK_DELAY: &str = "2s";
/// The environment variable that marks the child half of a layout test inside its private mount namespace.
const NAMESPACE_CHILD_VARIABLE: &str = "CARGO_SHADOW_PRIVATE_NAMESPACE_TEST_CHILD";
/// The external bound around the re-executed layout test;
/// a test that never ends must not hold the suite.
const NAMESPACE_TIMEOUT_SECONDS: &str = "120";

/// The shared Cargo home layout a fixture presents to the namespace.
#[derive(Clone, Copy)]
enum Layout {
    /// A Cargo home with nothing mounted below it and no build folder.
    NothingMounted,
    /// A Cargo home with a plain `build` folder below it.
    PlainBuildFolder,
    /// A Cargo home with `registry` and `build` as bind mounts below it.
    MountedRegistryAndBuild,
}

/// One disposable workspace,
/// Cargo home,
/// shadow link and private state folder.
struct World {
    /// Keeps the disposable directory alive.
    _guard: tempfile::TempDir,
    /// The folder holding every other path below.
    root: PathBuf,
    /// The fixture workspace that has a `Cargo.lock`.
    workspace: PathBuf,
    /// The shared Cargo home the namespace must leave untouched.
    shared_home: PathBuf,
    /// The disposable Cargo target directory.
    target: PathBuf,
    /// The private Cargo state folder.
    state: PathBuf,
    /// The folder holding the symlink named `cargo` to the built shadow.
    shadow_directory: PathBuf,
    /// The backing folder for the `registry` child mount in the mounted layout.
    host_registry: PathBuf,
    /// The backing folder for the `build` child mount in the mounted layout.
    host_build: PathBuf,
    /// The scratch `CARGO_BUILD_BUILD_DIR` used by metadata runs.
    default_build_dir: PathBuf,
}

impl World {
    /// Makes the fixture with nothing mounted below its Cargo home.
    fn new() -> World {
        return World::with_layout(Layout::NothingMounted);
    }

    /// Makes the fixture,
    /// seeds one valid shared global-cache database and writes the files its layout needs.
    fn with_layout(layout: Layout) -> World {
        let guard: tempfile::TempDir =
            tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
        let root: PathBuf = guard.path().to_path_buf();
        let workspace: PathBuf = root.join("workspace");
        let shared_home: PathBuf = root.join("shared-cargo-home");
        let target: PathBuf = root.join("target");
        let state: PathBuf = root.join("private-state");
        let shadow_directory: PathBuf = root.join("shadow-bin");
        let host_registry: PathBuf = root.join("host-registry");
        let host_build: PathBuf = root.join("host-build");
        let default_build_dir: PathBuf = root.join("cargo-build");
        for directory in [
            &workspace.join("src"),
            &shared_home,
            &target,
            &state,
            &shadow_directory,
            &host_registry,
            &host_build,
            &default_build_dir,
        ] {
            fs::create_dir_all(directory).expect("make a fixture directory");
        }
        match layout {
            Layout::NothingMounted => {}
            Layout::PlainBuildFolder => {
                fs::create_dir_all(shared_home.join("build")).expect("make the plain build folder");
            }
            Layout::MountedRegistryAndBuild => {
                fs::create_dir_all(shared_home.join("registry"))
                    .expect("make the registry mount point");
                fs::create_dir_all(shared_home.join("build")).expect("make the build mount point");
                fs::write(host_registry.join("crate"), "registry-row")
                    .expect("write the host registry marker");
            }
        }
        symlink(built_executable(), shadow_directory.join("cargo"))
            .expect("link the built shadow as cargo");
        fs::write(
            root.join("rust-catalog.toml"),
            "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
        )
        .expect("write the catalog marker");
        fs::write(
            workspace.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .expect("write Cargo.toml");
        fs::write(workspace.join("src").join("lib.rs"), "pub fn fixture() {}\n")
            .expect("write the crate source");
        fs::write(
            workspace.join("Cargo.lock"),
            "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
        )
        .expect("write Cargo.lock");
        seed_shared_global_cache(&shared_home);
        return World {
            _guard: guard,
            root,
            workspace,
            shared_home,
            target,
            state,
            shadow_directory,
            host_registry,
            host_build,
            default_build_dir,
        };
    }

    /// The path of one log of one run,
    /// named by the run's label and the log's role.
    fn log_path(
        &self,
        label: &str,
        role: &str,
    ) -> PathBuf {
        return self.root.join(format!("{label}-{role}.log"));
    }

    /// A command that starts the built shadow as `cargo`,
    /// optionally under `strace` with the delayed `unlink`,
    /// in a process group of its own.
    fn command(
        &self,
        label: &str,
        arguments: &[&str],
        build_dir: &Path,
        traced: bool,
    ) -> Command {
        let trace: PathBuf = self.log_path(label, if traced { "trace" } else { "stderr" });
        let stdout: File = File::create(self.log_path(label, "stdout")).expect("make stdout log");
        let stderr: File = File::create(&trace).expect("make trace log");
        let mut command: Command = Command::new("strace");
        if traced {
            command.args([
                "-f",
                "-y",
                "-e",
                "trace=unlink,unlinkat",
                "-e",
                &format!("inject=unlink:delay_enter={JOURNAL_UNLINK_DELAY}"),
            ]);
        } else {
            command = Command::new(self.shadow_directory.join("cargo"));
        }
        if traced {
            command.arg(self.shadow_directory.join("cargo"));
        }
        command.args(arguments);
        command.current_dir(&self.workspace);
        command.env("CARGO_HOME", &self.shared_home);
        command.env("CARGO_TARGET_DIR", &self.target);
        command.env("CARGO_BUILD_BUILD_DIR", build_dir);
        command.env("CARGO_NET_OFFLINE", "true");
        command.env("RUSTUP_AUTO_INSTALL", "0");
        command.env(PRIVATE_STATE_VARIABLE, &self.state);
        command.env_remove(REEXECUTED_AS_CARGO_VARIABLE);
        command.env_remove(REENTER_VARIABLE);
        let mut path: OsString = OsString::from(&self.shadow_directory);
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        command.env("PATH", path);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr))
            .process_group(0);
        return command;
    }

    /// A traced `cargo metadata --offline` command and the path of its trace.
    fn traced_command(
        &self,
        label: &str,
    ) -> (Command, PathBuf) {
        let trace: PathBuf = self.log_path(label, "trace");
        let command: Command = self.command(
            label,
            &["metadata", "--offline", "--format-version", "1"],
            &self.default_build_dir,
            true,
        );
        return (command, trace);
    }
}

/// Writes a valid seeded `.global-cache` and the two empty package-cache files into the shared Cargo home.
fn seed_shared_global_cache(shared_home: &Path) {
    let database: PathBuf = shared_home.join(GLOBAL_CACHE_FILE);
    let output = Command::new("sqlite3")
        .arg(&database)
        .arg(concat!(
            "PRAGMA page_size=4096; ",
            "PRAGMA journal_mode=DELETE; ",
            "CREATE TABLE shared_control (id INTEGER PRIMARY KEY, payload TEXT NOT NULL); ",
            "INSERT INTO shared_control (payload) VALUES ('shared-row-one'), ('shared-row-two');",
        ))
        .output()
        .expect("sqlite3 seeds the shared global-cache database");
    assert!(
        output.status.success(),
        "sqlite3 could not seed {}: stdout {:?}, stderr {:?}",
        database.display(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    fs::write(shared_home.join(PACKAGE_CACHE_FILE), b"").expect("write the package-cache lock");
    fs::write(shared_home.join(PACKAGE_CACHE_MUTATE_FILE), b"")
        .expect("write the package-cache-mutate lock");
}

/// The entries of one folder,
/// sorted,
/// as text a failure can name.
fn entries(folder: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(folder)
        .expect("read the folder")
        .map(|entry| {
            return entry
                .expect("read one entry of the folder")
                .file_name()
                .to_string_lossy()
                .to_string();
        })
        .collect();
    found.sort();
    return found;
}

/// Whether a folder holds any regular file below it,
/// using a bounded work list rather than recursion.
fn folder_holds_regular_file(folder: &Path) -> bool {
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        let listing = match fs::read_dir(&current) {
            Ok(found) => found,
            Err(_) => continue,
        };
        for entry in listing {
            let path: PathBuf = match entry {
                Ok(found) => found.path(),
                Err(_) => continue,
            };
            let metadata = match fs::metadata(&path) {
                Ok(found) => found,
                Err(_) => continue,
            };
            if metadata.is_file() {
                return true;
            }
            if metadata.is_dir() {
                pending.push(path);
            }
        }
    }
    return false;
}

/// The result of an outside `PRAGMA quick_check` of one database.
struct QuickCheck {
    /// Whether sqlite3 ended successfully.
    success: bool,
    /// Standard output,
    /// trimmed.
    stdout: String,
    /// Standard error,
    /// trimmed.
    stderr: String,
}

/// Opens one database from outside with `sqlite3` and runs `PRAGMA quick_check`.
fn quick_check(database: &Path) -> QuickCheck {
    let output = Command::new("sqlite3")
        .arg(database)
        .arg("PRAGMA quick_check;")
        .output()
        .expect("sqlite3 runs the outside quick check");
    return QuickCheck {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    };
}

/// Asserts that an outside quick check answered `ok`.
fn assert_quick_check_ok(database: &Path) {
    let checked: QuickCheck = quick_check(database);
    assert!(
        checked.success && checked.stdout == "ok",
        "the outside PRAGMA quick_check of {} failed: status success {}, stdout {:?}, stderr {:?}",
        database.display(),
        checked.success,
        checked.stdout,
        checked.stderr,
    );
}

/// Whether this host has the programs the tests run;
/// `CARGO_SHADOW_ALLOW_SKIPS` turns a missing one into a printed skip.
fn programs_or_skip() -> bool {
    for name in ["strace", "sqlite3"] {
        let present: bool = Command::new(name)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| {
                return status.success();
            });
        if !present {
            assert!(
                std::env::var_os("CARGO_SHADOW_ALLOW_SKIPS").is_some(),
                "the namespaced Cargo tests need {name} on PATH, and this host does not have it; set CARGO_SHADOW_ALLOW_SKIPS=1 to skip"
            );
            eprintln!("skipped: {name} is not installed, so the namespaced Cargo tests cannot run");
            return false;
        }
    }
    return true;
}

/// Whether this process is the child half of a layout test inside its own user and mount namespace.
fn this_process_is_the_child(variable: &str) -> bool {
    if std::env::var_os(variable).is_none() {
        return false;
    }
    let text: String =
        fs::read_to_string("/proc/self/uid_map").expect("read this process's user-id mapping");
    let first: &str = text
        .lines()
        .next()
        .expect("a process has one user-id mapping line");
    let mut fields = first.split_whitespace();
    let inside: &str = fields
        .next()
        .expect("the mapping names the id inside the namespace");
    let outside: &str = fields
        .next()
        .expect("the mapping names the id outside the namespace");
    assert_eq!(
        inside, "0",
        "{variable} is set outside id 0 of a private user namespace: {first}"
    );
    assert_ne!(
        outside, "0",
        "{variable} is set where id 0 is the host's id 0, so this is not a private user namespace: {first}"
    );
    return true;
}

/// Runs the same test in a child inside `unshare --user --map-root-user --mount --propagation private`.
fn run_in_private_mount_namespace(
    variable: &str,
    why: &str,
) {
    let running: std::thread::Thread = std::thread::current();
    let test: String = match running.name() {
        Some(name) => name.to_string(),
        None => panic!("the runner named no thread for this layout test"),
    };
    let executable: PathBuf = std::env::current_exe().expect("this test binary's path");
    let output = Command::new("timeout")
        .arg(NAMESPACE_TIMEOUT_SECONDS)
        .arg("unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "--",
        ])
        .arg(&executable)
        .args([
            "--exact",
            test.as_str(),
            "--nocapture",
            "--test-threads=1",
        ])
        .env(variable, "1")
        .stdin(Stdio::null())
        .output()
        .expect("start the layout test inside a private user and mount namespace");
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "the layout test {test} failed inside a private user and mount namespace while checking {why} (status {:?}):\n{stdout}\n{stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains("test result: ok. 1 passed"),
        "the layout test {test} was started for {why}, and the child ran no single passing test:\n{stdout}\n{stderr}"
    );
    eprintln!("the layout test {test} ran inside a private user and mount namespace for {why}");
}

/// Makes one recursive bind mount inside the test's own user and mount namespace.
fn bind_mount(
    source: &Path,
    target: &Path,
) {
    let source_c: CString =
        CString::new(source.as_os_str().as_bytes()).expect("bind source path holds no NUL");
    let target_c: CString =
        CString::new(target.as_os_str().as_bytes()).expect("bind target path holds no NUL");
    // `unsafe { libc::mount(..) }` makes the bind mount this layout needs.
    let result: libc::c_int = unsafe {
        libc::mount(
            source_c.as_ptr(),
            target_c.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND | libc::MS_REC,
            std::ptr::null(),
        )
    };
    assert_eq!(
        result,
        0,
        "could not bind {} over {}: {}",
        source.display(),
        target.display(),
        std::io::Error::last_os_error()
    );
}

/// Waits until the trace log holds the delayed `unlink` of the journal,
/// then returns;
/// the kernel has not yet removed the journal at that moment.
fn wait_for_journal_unlink(
    trace: &Path,
    child: &mut Child,
) {
    let deadline: Instant = Instant::now() + RUN_BOUND;
    loop {
        let text: String = fs::read_to_string(trace).unwrap_or_default();
        let seen: bool = text.lines().any(|line| {
            return line.contains("unlink(") && line.contains(JOURNAL_FILE);
        });
        if seen {
            return;
        }
        if let Some(status) = child.try_wait().expect("poll the strace child") {
            let tail: String = tail_of(&text);
            panic!(
                "the namespaced Cargo ended before calling unlink on {JOURNAL_FILE} (status {status:?}):\n{tail}"
            );
        }
        if Instant::now() >= deadline {
            kill_process_group(child);
            panic!(
                "the namespaced Cargo did not reach unlink of {JOURNAL_FILE} within {RUN_BOUND:?}:\n{}",
                tail_of(&text)
            );
        }
        std::thread::sleep(POLL);
    }
}

/// The last lines of a trace,
/// for a failure message.
fn tail_of(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start: usize = lines.len().saturating_sub(20);
    return lines[start..].join("\n");
}

/// Waits for a started command to end within the bound,
/// killing its process group on a timeout.
fn wait_finished(
    child: &mut Child,
    what: &str,
) -> ExitStatus {
    let deadline: Instant = Instant::now() + RUN_BOUND;
    loop {
        if let Some(status) = child.try_wait().expect("poll the child") {
            return status;
        }
        if Instant::now() >= deadline {
            kill_process_group(child);
            panic!("{what} did not finish within {RUN_BOUND:?}");
        }
        std::thread::sleep(POLL);
    }
}

/// Kills the whole process group of a command started with `.process_group(0)` and reaps the child.
fn kill_process_group(child: &mut Child) {
    let group: u32 = child.id();
    let _ = Command::new("kill")
        .arg("-KILL")
        .arg(format!("-{group}"))
        .status();
    let _ = child.wait();
}

#[test]
fn a_namespaced_cargo_leaves_no_file_in_the_shared_cargo_home() {
    if !programs_or_skip() {
        return;
    }
    let world: World = World::new();
    let before: Vec<String> = entries(&world.shared_home);
    let (mut command, trace) = world.traced_command("leaves-no-file");
    let mut child: Child = command.spawn().expect("start strace and the shadow");
    wait_for_journal_unlink(&trace, &mut child);
    kill_process_group(&mut child);
    let after: Vec<String> = entries(&world.shared_home);
    assert_eq!(
        after,
        before,
        "a namespaced Cargo left a file in the shared Cargo home {}; before {before:?}, after {after:?}",
        world.shared_home.display(),
    );
    assert!(
        !world.shared_home.join(JOURNAL_FILE).exists(),
        "the shared Cargo home holds {} after a namespaced Cargo was killed during its journal window",
        world.shared_home.join(JOURNAL_FILE).display(),
    );
}

#[test]
fn an_outside_quick_check_of_the_shared_database_stays_ok_after_a_namespaced_cargo_runs_and_is_killed() {
    if !programs_or_skip() {
        return;
    }
    let normal: World = World::new();
    let normal_database: PathBuf = normal.shared_home.join(GLOBAL_CACHE_FILE);
    let normal_before: Vec<u8> =
        fs::read(&normal_database).expect("read the seeded shared database");
    let (mut normal_command, _normal_trace) = normal.traced_command("runs");
    let mut normal_child: Child = normal_command.spawn().expect("start the normal run");
    let normal_status: ExitStatus = wait_finished(&mut normal_child, "the normal namespaced Cargo");
    assert!(
        normal_status.success(),
        "the normal namespaced Cargo failed with {normal_status:?}; logs are in {}",
        normal.root.display(),
    );
    assert_quick_check_ok(&normal_database);
    let normal_after: Vec<u8> =
        fs::read(&normal_database).expect("read the shared database after the normal run");
    assert_eq!(
        normal_after,
        normal_before,
        "the outside check or the normal namespaced run changed the shared database {}",
        normal_database.display(),
    );

    let killed: World = World::new();
    let killed_database: PathBuf = killed.shared_home.join(GLOBAL_CACHE_FILE);
    let killed_before: Vec<u8> =
        fs::read(&killed_database).expect("read the seeded shared database");
    let (mut killed_command, killed_trace) = killed.traced_command("killed");
    let mut killed_child: Child = killed_command.spawn().expect("start the run to kill");
    wait_for_journal_unlink(&killed_trace, &mut killed_child);
    kill_process_group(&mut killed_child);
    assert_quick_check_ok(&killed_database);
    let killed_after: Vec<u8> =
        fs::read(&killed_database).expect("read the shared database after the kill");
    assert_eq!(
        killed_after,
        killed_before,
        "an outside quick check after a killed namespaced Cargo changed the shared database {}",
        killed_database.display(),
    );
}

#[test]
fn a_plain_build_folder_under_the_cargo_home_receives_build_output_and_keeps_the_journal_private() {
    if !programs_or_skip() {
        return;
    }
    let world: World = World::with_layout(Layout::PlainBuildFolder);
    let database: PathBuf = world.shared_home.join(GLOBAL_CACHE_FILE);
    let database_before: Vec<u8> = fs::read(&database).expect("read the seeded shared database");
    let before: Vec<String> = entries(&world.shared_home);
    let build_dir: PathBuf = world.shared_home.join("build").join("plain");
    let mut command: Command = world.command(
        "plain-build",
        &["build", "--offline"],
        &build_dir,
        false,
    );
    let mut child: Child = command.spawn().expect("start the plain-folder build");
    let status: ExitStatus = wait_finished(&mut child, "the plain-folder namespaced build");
    assert!(
        status.success(),
        "the namespaced build with a plain build folder failed with {status:?}; logs are in {}",
        world.root.display(),
    );
    assert!(
        folder_holds_regular_file(&world.shared_home.join("build")),
        "the plain shared build folder {} received no build output",
        world.shared_home.join("build").display(),
    );
    assert_eq!(
        entries(&world.shared_home),
        before,
        "the plain-folder build changed the shared Cargo home listing {}",
        world.shared_home.display(),
    );
    assert_quick_check_ok(&database);
    let database_after: Vec<u8> = fs::read(&database).expect("read the shared database after the build");
    assert_eq!(
        database_after, database_before,
        "the plain-folder namespaced build changed the shared database {}",
        database.display(),
    );
}

#[test]
fn a_mounted_registry_and_build_below_the_cargo_home_keep_build_output_shared_and_the_journal_private() {
    if !programs_or_skip() {
        return;
    }
    if this_process_is_the_child(NAMESPACE_CHILD_VARIABLE) {
        let world: World = World::with_layout(Layout::MountedRegistryAndBuild);
        bind_mount(&world.host_registry, &world.shared_home.join("registry"));
        bind_mount(&world.host_build, &world.shared_home.join("build"));
        let database: PathBuf = world.shared_home.join(GLOBAL_CACHE_FILE);
        let database_before: Vec<u8> =
            fs::read(&database).expect("read the seeded shared database");
        let before: Vec<String> = entries(&world.shared_home);
        let build_dir: PathBuf = world.shared_home.join("build").join("plain");
        let mut command: Command = world.command(
            "mounted-build",
            &["build", "--offline"],
            &build_dir,
            false,
        );
        let mut child: Child = command.spawn().expect("start the mounted-layout build");
        let status: ExitStatus = wait_finished(&mut child, "the mounted-layout namespaced build");
        assert!(
            status.success(),
            "the namespaced build with mounted registry and build failed with {status:?}; logs are in {}",
            world.root.display(),
        );
        assert!(
            folder_holds_regular_file(&world.host_build),
            "the mounted shared build folder {} received no build output",
            world.host_build.display(),
        );
        assert_eq!(
            entries(&world.host_registry),
            vec!["crate".to_string()],
            "the mounted shared registry changed",
        );
        assert_eq!(
            fs::read(world.host_registry.join("crate")).expect("read the host registry marker"),
            b"registry-row",
            "the mounted shared registry marker changed",
        );
        assert_eq!(
            entries(&world.shared_home),
            before,
            "the mounted-layout build changed the shared Cargo home listing {}",
            world.shared_home.display(),
        );
        assert_quick_check_ok(&database);
        let database_after: Vec<u8> =
            fs::read(&database).expect("read the shared database after the mounted build");
        assert_eq!(
            database_after, database_before,
            "the mounted-layout namespaced build changed the shared database {}",
            database.display(),
        );

        let (mut killed_command, killed_trace) = world.traced_command("mounted-killed");
        let mut killed_child: Child = killed_command.spawn().expect("start the mounted-layout kill run");
        wait_for_journal_unlink(&killed_trace, &mut killed_child);
        kill_process_group(&mut killed_child);
        assert_eq!(
            entries(&world.shared_home),
            before,
            "the killed mounted-layout run changed the shared Cargo home listing {}",
            world.shared_home.display(),
        );
        assert_quick_check_ok(&database);
        let database_after_kill: Vec<u8> =
            fs::read(&database).expect("read the shared database after the mounted-layout kill");
        assert_eq!(
            database_after_kill, database_before,
            "the killed mounted-layout run changed the shared database {}",
            database.display(),
        );
        return;
    }
    run_in_private_mount_namespace(
        NAMESPACE_CHILD_VARIABLE,
        "mounted registry and build below a disposable Cargo home",
    );
}

#[test]
fn a_state_folder_holding_an_overlay_option_delimiter_is_refused_with_a_clear_message() {
    if !programs_or_skip() {
        return;
    }
    let world: World = World::new();
    let bad_state: PathBuf = world.root.join("st:colon");
    let mut command: Command = world.command(
        "bad-state",
        &["metadata", "--offline", "--format-version", "1"],
        &world.default_build_dir,
        false,
    );
    command.env(PRIVATE_STATE_VARIABLE, &bad_state);
    let mut child: Child = command
        .spawn()
        .expect("run the shadow with a colon in its state folder");
    let status: ExitStatus = wait_finished(&mut child, "the colon-state-folder refusal");
    let stderr: String = fs::read_to_string(world.log_path("bad-state", "stderr"))
        .expect("read the shadow's standard error");
    assert!(
        !status.success(),
        "a state folder with a colon was accepted: {stderr}"
    );
    assert!(
        stderr.contains("private Cargo state folder")
            && stderr.contains("overlay mount option")
            && stderr.contains("`:`"),
        "the refusal does not name the state folder and the overlay delimiter: {stderr}"
    );
}

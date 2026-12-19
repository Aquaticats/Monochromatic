//! What:
//! Integration tests of the private Cargo namespace's interaction with the shared Cargo home.
//! Why:
//! SQLite writes the private `.global-cache` database's rollback journal beside the database path,
//! so a namespace that mounts only the database file leaves `.global-cache-journal` in the shared home,
//! where an outside Cargo or SQLite open can roll a private journal into the shared database.
//! The tests drive the built `cargo-shadow` as `cargo` with a disposable Cargo home,
//! widen the journal window with `strace`'s delayed `unlink`,
//! and check the shared home from outside the namespace.

mod paths_of_a_replayed_build;

use std::ffi::{
    OsString,
};
use std::fs::{
    self,
    File,
};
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
    /// The driver's private Cargo state folder.
    state: PathBuf,
    /// The folder holding the symlink named `cargo` to the built shadow.
    shadow_directory: PathBuf,
}

impl World {
    /// Makes the fixture,
    /// seeds one valid shared global-cache database and writes the baseline files.
    fn new() -> World {
        let guard: tempfile::TempDir =
            tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
        let root: PathBuf = guard.path().to_path_buf();
        let workspace: PathBuf = root.join("workspace");
        let shared_home: PathBuf = root.join("shared-cargo-home");
        let target: PathBuf = root.join("target");
        let state: PathBuf = root.join("private-state");
        let shadow_directory: PathBuf = root.join("shadow-bin");
        for directory in [
            &workspace.join("src"),
            &shared_home,
            &target,
            &state,
            &shadow_directory,
        ] {
            fs::create_dir_all(directory).expect("make a fixture directory");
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

    /// A command that starts the built shadow as `cargo` under `strace`,
    /// in a process group of its own,
    /// with the delayed `unlink` widening the journal window.
    fn traced_command(
        &self,
        label: &str,
    ) -> (Command, PathBuf) {
        let trace: PathBuf = self.log_path(label, "trace");
        let stdout: File = File::create(self.log_path(label, "stdout")).expect("make stdout log");
        let stderr: File = File::create(&trace).expect("make trace log");
        let mut command: Command = Command::new("strace");
        command.args([
            "-f",
            "-y",
            "-e",
            "trace=unlink,unlinkat",
            "-e",
            &format!("inject=unlink:delay_enter={JOURNAL_UNLINK_DELAY}"),
        ]);
        command.arg(self.shadow_directory.join("cargo"));
        command.args(["metadata", "--offline", "--format-version", "1"]);
        command.current_dir(&self.workspace);
        command.env("CARGO_HOME", &self.shared_home);
        command.env("CARGO_TARGET_DIR", &self.target);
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
        .expect("read the shared Cargo home")
        .map(|entry| {
            return entry
                .expect("read one entry of the shared Cargo home")
                .file_name()
                .to_string_lossy()
                .to_string();
        })
        .collect();
    found.sort();
    return found;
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
    let normal_before: Vec<u8> = fs::read(&normal_database).expect("read the seeded shared database");
    let (mut normal_command, _normal_trace) = normal.traced_command("runs");
    let mut normal_child: Child = normal_command.spawn().expect("start the normal run");
    let normal_status: ExitStatus = wait_finished(&mut normal_child, "the normal namespaced Cargo");
    assert!(
        normal_status.success(),
        "the normal namespaced Cargo failed with {normal_status:?}; logs are in {}",
        normal.root.display(),
    );
    assert_quick_check_ok(&normal_database);
    let normal_after: Vec<u8> = fs::read(&normal_database).expect("read the shared database after the normal run");
    assert_eq!(
        normal_after, normal_before,
        "the outside check or the normal namespaced run changed the shared database {}",
        normal_database.display(),
    );

    let killed: World = World::new();
    let killed_database: PathBuf = killed.shared_home.join(GLOBAL_CACHE_FILE);
    let killed_before: Vec<u8> = fs::read(&killed_database).expect("read the seeded shared database");
    let (mut killed_command, killed_trace) = killed.traced_command("killed");
    let mut killed_child: Child = killed_command.spawn().expect("start the run to kill");
    wait_for_journal_unlink(&killed_trace, &mut killed_child);
    kill_process_group(&mut killed_child);
    assert_quick_check_ok(&killed_database);
    let killed_after: Vec<u8> = fs::read(&killed_database).expect("read the shared database after the kill");
    assert_eq!(
        killed_after, killed_before,
        "an outside quick check after a killed namespaced Cargo changed the shared database {}",
        killed_database.display(),
    );
}

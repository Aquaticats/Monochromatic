//! What:
//!   Controls on the built program for the empty `index.lock` that stood in the main checkout
//!   without a PID file and without a living Git of that checkout on 2026-12-25 (issue 7289),
//!   each with a real commit service of the fixture.
//! Why:
//!   The repair sets a lock aside when no living Git of this very index started at or before it,
//!   and holds the commit behind a lock a living Git keeps.
//!   The controls ask what a person's `git commit` does through the real service,
//!   what `git merge`,
//!   `git add` and `git switch` do while that service runs,
//!   what happens to a held commit whose client is gone or whose living Git ends,
//!   that a living Git in a linked worktree keeps nothing,
//!   and that two services meeting one dead lock set it aside once and lose neither batch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! write('.git/index.lock', ''); await commit(); expect(lock).not.toExist(); expect(JOURNAL).toContain('removing the empty index lock');
//! ```

use super::commit::{
    COMMIT_BOUND_SECONDS,
    git_text,
    remove_settled,
};
use super::dead_index_lock::run_in_the_first_process_namespace;
use super::merge_isolation::diverged;
use super::service_commit::runtime_for;
use super::support::{
    bounded_for,
    hermetic,
    wrapper_first_path,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_log::{
    SERVICE_LOG_FILE,
    service_log,
};
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::QUEUED_DIRECTORY_VARIABLE;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    HELD_EXTENSION,
    directory_of,
};

use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WAITING_NOTICE_VARIABLE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::when_a_process_started::{
    ProcessStart,
    now_ms,
    resolve_process_start,
};
use std::ffi::OsStr;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for an event that a healthy run reaches at once.
const PATIENCE: Duration = Duration::from_secs(60);

/// The kernel's spelling of the computer's first process namespace.
const FIRST_PROCESS_NAMESPACE: &str = "pid:[4026531836]";

/// The kernel's spelling of the computer's first user namespace.
const FIRST_USER_NAMESPACE: &str = "user:[4026531837]";

/// The test-only switch that names the process table a service reads its namespaces from.
const PROCESS_TABLE_VARIABLE: &str = "CLI_GIT_TEST_ONLY_COMMAND_PROCESS_TABLE";

/// A fixture process table whose namespace links stand where `processes` and `users` say.
fn process_table_for(
    fixture: &Fixture,
    name: &str,
    processes: Option<&str>,
    users: Option<&str>,
) -> PathBuf {
    let table: PathBuf = fixture.root.join(format!("process-table-{name}"));
    let links: PathBuf = table.join("self").join("ns");
    std::fs::create_dir_all(links.as_path()).expect("the namespace folder of the fixture");
    for (file, target) in [("pid", processes), ("user", users)] {
        if let Some(path) = target {
            std::os::unix::fs::symlink(path, links.join(file)).expect("the namespace link");
        }
    }
    return table;
}

/// The bound of a wait for a commit the service must land without another command.
/// Above the service's own five-second look interval plus a landing,
/// so only a missing settlement reaches it.
const SETTLED_PATIENCE: Duration = Duration::from_secs(20);

/// The service's lock ceiling in the controls whose commit is held behind a living Git:
/// short,
/// so the held state is reached in seconds.
const LOCK_CEILING_MILLIS: &str = "1500";

/// How much older a dead lock stands than any process started after it in these controls:
/// above the look at living Gits' twenty-millisecond start resolution,
/// so a wrapper started for the request is never read as a Git that may have made the lock.
const LOCK_OLDER_THAN_A_NEW_PROCESS_MS: f64 = 100.0;

/// What:
///  Runs one wrapped command in `repo` against the service at `runtime`,
///  under the bound the wrapper's own command line states.
/// Why:
///  A control whose service was started with arguments of its own names its runtime directly
///  instead of letting the fixture start another service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// timeout 120 mono bin/git commit -m mine -- a.txt // env XDG_RUNTIME_DIR=runtime
/// ```
fn wrapped_on(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(fixture).as_os_str(),
        COMMIT_BOUND_SECONDS,
    );
    command.env("XDG_RUNTIME_DIR", runtime);
    command.env(WAITING_NOTICE_VARIABLE, COMMIT_BOUND_SECONDS);
    command.current_dir(repo).args(arguments);
    return command;
}

/// What:
///  A wrapped command with no outer `timeout`,
///  for a control that kills the client itself.
///  It runs in `repo` with `arguments` against the service at `runtime`.
/// Why:
///  `wrapped_on` puts `timeout` in front of the wrapper,
///  and a kill of the client must reach the wrapper itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(join(fixture.root, 'bin/git'), ['commit', '-m', 'mine'], { env: { XDG_RUNTIME_DIR: runtime } });
/// ```
fn wrapped_client(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = Command::new(fixture.root.join("bin/git"));
    hermetic(
        &mut command,
        fixture,
        wrapper_first_path(fixture).as_os_str(),
    );
    command.env("XDG_RUNTIME_DIR", runtime);
    command.env(WAITING_NOTICE_VARIABLE, COMMIT_BOUND_SECONDS);
    command.current_dir(repo).args(arguments);
    return command;
}

/// What:
///  Starts a real commit service of the fixture at a runtime directory of its own,
///  serving the fixture's `repo` worktree,
///  and waits until it answers a greeting.
/// Why:
///  The controls need the real service with the fixture's environment,
///  and some controls give it a short lock ceiling or the queue-marker switch.
///  The returned `FixtureService` ends it when it drops,
///  and the path is the `XDG_RUNTIME_DIR` a client reaches it at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = runtimeFor(name);
/// spawn(serviceCommand(), ['--journal', ..., '--path', socketFor(runtime, gitDir), ...extra]);
/// await serving(socket);
/// return [fixtureService(runtime), runtime];
/// ```
fn start_service(
    fixture: &Fixture,
    name: &str,
    extra_arguments: &[&str],
    environment: &[(&str, &str)],
) -> (FixtureService, PathBuf) {
    let runtime: PathBuf = runtime_for(name);
    let git_dir: PathBuf = fixture.root.join("repo/.git");
    let socket: PathBuf = socket_for(runtime.as_path(), git_dir.as_path());
    std::fs::create_dir_all(socket.parent().expect("the socket folder"))
        .expect("the socket folder is made");
    let log: std::fs::File = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(fixture.root.join(SERVICE_LOG_FILE))
        .expect("the fixture's service log");
    let mut command: Command = crate::support_fixture_service_start::service_command();
    command
        .args(["--journal"])
        .arg(fixture.root.join("journal"))
        .arg("--path")
        .arg(&socket)
        .args(extra_arguments)
        .env_clear()
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", fixture.root.join("bin").display()),
        )
        .env("HOME", fixture.root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("CLI_GIT_WAIT_NOTICE_SECONDS", "3600")
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            crate::support_fixture_service_start::journal_nobody_listens_at(),
        )
        .env("CLI_GIT_TEST_ONLY_FIXTURE_SERVICE_SEES_ITS_FIXTURE", "1")
        .env(
            PROCESS_TABLE_VARIABLE,
            process_table_for(
                fixture,
                format!("first-{name}").as_str(),
                Some(FIRST_PROCESS_NAMESPACE),
                Some(FIRST_USER_NAMESPACE),
            ),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log));
    for (variable, value) in environment {
        command.env(variable, value);
    }
    let child: Child = spawn_owned(&mut command).expect("the service starts");
    let service: FixtureService =
        crate::support_fixture_services_of_the_worktrees::start_fixture_service_in(runtime.clone());
    let key: PathBuf = std::fs::canonicalize(git_dir.as_path()).unwrap_or(git_dir);
    service
        .children
        .lock()
        .expect("the fixture service's children")
        .insert(key, child);
    let address: Bind = Bind::Path(socket.clone());
    let began: Instant = Instant::now();
    while !crate::support_fixture_service_readiness::service_is_serving(&address) {
        assert!(
            began.elapsed() < PATIENCE,
            "the fixture's service never answered at {}",
            socket.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    *fixture.service.lock().expect("the fixture's service lock") = Some(service.clone());
    return (service, runtime);
}

/// What:
///  Writes the empty lock the state of issue 7289 leaves in `repo/.git/index.lock`,
///  and answers its path and its inode.
/// Why:
///  Every control starts from that one empty lock,
///  and the set-aside file's name carries its inode so the control can prove that very file left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lock = join(repo, '.git/index.lock'); writeFileSync(lock, ''); return [lock, statSync(lock).ino];
/// ```
fn write_dead_lock(repo: &Path) -> (PathBuf, u64) {
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("the empty lock");
    let metadata: std::fs::Metadata =
        std::fs::symlink_metadata(&lock).expect("the lock's metadata");
    let inode: u64 = metadata.ino();
    let created_ms: f64 = (metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000) as f64;
    wait_for_event(
        "the lock stands older than any process a request starts after it",
        PATIENCE,
        &|| return now_ms() - created_ms > LOCK_OLDER_THAN_A_NEW_PROCESS_MS,
        &|| {
            return format!(
                "the lock was made at {created_ms} ms and now is {} ms",
                now_ms()
            );
        },
    );
    return (lock, inode);
}

/// How long the two services and the control are given to meet at their barrier.
const A_BARRIER_IS_MET_WITHIN: Duration = Duration::from_secs(30);

fn met_at_the_barrier(
    barrier: std::sync::Arc<std::sync::Barrier>
) -> Option<std::sync::BarrierWaitResult> {
    return finished_within_at(A_BARRIER_IS_MET_WITHIN, move || return barrier.wait());
}

/// What:
///  Every file the discarded store of `repo` holds,
///  one folder level below `discarded/`.
/// Why:
///  A removal sets the lock aside under a fresh timestamped folder there,
///  and the controls assert how many files were set aside and that the file is the judged lock's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(join(repo, '.git/monochromatic-git-policy-cli/discarded'), { recursive: true }).filter(isFile);
/// ```
fn set_aside_files(repo: &Path) -> Vec<PathBuf> {
    let root: PathBuf = repo.join(".git").join(SAVED_DIRECTORY);
    let mut files: Vec<PathBuf> = Vec::new();
    let Ok(stamps) = std::fs::read_dir(root.as_path()) else {
        return files;
    };
    for stamp in stamps.flatten() {
        let Ok(entries) = std::fs::read_dir(stamp.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.path().is_file() {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    return files;
}

/// Asserts that exactly one empty lock was set aside,
/// under the inode's name.
fn assert_one_set_aside(
    repo: &Path,
    inode: u64,
    label: &str,
) {
    let files: Vec<PathBuf> = set_aside_files(repo);
    assert_eq!(
        files.len(),
        1,
        "{label}: exactly one file is set aside: {files:?}"
    );
    let name: String = files[0]
        .file_name()
        .expect("the set-aside file's name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        name,
        format!("index.lock-inode-{inode}"),
        "{label}: the set-aside file is the judged lock"
    );
    assert_eq!(
        std::fs::read(&files[0]).expect("the set-aside file can be read"),
        Vec::<u8>::new(),
        "{label}: the set-aside lock is empty"
    );
}

/// Writes the cut half of the repository's real index as `index.lock`,
/// and answers its path,
/// inode and bytes.
fn write_cut_lock(repo: &Path) -> (PathBuf, u64, Vec<u8>) {
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, cut.as_slice()).expect("the cut lock");
    let metadata: std::fs::Metadata =
        std::fs::symlink_metadata(&lock).expect("the lock's metadata");
    let inode: u64 = metadata.ino();
    let created_ms: f64 = (metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000) as f64;
    wait_for_event(
        "the cut lock stands older than any process a request starts after it",
        PATIENCE,
        &|| return now_ms() - created_ms > LOCK_OLDER_THAN_A_NEW_PROCESS_MS,
        &|| {
            return format!(
                "the lock was made at {created_ms} ms and now is {} ms",
                now_ms()
            );
        },
    );
    return (lock, inode, cut);
}

/// The held-commit records of `repo`,
/// oldest batch first.
fn held_records(repo: &Path) -> Vec<PathBuf> {
    let folder: PathBuf = directory_of(repo.join(".git").as_path());
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .filter(|path| {
            return path.extension().and_then(OsStr::to_str) == Some(HELD_EXTENSION);
        })
        .collect();
    found.sort();
    return found;
}

/// What:
///  Waits until `condition` holds,
///  under `within`,
///  naming `what` and `evidence` when the bound passes.
/// Why:
///  No control waits a fixed time for an event the program reaches:
///  it waits for the event with a bound and says what the program held instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = Date.now(); while (!condition()) { if (Date.now() - began > within) throw new Error(`${what}\n${evidence()}`); await sleep(10); }
/// ```
fn wait_for_event(
    what: &str,
    within: Duration,
    condition: &dyn Fn() -> bool,
    evidence: &dyn Fn() -> String,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(
            began.elapsed() < within,
            "never happened within {within:?}: {what}\n{}",
            evidence()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///  A real Git reading its standard input whose working directory is `cwd`,
///  started before the lock and stopped so it is a living Git of that checkout.
/// Why:
///  The look at living Gits reads `/proc/<pid>/comm` and the working directory;
///  a copy of `sleep` named `git` was a living Git on GNU coreutils,
///  but uutils coreutils is one multicall program that reads its own name and refuses the name `git`,
///  so the stand-in is the real Git blocked on a pipe nobody closes and holding no descriptor on the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn('/usr/bin/git', ['hash-object', '--stdin'], { cwd, stdio: ['pipe', 'ignore', 'ignore'] }); await comm(child.pid) === 'git'; return child;
/// ```
struct StandInGit {
    /// The process,
    /// once it started;
    /// `Option` so `end` can hand it to the reap.
    child: Option<Child>,
}

/// Starts the stand-in Git of `cwd`,
/// waits until its command name is Git's,
/// and waits until it is older than a lock written now beyond the start-time resolution.
fn start_stand_in_git(
    _fixture: &Fixture,
    cwd: &Path,
) -> StandInGit {
    let child: Child = spawn_owned(
        Command::new(REAL_GIT)
            .args(["hash-object", "--stdin"])
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("the stand-in Git starts");
    let pid: u32 = child.id();
    wait_for_event(
        "the stand-in Git carries Git's command name",
        PATIENCE,
        &|| {
            return std::fs::read_to_string(format!("/proc/{pid}/comm"))
                .is_ok_and(|comm| return comm.trim() == "git");
        },
        &|| {
            return format!(
                "comm: {:?}",
                std::fs::read_to_string(format!("/proc/{pid}/comm"))
            );
        },
    );
    wait_for_event(
        "the stand-in Git is older than a lock written now beyond the start-time resolution",
        PATIENCE,
        &|| {
            return match resolve_process_start(i64::from(pid)) {
                ProcessStart::Running {
                    started_at_ms,
                    resolution_ms,
                } => now_ms() - started_at_ms > (resolution_ms as f64) + 5.0,
                ProcessStart::Missing | ProcessStart::Unknown(_) => false,
            };
        },
        &|| return format!("start: {:?}", resolve_process_start(i64::from(pid))),
    );
    return StandInGit {
        child: Some(child),
    };
}

impl StandInGit {
    /// Stops the stand-in without ending it,
    /// as a debugger or a stopped Git leaves it alive.
    fn stop(&self) {
        let Some(child) = self.child.as_ref() else {
            return;
        };
        // SAFETY: the signal goes to a child this control started, named by its returned process number.
        let _stopped = unsafe { libc::kill(child.id() as i32, libc::SIGSTOP) };
    }

    /// Ends the stand-in and reaps it within the control's bound.
    fn end(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _killed = child.kill();
        let _waited = wait_within(child, PATIENCE).expect("the stand-in Git ends within the bound");
    }
}

impl Drop for StandInGit {
    fn drop(&mut self) {
        self.end();
    }
}

/// The number of parents `HEAD` has;
/// two is a merge commit that landed.
fn parents_of_head(
    fixture: &Fixture,
    repo: &Path,
) -> usize {
    return git_text(fixture, repo, &["rev-list", "--parents", "-n", "1", "HEAD"])
        .split_whitespace()
        .count()
        - 1;
}

/// The standard error of an observed command as text.
fn said_by(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// Asserts that a wrapped command told the person and the journal that the lock was removed,
/// and that the judged lock was set aside once.
fn assert_removed_and_told(
    fixture: &Fixture,
    repo: &Path,
    observed: &Observed,
    lock: &Path,
    inode: u64,
    label: &str,
) {
    let said: String = said_by(observed);
    assert_eq!(observed.code, Some(0), "{label}: {said}");
    assert!(!lock.exists(), "{label}: the lock is gone: {said}");
    assert_one_set_aside(repo, inode, label);
    assert!(
        said.contains("removed the empty index lock"),
        "{label}: the person is told: {said}"
    );
    let journal: String = format!("removing the empty index lock {}", lock.display());
    assert!(
        service_log(fixture.root.as_path()).contains(journal.as_str())
            || said.contains(journal.as_str()),
        "{label}: the journal names the removed lock: service log: {}\nstderr: {said}",
        service_log(fixture.root.as_path())
    );
}

/// What:
///  A `git commit` that meets the empty lock of 2026-12-25 through the real service lands,
///  leaves the lock gone and the lock set aside once,
///  and the journal names it.
/// Why:
///  This is the state of issue 7289 met by the command that took the incident's lock away first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/index.lock', ''); const c = await commit('mine'); expect(c.code).toBe(0); expect(lock).not.toExist(); expect(discarded()).toEqual([indexLock]);
/// ```
#[test]
fn a_commit_meeting_a_dead_lock_lands_and_the_journal_names_the_set_aside_lock() {
    let fixture: Fixture = fixture("dead-lock-service-commit");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    let (service, runtime): (FixtureService, PathBuf) =
        start_service(&fixture, "dead-lock-service-commit", &[], &[]);
    let observed: Observed = observe(
        &mut wrapped_on(
            &fixture,
            repo.as_path(),
            runtime.as_path(),
            &["commit", "--message", "mine", "--", "a.txt"],
        ),
        b"",
    );
    assert_removed_and_told(
        &fixture,
        repo.as_path(),
        &observed,
        lock.as_path(),
        inode,
        "commit",
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "mine",
        "the commit landed: {}",
        said_by(&observed)
    );
    wait_for_event(
        "the service journal names the removed lock",
        PATIENCE,
        &|| {
            return service_log(fixture.root.as_path())
                .contains(format!("removing the empty index lock {}", lock.display()).as_str());
        },
        &|| return service_log(fixture.root.as_path()),
    );
    assert!(
        service_log(fixture.root.as_path()).contains("no live Git process started at or before it"),
        "the journal states the proof of disuse: {}",
        service_log(fixture.root.as_path())
    );
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// A `git commit` that meets a cut index lock through the real service lands,
/// sets the cut lock aside once with its own bytes,
/// and the journal names it as not a whole index.
#[test]
fn a_commit_meeting_a_dead_cut_lock_lands_and_keeps_the_cut_bytes_aside() {
    let fixture: Fixture = fixture("dead-cut-lock-service-commit");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let (lock, inode, cut): (PathBuf, u64, Vec<u8>) = write_cut_lock(repo.as_path());
    let (service, runtime): (FixtureService, PathBuf) =
        start_service(&fixture, "dead-cut-lock-service-commit", &[], &[]);
    let observed: Observed = observe(
        &mut wrapped_on(
            &fixture,
            repo.as_path(),
            runtime.as_path(),
            &["commit", "--message", "mine", "--", "a.txt"],
        ),
        b"",
    );
    let said: String = said_by(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(!lock.exists(), "the cut lock is gone: {said}");
    assert!(
        said.contains("removed the index lock") && said.contains("not a whole index"),
        "the person is told: {said}"
    );
    let files: Vec<PathBuf> = set_aside_files(repo.as_path());
    assert_eq!(files.len(), 1, "exactly one file is set aside: {files:?}");
    assert_eq!(
        files[0].file_name().expect("the set-aside name"),
        format!("index.lock-inode-{inode}").as_str()
    );
    assert_eq!(
        std::fs::read(&files[0]).expect("the set-aside cut bytes"),
        cut,
        "the cut bytes are kept in the set-aside file"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "mine",
        "the commit landed: {said}"
    );
    wait_for_event(
        "the service journal names the removed cut lock",
        PATIENCE,
        &|| {
            return service_log(fixture.root.as_path()).contains(
                format!(
                    "removing the index lock {} whose content is not a whole index",
                    lock.display()
                )
                .as_str(),
            );
        },
        &|| return service_log(fixture.root.as_path()),
    );
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// A commit service that cannot see every process keeps a cut index lock,
/// the person is told why it stays and what to do,
/// and the branch does not move.
#[test]
fn a_service_that_cannot_see_every_process_keeps_a_cut_lock_and_tells_the_person() {
    let fixture: Fixture = fixture("dead-cut-lock-service-unseen-commit");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let (lock, _inode, cut): (PathBuf, u64, Vec<u8>) = write_cut_lock(repo.as_path());
    let table: PathBuf = process_table_for(
        &fixture,
        "unseen-commit",
        Some("pid:[4026532000]"),
        Some(FIRST_USER_NAMESPACE),
    );
    let table_text: String = table.to_string_lossy().into_owned();
    let (service, runtime): (FixtureService, PathBuf) = start_service(
        &fixture,
        "dead-cut-lock-service-unseen-commit",
        &["--lock-ceiling-millis", LOCK_CEILING_MILLIS],
        &[(PROCESS_TABLE_VARIABLE, table_text.as_str())],
    );
    let observed: Observed = observe(
        &mut wrapped_on(
            &fixture,
            repo.as_path(),
            runtime.as_path(),
            &["commit", "--message", "mine", "--", "a.txt"],
        ),
        b"",
    );
    let said: String = said_by(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    for part in [
        "kept the index lock",
        "not a whole index",
        "cannot see every process",
        "remove it by hand",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert_eq!(
        std::fs::read(&lock).expect("the cut lock stays"),
        cut,
        "the cut bytes are not moved or removed"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "base",
        "the branch has not moved while the lock stands: {said}"
    );
    wait_for_event(
        "the service settlement names the kept lock in its journal",
        SETTLED_PATIENCE,
        &|| {
            let log: String = service_log(fixture.root.as_path());
            return log.contains("kept the index lock") && log.contains("cannot see every process");
        },
        &|| return service_log(fixture.root.as_path()),
    );
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// A commit service outside the first namespaces still removes an empty index lock on the proof of release 0.6.1-alpha.149.
#[test]
fn a_service_outside_the_first_namespaces_still_removes_an_empty_lock() {
    let fixture: Fixture = fixture("dead-empty-lock-service-unseen");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    let table: PathBuf = process_table_for(
        &fixture,
        "unseen-empty",
        Some("pid:[4026532000]"),
        Some(FIRST_USER_NAMESPACE),
    );
    let table_text: String = table.to_string_lossy().into_owned();
    let (service, runtime): (FixtureService, PathBuf) = start_service(
        &fixture,
        "dead-empty-lock-service-unseen",
        &[],
        &[(PROCESS_TABLE_VARIABLE, table_text.as_str())],
    );
    let observed: Observed = observe(
        &mut wrapped_on(
            &fixture,
            repo.as_path(),
            runtime.as_path(),
            &["commit", "--message", "mine", "--", "a.txt"],
        ),
        b"",
    );
    let said: String = said_by(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(!lock.exists(), "the empty lock is gone: {said}");
    assert_one_set_aside(
        repo.as_path(),
        inode,
        "empty lock outside the first namespaces",
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "mine",
        "the commit landed: {said}"
    );
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// A `git merge` that meets the empty lock while the real service runs removes the lock and lands.
#[test]
fn a_merge_meeting_a_dead_lock_lands_while_the_service_runs() {
    let fixture: Fixture = fixture("dead-lock-service-merge");
    let repo: PathBuf = diverged(&fixture, "repo");
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    let (service, _runtime): (FixtureService, PathBuf) =
        start_service(&fixture, "dead-lock-service-merge", &[], &[]);
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    let observed: Observed = run_in_the_first_process_namespace(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "feature"],
    );
    assert_removed_and_told(
        &fixture,
        repo.as_path(),
        &observed,
        lock.as_path(),
        inode,
        "merge",
    );
    assert_eq!(
        parents_of_head(&fixture, repo.as_path()),
        2,
        "the merge landed: {}",
        said_by(&observed)
    );
    remove_settled(&fixture);
}

/// A `git add` that meets the empty lock while the real service runs removes the lock and stages.
#[test]
fn an_add_meeting_a_dead_lock_stages_while_the_service_runs() {
    let fixture: Fixture = fixture("dead-lock-service-add");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("base.txt"), "base\n").expect("base.txt");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("added.txt"), "added\n").expect("added.txt");
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    let (service, _runtime): (FixtureService, PathBuf) =
        start_service(&fixture, "dead-lock-service-add", &[], &[]);
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    let observed: Observed =
        run_in_the_first_process_namespace(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
    assert_removed_and_told(
        &fixture,
        repo.as_path(),
        &observed,
        lock.as_path(),
        inode,
        "add",
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-only"]
        ),
        "added.txt\n",
        "the add staged its path: {}",
        said_by(&observed)
    );
    remove_settled(&fixture);
}

/// A `git switch` that meets the empty lock while the real service runs removes the lock and switches.
#[test]
fn a_switch_meeting_a_dead_lock_switches_while_the_service_runs() {
    let fixture: Fixture = fixture("dead-lock-service-switch");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("base.txt"), "base\n").expect("base.txt");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "other"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    let (service, _runtime): (FixtureService, PathBuf) =
        start_service(&fixture, "dead-lock-service-switch", &[], &[]);
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    let observed: Observed =
        run_in_the_first_process_namespace(&fixture, repo.as_path(), &["switch", "other"]);
    assert_removed_and_told(
        &fixture,
        repo.as_path(),
        &observed,
        lock.as_path(),
        inode,
        "switch",
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-parse", "--abbrev-ref", "HEAD"]
        )
        .trim(),
        "other",
        "the switch landed: {}",
        said_by(&observed)
    );
    remove_settled(&fixture);
}

/// What:
///  A client stopped and then killed after its request was taken by the service,
///  whose commit the living Git of this checkout holds behind the lock:
///  the held commit still lands by itself when that Git ends.
/// Why:
///  Nobody waits for the commit and no later command is run,
///  so a held commit that only a later command settles is lost to a killed session.
///  The client is stopped while the service decides,
///  so its connection stays open until the commit is held,
///  and it is killed once the held record is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startHolder(); spawnClient(); await queued(); stopClient(); await heldRecord(); killClient(); await holderEnd(); await commitOnBranch();
/// ```
#[test]
fn a_held_commit_whose_client_is_gone_lands_by_itself() {
    let fixture: Fixture = fixture("dead-lock-service-client-gone");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let queued: PathBuf = fixture.root.join("queued");
    std::fs::create_dir(queued.as_path()).expect("the queued folder");
    let queued_text: String = queued.to_string_lossy().into_owned();
    let (service, runtime): (FixtureService, PathBuf) = start_service(
        &fixture,
        "dead-lock-service-client-gone",
        &["--lock-ceiling-millis", LOCK_CEILING_MILLIS],
        &[(QUEUED_DIRECTORY_VARIABLE, queued_text.as_str())],
    );
    let mut stand_in: StandInGit = start_stand_in_git(&fixture, repo.as_path());
    let (lock, _inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    stand_in.stop();
    let mut client: Child = spawn_owned(&mut wrapped_client(
        &fixture,
        repo.as_path(),
        runtime.as_path(),
        &["commit", "--message", "mine", "--", "a.txt"],
    ))
    .expect("the commit client starts");
    wait_for_event(
        "the service took the request into its queue",
        PATIENCE,
        &|| {
            return std::fs::read_dir(queued.as_path())
                .map(|mut entries| return entries.next().is_some())
                .unwrap_or(false);
        },
        &|| return service_log(fixture.root.as_path()),
    );
    // SAFETY: the signal goes to a child this control started, named by its returned process number.
    let _stopped = unsafe { libc::kill(client.id() as i32, libc::SIGSTOP) };
    wait_for_event(
        "the client process is stopped after its request was taken",
        PATIENCE,
        &|| {
            return std::fs::read_to_string(format!("/proc/{}/stat", client.id()))
                .is_ok_and(|stat| return stat.contains(") T "));
        },
        &|| return service_log(fixture.root.as_path()),
    );
    wait_for_event(
        "the service holds the commit while the living Git keeps the lock",
        SETTLED_PATIENCE,
        &|| return !held_records(repo.as_path()).is_empty(),
        &|| {
            return format!(
                "held records: {:?}; lock exists: {}; service log: {}",
                held_records(repo.as_path()),
                lock.exists(),
                service_log(fixture.root.as_path())
            );
        },
    );
    let _killed = client.kill();
    let _waited = wait_within(client, PATIENCE).expect("the killed client is reaped");
    assert!(
        lock.exists(),
        "the living Git of this checkout keeps the lock: {}",
        service_log(fixture.root.as_path())
    );
    stand_in.end();
    wait_for_event(
        "the held commit lands by itself once the living Git ended",
        SETTLED_PATIENCE,
        &|| {
            return git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim()
                == "mine";
        },
        &|| {
            return format!(
                "held records: {:?}; lock exists: {}; service log: {}",
                held_records(repo.as_path()),
                lock.exists(),
                service_log(fixture.root.as_path())
            );
        },
    );
    wait_for_event(
        "the lock is gone and the index is clean once the commit settled",
        SETTLED_PATIENCE,
        &|| {
            return !lock.exists()
                && git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]).is_empty();
        },
        &|| {
            return format!(
                "lock exists: {}; status: {:?}; service log: {}",
                lock.exists(),
                git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
                service_log(fixture.root.as_path())
            );
        },
    );
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// What:
///  A living Git of this checkout,
///  older than the lock and stopped,
///  keeps the lock:
///  the commit is held,
///  and when that Git ends the commit lands without another command.
/// Why:
///  The repair's rule is that a lock a living Git of this very index may use stays until that Git ends;
///  the commit made behind it is kept and must land by itself,
///  with no command of a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = standInGit(repo, { stopped: true }); writeLock(); const c = await commit('mine'); expect(c.stderr).toContain('is held'); expect(lock).toExist(); endHolder(); await commitOnBranch('mine');
/// ```
#[test]
fn a_living_git_of_this_checkout_holds_the_commit_and_then_it_lands_by_itself() {
    let fixture: Fixture = fixture("dead-lock-service-living-git");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (service, runtime): (FixtureService, PathBuf) = start_service(
        &fixture,
        "dead-lock-service-living-git",
        &["--lock-ceiling-millis", LOCK_CEILING_MILLIS],
        &[],
    );
    let mut stand_in: StandInGit = start_stand_in_git(&fixture, repo.as_path());
    let (lock, _inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    stand_in.stop();
    let observed: Observed = observe(
        &mut wrapped_on(
            &fixture,
            repo.as_path(),
            runtime.as_path(),
            &["commit", "--message", "mine", "--", "a.txt"],
        ),
        b"",
    );
    let said: String = said_by(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(
        said.contains("is held") && said.contains("has not moved yet"),
        "the commit is held behind the living Git's lock: {said}"
    );
    assert!(
        lock.exists(),
        "the living Git keeps the lock: {}",
        service_log(fixture.root.as_path())
    );
    assert_eq!(
        held_records(repo.as_path()).len(),
        1,
        "one held commit record is published: {}",
        service_log(fixture.root.as_path())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        head_before,
        "the branch has not moved while the living Git keeps the lock"
    );
    stand_in.end();
    wait_for_event(
        "the held commit lands by itself once the living Git ended",
        SETTLED_PATIENCE,
        &|| {
            return git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim()
                == "mine";
        },
        &|| {
            return format!(
                "held records: {:?}; lock exists: {}; service log: {}",
                held_records(repo.as_path()),
                lock.exists(),
                service_log(fixture.root.as_path())
            );
        },
    );
    wait_for_event(
        "the lock is gone and the index is clean once the commit settled",
        SETTLED_PATIENCE,
        &|| {
            return !lock.exists()
                && git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]).is_empty();
        },
        &|| {
            return format!(
                "lock exists: {}; status: {:?}; service log: {}",
                lock.exists(),
                git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
                service_log(fixture.root.as_path())
            );
        },
    );
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// What:
///  A living Git whose working directory is a linked worktree below the main checkout
///  keeps nothing of the main checkout's lock:
///  the commit lands,
///  the lock is gone,
///  set aside once and named by the journal.
/// Why:
///  A Git of a linked worktree uses that worktree's own index and Git directory,
///  which differs from the main checkout's `.git`,
///  so it is no possible writer of the main lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeAdd(linked); const holder = standInGit(linked, { stopped: true }); writeLock(main); const c = await commit('mine'); expect(lock).not.toExist();
/// ```
#[test]
fn a_living_git_of_a_linked_worktree_keeps_nothing_and_the_main_lock_goes() {
    let fixture: Fixture = fixture("dead-lock-service-linked-worktree");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), "mine\n").expect("a.txt");
    let linked: PathBuf = repo.join(".claude/worktrees/linked");
    std::fs::create_dir_all(linked.parent().expect("the worktrees folder"))
        .expect("the worktrees folder");
    let linked_text: String = linked.to_string_lossy().into_owned();
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            "linked-branch",
        ],
    );
    let (service, runtime): (FixtureService, PathBuf) =
        start_service(&fixture, "dead-lock-service-linked-worktree", &[], &[]);
    let mut stand_in: StandInGit = start_stand_in_git(&fixture, linked.as_path());
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    stand_in.stop();
    let observed: Observed = observe(
        &mut wrapped_on(
            &fixture,
            repo.as_path(),
            runtime.as_path(),
            &["commit", "--message", "mine", "--", "a.txt"],
        ),
        b"",
    );
    assert_removed_and_told(
        &fixture,
        repo.as_path(),
        &observed,
        lock.as_path(),
        inode,
        "linked worktree",
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "mine",
        "the commit landed: {}",
        said_by(&observed)
    );
    wait_for_event(
        "the service journal names the removed lock",
        PATIENCE,
        &|| {
            return service_log(fixture.root.as_path())
                .contains(format!("removing the empty index lock {}", lock.display()).as_str());
        },
        &|| return service_log(fixture.root.as_path()),
    );
    stand_in.end();
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

/// What:
///  Two services of the same repository meeting one dead lock at once:
///  one removes it,
///  both batches land,
///  nothing is lost and nothing is set aside twice.
/// Why:
///  A lock must be set aside once whatever number of services reach it together,
///  and neither service may lose the commit the other's landing moved the branch under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const a = service('a'); const b = service('b'); writeLock(); await all([commitOn(a, 'first'), commitOn(b, 'second')]); expect(subjects()).toEqual(['second','first','base']); expect(discarded()).toHaveLength(1);
/// ```
#[test]
fn two_services_meeting_one_dead_lock_land_both_batches_and_set_it_aside_once() {
    let fixture: Fixture = fixture("dead-lock-two-services");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base a\n").expect("a.txt");
    std::fs::write(repo.join("b.txt"), "base b\n").expect("b.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let subjects_before: usize = git_text(&fixture, repo.as_path(), &["log", "--format=%s"])
        .lines()
        .count();
    std::fs::write(repo.join("a.txt"), "mine one\n").expect("a.txt");
    std::fs::write(repo.join("b.txt"), "mine two\n").expect("b.txt");
    let (lock, inode): (PathBuf, u64) = write_dead_lock(repo.as_path());
    let (service_one, runtime_one): (FixtureService, PathBuf) = start_service(
        &fixture,
        "dead-lock-two-services-one",
        &["--lock-ceiling-millis", LOCK_CEILING_MILLIS],
        &[],
    );
    let (service_two, runtime_two): (FixtureService, PathBuf) = start_service(
        &fixture,
        "dead-lock-two-services-two",
        &["--lock-ceiling-millis", LOCK_CEILING_MILLIS],
        &[],
    );
    let barrier: std::sync::Arc<std::sync::Barrier> =
        std::sync::Arc::new(std::sync::Barrier::new(3));
    let results: Vec<Observed> = std::thread::scope(|scope| {
        let first = scope.spawn(|| {
            assert!(
                met_at_the_barrier(std::sync::Arc::clone(&barrier)).is_some(),
                "the first caller met the barrier within {A_BARRIER_IS_MET_WITHIN:?}"
            );
            return observe(
                &mut wrapped_on(
                    &fixture,
                    repo.as_path(),
                    runtime_one.as_path(),
                    &["commit", "--message", "first", "--", "a.txt"],
                ),
                b"",
            );
        });
        let second = scope.spawn(|| {
            assert!(
                met_at_the_barrier(std::sync::Arc::clone(&barrier)).is_some(),
                "the second caller met the barrier within {A_BARRIER_IS_MET_WITHIN:?}"
            );
            return observe(
                &mut wrapped_on(
                    &fixture,
                    repo.as_path(),
                    runtime_two.as_path(),
                    &["commit", "--message", "second", "--", "b.txt"],
                ),
                b"",
            );
        });
        assert!(
            met_at_the_barrier(std::sync::Arc::clone(&barrier)).is_some(),
            "the control met the barrier within {A_BARRIER_IS_MET_WITHIN:?}"
        );
        return vec![
            first.join().expect("the first commit"),
            second.join().expect("the second commit"),
        ];
    });
    for observed in &results {
        let said: String = said_by(observed);
        assert_eq!(observed.code, Some(0), "both commits land: {said}");
    }
    assert!(!lock.exists(), "the dead lock is gone");
    assert_one_set_aside(repo.as_path(), inode, "two services");
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s"]);
    let lines: Vec<&str> = subjects.lines().collect();
    assert_eq!(
        lines.len(),
        subjects_before + 2,
        "both commits landed on the base: {subjects}"
    );
    assert!(
        lines.contains(&"first") && lines.contains(&"second"),
        "nothing is lost: {subjects}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "mine one\n",
        "the first batch's file is on the branch"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:b.txt"]),
        "mine two\n",
        "the second batch's file is on the branch"
    );
    drop(service_one);
    drop(service_two);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    remove_settled(&fixture);
}

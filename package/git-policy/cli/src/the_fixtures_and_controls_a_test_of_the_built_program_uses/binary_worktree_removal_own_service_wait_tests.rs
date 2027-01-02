//! What:
//!  What a typed `git worktree remove` through the built executable does when the wrapper's own
//!  commit service is relinking the worktree just added and a child of the service works there.
//! Why:
//!  An add hands the relink to the commit service and returns,
//!  so a removal typed right after it meets the service's own child working in the worktree.
//!  The removal waits a bounded moment for the relink to end and goes on,
//!  refuses after that bound with the service's job named,
//!  and still refuses at once for a foreign program,
//!  naming only that program.

use crate::support::{
    hermetic,
    put_bound,
    wrapper_first_path,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
/// What:
///  `give_repository_a_chromapm_plan` commits the plan file a chromapm folder holds,
///  so the add queues the new worktree's install.
/// Why:
///  A folder without `chromapm.plan.jsonc` queues nothing and the add's relink never starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveRepositoryAChromapmPlan } from './binary_package_repair_tests';
/// ```
use super::package_repair::give_repository_a_chromapm_plan;
use crate::support_observation::{
    Observed,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use crate::support_program_names_and_time_bound::TIME_BOUND_SECONDS;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    OWN_SERVICE_RELINK_WAIT,
    WAITING_NOTICE_VARIABLE,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::fs::OpenOptionsExt as _;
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

/// How long a control waits for its stand-in to announce its start or its end.
const WAIT: Duration = Duration::from_secs(30);

/// The pause between two looks of one control's wait.
const PAUSE: Duration = Duration::from_millis(20);

/// The notice threshold a control sets so the removal's wait line arrives in a second.
const A_SECOND_NOTICE: &str = "1";

/// A stand-in chromapm whose install records its process number and start in its folder,
/// then waits for one line on `fifo` before it exits.
fn write_waiting_chromapm(
    path: &Path,
    pid_file: &Path,
    started_file: &Path,
    record_file: &Path,
    fifo: &Path,
) {
    let script: String = format!(
        "#!/bin/sh\nif [ \"$1\" != \"install\" ]; then exit 0; fi\nroot=\"\"\nprevious=\"\"\nfor word in \"$@\"; do\n  if [ \"$previous\" = \"--folder\" ]; then root=\"$word\"; fi\n  previous=\"$word\"\ndone\ncd \"$root\"\necho $$ > '{}'\necho \"$* | $(pwd -P)\" >> '{}'\n: > '{}'\nIFS= read -r _line < '{}'\nexit 0\n",
        pid_file.display(),
        record_file.display(),
        started_file.display(),
        fifo.display(),
    );
    executable(path, script.as_bytes());
}

/// A repository whose tracked files hold a lockfile and whose ignored folder holds a `node_modules` to copy.
fn repository_with_node_modules(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"node_modules/\n").expect("gitignore");
    std::fs::write(repo.join("pnpm-lock.yaml"), b"lockfileVersion: '9.0'\n").expect("lockfile");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "pnpm-lock.yaml"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lockfile"],
    );
    std::fs::create_dir_all(repo.join("node_modules/dep")).expect("node_modules");
    std::fs::write(
        repo.join("node_modules/dep/index.js"),
        b"module.exports = 1;\n",
    )
    .expect("dependency");
    return repo;
}

/// Wait,
/// bounded,
/// until `file` exists.
fn wait_for_file(file: &Path) {
    let began: Instant = Instant::now();
    while !file.exists() {
        assert!(
            began.elapsed() < WAIT,
            "{} was not written within {WAIT:?}",
            file.display()
        );
        std::thread::sleep(PAUSE);
    }
}

/// The process number `file` holds,
/// once its writer has put a whole number in it.
fn wait_for_pid(file: &Path) -> u32 {
    let began: Instant = Instant::now();
    loop {
        let text: String = std::fs::read_to_string(file).unwrap_or_default();
        if let Ok(pid) = text.trim().parse::<u32>() {
            return pid;
        }
        assert!(
            began.elapsed() < WAIT,
            "{} did not hold a process number within {WAIT:?}",
            file.display()
        );
        std::thread::sleep(PAUSE);
    }
}

/// Whether the process `pid` is still in the process table.
fn process_exists(pid: u32) -> bool {
    return Path::new(format!("/proc/{pid}").as_str()).exists();
}

/// Wait,
/// bounded,
/// until process `pid` has left the process table.
fn wait_for_process_gone(pid: u32) {
    let began: Instant = Instant::now();
    while process_exists(pid) {
        assert!(
            began.elapsed() < WAIT,
            "process {pid} was still in the process table within {WAIT:?}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// Release a stand-in waiting for one line on `fifo`,
/// opening the writing end without blocking.
fn release_fifo(fifo: &Path) {
    use std::io::Write as _;
    let began: Instant = Instant::now();
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(fifo)
        {
            Ok(mut writer) => {
                writer
                    .write_all(b"\n")
                    .expect("the stand-in's release line");
                return;
            }
            Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {
                assert!(
                    began.elapsed() < WAIT,
                    "nothing opened {} for reading within {WAIT:?}",
                    fifo.display()
                );
                std::thread::sleep(PAUSE);
            }
            Err(error) => panic!("{} cannot be opened for writing: {error}", fifo.display()),
        }
    }
}

/// Add a worktree without waiting for the after-commit work the add hands over.
fn add_without_waiting(
    fixture: &Fixture,
    repo: &Path,
    branch: &str,
    destination: &str,
) -> Observed {
    let mut command: Command = crate::support::wrapped(fixture);
    command
        .current_dir(repo)
        .args(["worktree", "add", "-b", branch, destination]);
    let created: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    return created;
}

/// A wrapped command in `repo` with the fixture's runtime directory and an optional notice threshold.
fn wrapped_in_runtime(
    fixture: &Fixture,
    repo: &Path,
    runtime: Option<&Path>,
    notice_seconds: Option<&str>,
    args: &[&str],
) -> Command {
    let mut command: Command = Command::new(fixture.root.join("bin/git"));
    hermetic(
        &mut command,
        fixture,
        wrapper_first_path(fixture).as_os_str(),
    );
    put_bound(&mut command, TIME_BOUND_SECONDS);
    if let Some(directory) = runtime {
        command.env("XDG_RUNTIME_DIR", directory);
    }
    if let Some(seconds) = notice_seconds {
        command.env(WAITING_NOTICE_VARIABLE, seconds);
    }
    command.current_dir(repo).args(args);
    return command;
}

/// Run a wrapped command in `repo` and observe it without the after-commit wait.
fn run_in_runtime(
    fixture: &Fixture,
    repo: &Path,
    runtime: Option<&Path>,
    notice_seconds: Option<&str>,
    args: &[&str],
) -> Observed {
    let mut command: Command = wrapped_in_runtime(fixture, repo, runtime, notice_seconds, args);
    return observe_without_waiting_for_the_after_commit_work(&mut command, b"");
}

/// The runtime directory of the fixture's already started service.
fn started_runtime(fixture: &Fixture) -> PathBuf {
    let service = fixture.service.lock().expect("the fixture's service lock");
    let running = service.as_ref().expect("a service started for the fixture");
    return running.runtime.clone();
}

/// A stand-in sleeps in `worktree` in a folder of its own.
fn start_foreign(worktree: &Path) -> Child {
    let mut command: Command = Command::new("sleep");
    command
        .arg("600")
        .current_dir(worktree)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return spawn_owned(&mut command).expect("the foreign stand-in starts");
}

/// A removal while the service's relink runs waits for the stand-in to end and goes through.
#[test]
fn a_removal_waits_for_the_own_service_relink_that_ends_and_goes_through() {
    let fixture: Fixture = fixture("removal-waits-own-service-relink");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    give_repository_a_chromapm_plan(&fixture, repo.as_path());
    let fifo: PathBuf = fixture.root.join("chromapm-release");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        fifo.as_path(),
        0o600,
    )
    .expect("the stand-in's release pipe");
    let pid_file: PathBuf = fixture.root.join("chromapm-pid");
    let started_file: PathBuf = fixture.root.join("chromapm-started");
    let record_file: PathBuf = fixture.root.join("chromapm-record");
    write_waiting_chromapm(
        fixture.root.join("bin/chromapm").as_path(),
        pid_file.as_path(),
        started_file.as_path(),
        record_file.as_path(),
        fifo.as_path(),
    );
    add_without_waiting(&fixture, repo.as_path(), "one", "../one");
    let runtime: PathBuf = started_runtime(&fixture);
    wait_for_file(started_file.as_path());
    let service_package_manager: u32 = wait_for_pid(pid_file.as_path());
    let stderr_path: PathBuf = fixture.root.join("removal-stderr");
    let stderr_file: File = File::create(stderr_path.as_path()).expect("the removal's stderr file");
    let mut command: Command = wrapped_in_runtime(
        &fixture,
        repo.as_path(),
        Some(runtime.as_path()),
        Some(A_SECOND_NOTICE),
        &["worktree", "remove", "../one"],
    );
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file));
    let mut child: Child = spawn_owned(&mut command).expect("the removal starts");
    let began: Instant = Instant::now();
    let mut ended: Option<ExitStatus> = None;
    loop {
        let said: String = std::fs::read_to_string(stderr_path.as_path()).unwrap_or_default();
        if said.contains("wrapper's own commit service") {
            break;
        }
        if let Some(status) = child.try_wait().expect("the removal's state") {
            ended = Some(status);
            break;
        }
        assert!(
            began.elapsed() < WAIT,
            "the removal neither waited with a notice nor ended within {WAIT:?}; stderr: {said}"
        );
        std::thread::sleep(PAUSE);
    }
    release_fifo(fifo.as_path());
    let status: ExitStatus = match ended {
        Some(status) => status,
        None => wait_within(child, WAIT).expect("the removal ends after the stand-in's release"),
    };
    let said: String = std::fs::read_to_string(stderr_path.as_path()).unwrap_or_default();
    assert_eq!(status.code(), Some(0), "the removal went through: {said}");
    assert!(
        !fixture.root.join("one").exists(),
        "the worktree is gone after the removal: {said}"
    );
    wait_for_process_gone(service_package_manager);
    remove(&fixture);
}

/// A relink that never ends keeps the worktree after the bound,
/// with the service's job named and the same command offered again.
#[test]
fn a_removal_refuses_when_the_own_service_relink_never_ends() {
    let fixture: Fixture = fixture("removal-waits-own-service-forever");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    give_repository_a_chromapm_plan(&fixture, repo.as_path());
    let fifo: PathBuf = fixture.root.join("chromapm-release");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        fifo.as_path(),
        0o600,
    )
    .expect("the stand-in's release pipe");
    let pid_file: PathBuf = fixture.root.join("chromapm-pid");
    let started_file: PathBuf = fixture.root.join("chromapm-started");
    let record_file: PathBuf = fixture.root.join("chromapm-record");
    write_waiting_chromapm(
        fixture.root.join("bin/chromapm").as_path(),
        pid_file.as_path(),
        started_file.as_path(),
        record_file.as_path(),
        fifo.as_path(),
    );
    add_without_waiting(&fixture, repo.as_path(), "one", "../one");
    let runtime: PathBuf = started_runtime(&fixture);
    wait_for_file(started_file.as_path());
    let service_package_manager: u32 = wait_for_pid(pid_file.as_path());
    let began: Instant = Instant::now();
    let removed: Observed = run_in_runtime(
        &fixture,
        repo.as_path(),
        Some(runtime.as_path()),
        None,
        &["worktree", "remove", "../one"],
    );
    let elapsed: Duration = began.elapsed();
    let said: String = stderr_of(&removed);
    release_fifo(fifo.as_path());
    assert_eq!(removed.code, Some(1), "the refusal answers: {said}");
    assert!(
        fixture.root.join("one").exists(),
        "the worktree stays after the refusal: {said}"
    );
    assert!(
        elapsed >= OWN_SERVICE_RELINK_WAIT,
        "the removal waited the bound ({elapsed:?}): {said}"
    );
    assert!(
        elapsed < OWN_SERVICE_RELINK_WAIT + Duration::from_secs(5),
        "the refusal came within the bound ({elapsed:?}): {said}"
    );
    assert!(
        said.contains("wrapper's own commit service"),
        "the refusal names the wrapper's own service: {said}"
    );
    assert!(
        said.contains("relinking"),
        "the refusal names the relink: {said}"
    );
    assert!(
        said.contains("typed again"),
        "the refusal says the same command can be typed again: {said}"
    );
    assert!(
        said.contains("still waiting"),
        "the wait past the notice time says what it waits for: {said}"
    );
    wait_for_process_gone(service_package_manager);
    remove(&fixture);
}

/// A foreign program beside the service refuses at once,
/// names the foreign program alone,
/// and says nothing that asks the person to stop the service.
#[test]
fn a_removal_refuses_at_once_with_a_foreign_program_beside_the_own_service() {
    let fixture: Fixture = fixture("removal-own-service-and-foreign");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    give_repository_a_chromapm_plan(&fixture, repo.as_path());
    let fifo: PathBuf = fixture.root.join("chromapm-release");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        fifo.as_path(),
        0o600,
    )
    .expect("the stand-in's release pipe");
    let pid_file: PathBuf = fixture.root.join("chromapm-pid");
    let started_file: PathBuf = fixture.root.join("chromapm-started");
    let record_file: PathBuf = fixture.root.join("chromapm-record");
    write_waiting_chromapm(
        fixture.root.join("bin/chromapm").as_path(),
        pid_file.as_path(),
        started_file.as_path(),
        record_file.as_path(),
        fifo.as_path(),
    );
    add_without_waiting(&fixture, repo.as_path(), "one", "../one");
    let runtime: PathBuf = started_runtime(&fixture);
    wait_for_file(started_file.as_path());
    let service_child: u32 = wait_for_pid(pid_file.as_path());
    let one: PathBuf = fixture.root.join("one");
    let mut foreign: Child = start_foreign(one.as_path());
    let foreign_pid: u32 = foreign.id();
    let began: Instant = Instant::now();
    let removed: Observed = run_in_runtime(
        &fixture,
        repo.as_path(),
        Some(runtime.as_path()),
        Some(A_SECOND_NOTICE),
        &["worktree", "remove", "../one"],
    );
    let elapsed: Duration = began.elapsed();
    let said: String = stderr_of(&removed);
    release_fifo(fifo.as_path());
    let _ended = foreign.kill();
    let _reaped = wait_within(foreign, WAIT).expect("the foreign helper is reaped");
    assert_eq!(
        removed.code,
        Some(1),
        "the foreign program keeps the refusal: {said}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the removal refused at once ({elapsed:?}): {said}"
    );
    assert!(one.exists(), "the worktree stays: {said}");
    assert!(
        said.contains(format!("process {foreign_pid} is working in it").as_str()),
        "the refusal names the foreign program: {said}"
    );
    assert!(
        !said.contains(format!("process {service_child}").as_str()),
        "the refusal names neither the service nor its child: {said}"
    );
    assert!(
        !said.contains("wrapper's own commit service"),
        "the refusal says nothing that asks the person to stop the service: {said}"
    );
    wait_for_process_gone(service_child);
    remove(&fixture);
}

/// With only a foreign program working there,
/// the removal gives today's answer unchanged.
#[test]
fn a_removal_with_only_a_foreign_program_keeps_todays_answer() {
    let fixture: Fixture = fixture("removal-only-foreign-unchanged");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../one"],
    );
    let one: PathBuf = fixture.root.join("one");
    let listed: PathBuf = std::fs::canonicalize(one.as_path()).unwrap_or_else(|_| {
        return one.clone();
    });
    let mut foreign: Child = start_foreign(one.as_path());
    let foreign_pid: u32 = foreign.id();
    let removed: Observed = run_in_runtime(
        &fixture,
        repo.as_path(),
        None,
        None,
        &["worktree", "remove", "../one"],
    );
    let said: String = stderr_of(&removed);
    let _ended = foreign.kill();
    let _reaped = wait_within(foreign, WAIT).expect("the foreign helper is reaped");
    assert_eq!(removed.code, Some(1), "today's refusal answers: {said}");
    assert!(one.exists(), "the worktree stays: {said}");
    assert!(
        said.contains(
            format!(
                "monochromatic-git-policy-cli: refusing to remove the worktree {}: process {foreign_pid} is working in it; `ps --pid {foreign_pid} --format lstart=,args=` shows its program and when it started to a person, so the removal would delete the folder that program is working in and the program would fail the moment it opened a file. Nothing was removed. Stop that program, or run the command from a folder outside the worktree, and run it again; a removal that must take the folder anyway passes `--force`, which deletes the worktree whatever it holds, exactly as real Git does.",
                listed.display()
            )
            .as_str()
        ),
        "today's refusal is unchanged: {said}"
    );
    assert!(
        !said.contains("wrapper's own commit service"),
        "the refusal adds no own-service sentence: {said}"
    );
    remove(&fixture);
}

//! What:
//!  The built wrapper's commit command through the resident service,
//! compared with native `git commit`.
//! Why:
//!  The service path must make the commit native Git would have made (same tree,
//! message and author) and must leave
//!  everything it does not cover to native Git (`doc/planning/cli-git-resident-service.md`,
//! "Migration plan").
//!  The service is started by the test at the socket path under the runtime directory the wrapper looks in,
//! as the operating system's socket activation would leave it;
//! the wrapper finds the socket and uses it.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this_control_ran_elsewhere;
/// The name of the control this file asks about,
/// by its place in the four the statement covers.
const THE_COMMIT_CONTROL: &str =
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::THE_FOUR_PID_NAMESPACE_CONTROLS
        [3];

use super::commit::{
    COMMIT_BOUND_SECONDS,
    git_text,
    remove_settled,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_directories::in_a_fixture_root_taking_any_name;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::net::UnixStream;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for anything:
/// far beyond what a healthy run needs,
/// so only a hang reaches it.
/// It bounds the reap of a service this control killed too:
/// a `SIGKILL`ed service is reaped at once,
/// so only one the kernel never lets go reaches this bound.
const PATIENCE: Duration = Duration::from_secs(60);

/// The ceiling one wrapped commit of these controls is waited under,
/// as `output_of_within_bound` takes it.
/// Why `COMMIT_BOUND_SECONDS`:
///  `wrapped_commit` writes that bound into every wrapped commit of this target as its own `/usr/bin/timeout` line,
///  so this wait ends at the bound the command's own line states,
///  and a commit the line allows is never ended by this control first.
fn commit_ceiling() -> Duration {
    return Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the commit bound is a number of seconds"),
    );
}

pub(super) fn query(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> String {
    return git_text(fixture, repo, arguments).trim_end().to_string();
}

/// The runtime directory a service under test uses.
/// A socket path must fit in a few dozen characters,
/// which the fixture tree's depth does not allow,
/// so it lives in the short agent scratch directory.
/// The token in the directory name is random per process,
/// not its process number:
/// a process number comes round on a busy host (a whole run here started hundreds of thousands of processes),
/// and a stale service or socket folder
/// from an earlier process of the same number would then serve a later run's worktree.
pub(super) fn runtime_for(name: &str) -> PathBuf {
    let scratch: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory")).join("temp/agent");
    let mut held = RUNTIME_NAMES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, path)) = held.names.iter().find(|(known, _)| {
        return known == name;
    }) {
        return path.clone();
    }
    loop {
        let token: String = match &held.token {
            Some(token) => token.clone(),
            None => {
                let made: String = runtime_token();
                held.token = Some(made.clone());
                made
            }
        };
        let number: usize = held.names.len();
        let path: PathBuf = scratch.join(format!("rn-{token}-{number}"));
        if path.exists() {
            held.token = None;
            continue;
        }
        held.names.push((name.to_owned(), path.clone()));
        return path;
    }
}

/// The names and runtime directories `runtime_for` has given so far in this process,
/// and the random token their folder names carry.
///  A mutex guards them because tests of one process may name runtimes from several threads;
/// a test-only state,
/// so no production code waits on it.
struct Runtimes {
    token: Option<String>,
    names: Vec<(String, PathBuf)>,
}
static RUNTIME_NAMES: std::sync::Mutex<Runtimes> = std::sync::Mutex::new(Runtimes {
    token: None,
    names: Vec::new(),
});

/// Six hexadecimal digits,
/// the room a runtime folder's name has in a socket address (107 bytes).
const RUNTIME_TOKEN_DIGITS: usize = 6;

/// A fresh six-digit token from the operating system's random source.
fn runtime_token() -> String {
    let uuid: String = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid()
        .expect("the operating system's random source");
    return uuid
        .get(..RUNTIME_TOKEN_DIGITS)
        .expect("a UUID is longer than the token")
        .to_string();
}

/// The services under test,
/// one per worktree as in production,
/// stopped (and their runtime directory removed) when they go out of scope.
pub(super) struct Running {
    children: Vec<Child>,
    runtime: PathBuf,
}

/// Methods over running services.
impl Running {
    /// The process number of each service this handle still runs.
    pub(super) fn process_ids(&self) -> Vec<u32> {
        return self.children.iter().map(Child::id).collect();
    }

    /// Whether every service this handle started is still running.
    pub(super) fn all_still_running(&mut self) -> bool {
        for child in &mut self.children {
            if child.try_wait().expect("the service is waitable").is_some() {
                return false;
            }
        }
        return true;
    }

    pub(super) fn kill(&mut self) -> std::io::Result<()> {
        let mut result: std::io::Result<()> = Ok(());
        for child in &mut self.children {
            let killed = child.kill();
            if result.is_ok() {
                result = killed;
            }
        }
        return result;
    }
}

/// What:
///  The services of this control are ended and reaped as it goes,
///  each under `PATIENCE`,
///  and the runtime directory is removed after them.
/// Why:
///  A control that ended here,
///  whether it passed or a failed assertion unwound it,
///  leaves no service running and no child to the fixture.
///  A service the bound could not reap is said on the error stream,
///  because nothing else of the control is left to name it;
///  this is no panic,
///  since a panic in a `Drop` during an unwind aborts the whole test binary.
impl Drop for Running {
    fn drop(&mut self) {
        for mut child in self.children.drain(..) {
            // What: the service's process number, read before the reap, so a bound that ran out can name it.
            // Why:  a service that outlived `PATIENCE` is the one fact a reader of the run has to have.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = child.id;
            // ```
            let pid: u32 = child.id();
            let _killed = child.kill();
            let waited: std::io::Result<std::process::ExitStatus> = wait_within(child, PATIENCE);
            // What: the answer of the bounded reap, said on the error stream when the bound ran out.
            // Why:  a `Drop` that lets a service which outlived its bound go in silence is the state issue 6436 was: a
            //       reader of the run never learns which program held it. A panic here would abort the test binary, so a
            //       line is the most this place can do.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (waited.timedOut) console.error(`the commit service (process ${pid}) ...`);
            // ```
            if let Err(error) = &waited
                && error.kind() == std::io::ErrorKind::TimedOut
            {
                eprintln!(
                    "the commit service of this test (process {pid}) was still running {} seconds after it was told to \
                     end, so this test gave up on it: the commit it was making may not have finished, and the operating \
                     system ends the process once the call it is held in returns.",
                    PATIENCE.as_secs()
                );
            }
        }
        let _removed = std::fs::remove_dir_all(&self.runtime);
    }
}

/// Starts the service of every worktree under `root` on the socket the wrapper looks for in `runtime`,
/// with the settings a service manager would give each instance.
/// A worktree made later gets its service from `start_worktree`.
pub(super) fn start_in(
    root: &Path,
    runtime: &Path,
) -> Running {
    return start_in_release(root, runtime, None);
}

/// Starts the service as `start_in` does,
/// announcing `release` to its clients instead of its own,
/// so a test can stand a service of another release where the manager would have left one from before an upgrade.
pub(super) fn start_in_release(
    root: &Path,
    runtime: &Path,
    release: Option<&str>,
) -> Running {
    let git_dirs: Vec<PathBuf> =
        crate::support_fixture_services_of_the_worktrees::worktree_git_dirs(root, 4);
    let mut running: Running = Running {
        children: Vec::new(),
        runtime: runtime.to_path_buf(),
    };
    serve_into(&mut running, root, runtime, git_dirs.as_slice(), release);
    return running;
}

/// Starts the service of every worktree in `git_dirs` and adds it to `running`,
/// waiting until each listens.
/// What:
///  Each service is started from the thread that lives as long as this test process,
///  and leads a process group of its own.
/// Why:
///  A control starts these services from whichever of its threads asks first,
///  and a service whose parent thread ends is killed by its own parent-death signal before it answers
///  (`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md`);
///  the group is what `Running`'s own ending reaches when the service has started programs of its own.
fn serve_into(
    running: &mut Running,
    root: &Path,
    runtime: &Path,
    git_dirs: &[PathBuf],
    release: Option<&str>,
) {
    std::fs::create_dir_all(runtime.join("monochromatic-git-policy-cli"))
        .expect("socket directory");
    let journal: PathBuf = root.join("journal");
    let mut sockets: Vec<PathBuf> = Vec::new();
    for git_dir in git_dirs {
        let socket: PathBuf = socket_for(runtime, git_dir.as_path());
        let mut command: Command = crate::support_fixture_service_start::service_command();
        command
            .args([
                "--journal",
                journal.to_str().expect("UTF-8"),
                "--path",
                socket.to_str().expect("UTF-8"),
            ])
            .args(["--instance", instance_of(git_dir.as_path()).as_str()])
            .args(
                release
                    .map(|text| {
                        return ["--release", text];
                    })
                    .into_iter()
                    .flatten(),
            )
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", root.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG)
            // The road of the service's own entries to the journal's native socket, which this environment clears
            //  along with everything else it takes: an address nothing listens at is where they go instead (issue 6385).
            .env(
                git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
                crate::support_fixture_service_start::journal_nobody_listens_at(),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(crate::support_fixture_service_start::the_stream_a_fixture_service_writes_to());
        let child: Child =
            crate::support_fixture_service_start::spawn_for_the_process_lifetime(command)
                .expect("the service starts");
        running.children.push(child);
        sockets.push(socket);
    }
    let began: Instant = Instant::now();
    for socket in sockets {
        while UnixStream::connect(&socket).is_err() {
            assert!(
                began.elapsed() < PATIENCE,
                "the service never listened on {} for the worktrees under {} within {PATIENCE:?}",
                socket.display(),
                root.display()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// Starts the service of one worktree made after the others were,
/// in the runtime directory another handle owns:
/// the handle returned stops this service and leaves the runtime directory to its owner.
pub(super) fn start_worktree(
    root: &Path,
    runtime: &Path,
    repo: &Path,
) -> Running {
    let mut running: Running = Running {
        children: Vec::new(),
        runtime: PathBuf::new(),
    };
    serve_into(&mut running, root, runtime, &[repo.join(".git")], None);
    return running;
}

pub(super) fn start(
    fixture: &Fixture,
    name: &str,
) -> Running {
    return start_in(fixture.root.as_path(), runtime_for(name).as_path());
}

pub(super) fn through_service(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    arguments: &[&str],
) -> Output {
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env("XDG_RUNTIME_DIR", runtime_for(name));
    return output_of_within_bound(&mut command, commit_ceiling())
        .expect("the wrapped commit runs");
}

/// `through_service` with environment variables set for the wrapped command.
pub(super) fn through_service_with(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    arguments: &[&str],
    environment: &[(&str, &str)],
) -> Output {
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env("XDG_RUNTIME_DIR", runtime_for(name));
    for (variable, value) in environment {
        command.env(variable, value);
    }
    return output_of_within_bound(&mut command, commit_ceiling())
        .expect("the wrapped commit runs");
}

fn fields(
    fixture: &Fixture,
    repo: &Path,
    revision: &str,
) -> (String, String, String) {
    return (
        query(
            fixture,
            repo,
            &["rev-parse", format!("{revision}^{{tree}}").as_str()],
        ),
        query(fixture, repo, &["log", "-1", "--format=%B", revision]),
        query(
            fixture,
            repo,
            &["log", "-1", "--format=%an <%ae>|%cn <%ce>", revision],
        ),
    );
}

/// What:
///  A commit whose changed paths would not fit one protocol line is built by Git and still lands.
/// Why:
///   "Commits should never fail."
/// A name that is not text carries its bytes beside the readable spelling,
/// so a request of the most changes at the path length the line ceiling was measured for is longer than the line the
///  service reads;
/// before a changed path carried its bytes such a commit took the route where the wrapper builds it,
/// and it must again,
/// with no word the person did not get from that route before.
#[test]
fn a_commit_whose_changed_paths_would_not_fit_one_line_lands_anyway() {
    if !in_a_fixture_root_taking_any_name(
        "service_commit::a_commit_whose_changed_paths_would_not_fit_one_line_lands_anyway",
    ) {
        return;
    }
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
        MAX_CHANGES,
        P99_CHANGED_PATH_CHARACTERS,
    };
    use std::os::unix::ffi::OsStrExt;
    let fixture: Fixture = fixture("service-line-ceiling");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // The most changes a request may carry, each at the path length the line ceiling was measured for, and each holding a
    //  byte that is not text: the readable spelling and the bytes together are more than one line holds.
    std::fs::create_dir(repo.join("many")).expect("a directory of the control");
    let stem: String = "p".repeat(P99_CHANGED_PATH_CHARACTERS - 5);
    // The pathspec file names every one of them, so the command line stays short and the commit names its paths.
    let mut pathspec: Vec<u8> = Vec::new();
    for number in 0..MAX_CHANGES {
        let mut name: Vec<u8> = format!("{number:04}-{stem}").into_bytes();
        name.push(0xff);
        std::fs::write(
            repo.join("many").join(OsStr::from_bytes(name.as_slice())),
            "x\n",
        )
        .expect("a file of the control");
        pathspec.extend(b"many/");
        pathspec.extend(name);
        pathspec.push(0);
    }
    let pathspec_file: PathBuf = fixture.root.join("names.pathspec");
    std::fs::write(pathspec_file.as_path(), pathspec.as_slice()).expect("the pathspec file");
    git(&fixture, &repo, &["add", "--all"]);
    let name: String = format!("ceiling-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let served: Output = through_service(
        &fixture,
        &repo,
        name.as_str(),
        &[
            "commit",
            "--quiet",
            "--message=many names",
            "--pathspec-from-file",
            pathspec_file.to_str().expect("a text path"),
            "--pathspec-file-nul",
        ],
    );
    assert!(
        served.status.success(),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    // The commit Git built is sent whole: the batch the service landed names the commit and no list of changes.
    let journal: PathBuf = fixture.root.join("journal");
    let done: Vec<PathBuf> = std::fs::read_dir(journal.as_path())
        .expect("journal")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .filter(|path| {
            return path.extension().is_some_and(|extension| {
                return extension
                    == git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
            });
        })
        .collect();
    assert_eq!(
        done.len(),
        1,
        "the service landed the commit the wrapper built: {done:?}"
    );
    let intent: String = std::fs::read_to_string(&done[0]).expect("the intent");
    assert!(
        intent.contains("derived=1"),
        "the request carried no list of changes: {intent}"
    );
    let listed: String = query(&fixture, &repo, &["ls-tree", "-r", "--name-only", "HEAD"]);
    assert_eq!(
        listed.lines().count(),
        MAX_CHANGES,
        "every staged name is in the commit"
    );
    service.kill().expect("the service ends");
    remove_settled(&fixture);
}

/// What:
///  A replace ref added to a commit between two landings of one service reaches the second landing.
/// Why:
///  The service's landing state is entered once around its whole loop,
///  so a memory of commits read that no landing empties lives as long as the service:
///  the amend then takes the commit's own parents where Git reads the replacement's,
///  and lands on a parent Git gives it none for.
///  A service of this test lands a commit,
///  the replacement is added,
///  and the amend is the second landing of the same service,
///  in a reftable repository and in a files repository holding an unrelated replace ref.
#[test]
fn a_replace_ref_added_between_two_landings_reaches_the_second_landing() {
    let fixture: Fixture = fixture("service-two-landings-replaced");
    let arms: [(&str, &str, &[&str], bool); 2] = [
        ("reftable", "reftable", &["--ref-format=reftable"], false),
        ("files-replace", "files beside a replace ref", &[], true),
    ];
    let mut repos: Vec<PathBuf> = Vec::new();
    for (name, arm, format, unrelated) in arms {
        let repo: PathBuf = fixture.root.join(name);
        std::fs::create_dir(repo.as_path()).expect("repository directory");
        let mut init: Vec<&str> = vec!["init", "--quiet", "--initial-branch=main"];
        init.extend_from_slice(format);
        git(&fixture, repo.as_path(), init.as_slice());
        std::fs::write(repo.join("a.txt"), "base\n").expect("a");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        if unrelated {
            // A replace ref that stands on an object nothing else names: it makes the reader decline the store
            //  without changing what Git answers for this history.
            let root: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
            let tree: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
            let dangling: String = query(
                &fixture,
                repo.as_path(),
                &["commit-tree", tree.as_str(), "-m", "unrelated"],
            );
            git(
                &fixture,
                repo.as_path(),
                &["replace", dangling.as_str(), root.as_str()],
            );
            assert_eq!(
                query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
                root,
                "{arm}: the unrelated ref leaves the branch where it was"
            );
        }
        repos.push(repo);
    }
    let service_name: String = format!("two-landings-replaced-{}", std::process::id());
    let mut service: Running = start(&fixture, service_name.as_str());
    for (index, (_name, arm, _format, _unrelated)) in arms.iter().enumerate() {
        let repo: &PathBuf = &repos[index];
        // The first landing of the service reads the commit it builds for its objects and for its reflog row.
        std::fs::write(repo.join("a.txt"), "one\n").expect("a");
        let served: Output = through_service(
            &fixture,
            repo.as_path(),
            service_name.as_str(),
            &["commit", "--quiet", "--message=first", "--", "a.txt"],
        );
        assert!(
            served.status.success(),
            "{arm}: {}",
            String::from_utf8_lossy(served.stderr.as_slice())
        );
        let first: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        let parent: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD~1"]);
        assert_eq!(
            query(
                &fixture,
                repo.as_path(),
                &["rev-list", "--parents", "--max-count=1", first.as_str()]
            ),
            format!("{first} {parent}"),
            "{arm}: the landed commit stands on the base"
        );
        // The replacement stands on no parent, so Git gives the amended commit none either.
        let tree: String = query(
            &fixture,
            repo.as_path(),
            &["rev-parse", format!("{first}^{{tree}}").as_str()],
        );
        let replacement: String = query(
            &fixture,
            repo.as_path(),
            &["commit-tree", tree.as_str(), "-m", "replacement"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["replace", first.as_str(), replacement.as_str()],
        );
        // Positive control: Git now reads no parent for the commit the second landing amends.
        assert_eq!(
            query(
                &fixture,
                repo.as_path(),
                &["rev-list", "--parents", "--max-count=1", first.as_str()]
            ),
            first,
            "{arm}: Git reads the replacement's parents"
        );
        std::fs::write(repo.join("a.txt"), "two\n").expect("a");
        let amended: Output = through_service(
            &fixture,
            repo.as_path(),
            service_name.as_str(),
            &["commit", "--amend", "--message=amended", "--", "a.txt"],
        );
        assert!(
            amended.status.success(),
            "{arm}: {}",
            String::from_utf8_lossy(amended.stderr.as_slice())
        );
        let landed: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        assert_ne!(
            landed, first,
            "{arm}: the branch moved to the amended commit"
        );
        assert_eq!(
            query(
                &fixture,
                repo.as_path(),
                &["rev-list", "--parents", "--max-count=1", landed.as_str()]
            ),
            landed,
            "{arm}: the amended commit stands on the parents Git reads, which are none"
        );
    }
    let _killed = service.kill();
    // What: the services are ended and reaped as this value goes: `Running`'s own `Drop` kills each child and reaps it
    //       under `PATIENCE`.
    // Why:  a control that ends here leaves no service running, and the bound of that reap is the type's own rather than a
    //       line of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(service);   // its Drop kills and reaps every child under PATIENCE
    // ```
    drop(service);
    remove_settled(&fixture);
}

/// A scoped commit with messages lands through the service and equals the commit native Git makes of the same input.
#[test]
fn a_scoped_commit_through_the_service_equals_the_native_commit() {
    let fixture: Fixture = fixture("service-wired");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    std::fs::write(repo.join("b.txt"), "other\n").expect("b");
    git(&fixture, &repo, &["add", "a.txt", "b.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    let start_commit: String = query(&fixture, &repo, &["rev-parse", "HEAD"]);
    let name: String = format!("wired-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    std::fs::write(repo.join("a.txt"), "base\nchanged\n").expect("edit a");
    std::fs::write(repo.join("b.txt"), "other\nedited but not named\n").expect("edit b");
    let served: Output = through_service(
        &fixture,
        &repo,
        name.as_str(),
        &[
            "commit",
            "-m",
            "subject",
            "-m",
            "body text  ",
            "--",
            "a.txt",
        ],
    );
    assert!(
        served.status.success(),
        "{}",
        String::from_utf8_lossy(&served.stderr)
    );
    assert!(
        String::from_utf8_lossy(&served.stdout).contains("subject"),
        "{}",
        String::from_utf8_lossy(&served.stdout)
    );
    let finished: usize = std::fs::read_dir(fixture.root.join("journal"))
        .expect("journal")
        .flatten()
        .filter(|entry| {
            return entry.path().extension().is_some_and(|extension| {
                return extension
                    == git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
            });
        })
        .count();
    assert_eq!(
        finished, 1,
        "the service landed it: one finished batch in its journal"
    );
    let through: (String, String, String) = fields(&fixture, &repo, "HEAD");
    assert_eq!(
        query(&fixture, &repo, &["status", "--short"]),
        " M b.txt",
        "only the named file was committed, the index agrees"
    );
    // The same input through native Git, from the same start.
    git(
        &fixture,
        &repo,
        &["reset", "--hard", "--quiet", start_commit.as_str()],
    );
    std::fs::write(repo.join("a.txt"), "base\nchanged\n").expect("edit a again");
    // What: the same input through native Git, waited for under the ceiling its own `/usr/bin/timeout` line states.
    // Why:  the command is the one `wrapped_commit` builds, so its own line bounds it at `COMMIT_BOUND_SECONDS`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const native = outputOfWithinBound(command, commitCeiling());
    // ```
    let mut command: Command = wrapped_commit(
        &fixture,
        &repo,
        &[
            "commit",
            "--quiet",
            "-m",
            "subject",
            "-m",
            "body text  ",
            "--",
            "a.txt",
        ],
    );
    let native: Output = output_of_within_bound(&mut command, commit_ceiling()).expect("native");
    assert!(
        native.status.success(),
        "{}",
        String::from_utf8_lossy(&native.stderr)
    );
    assert_eq!(fields(&fixture, &repo, "HEAD"), through);
    let _killed = service.kill();
    // What: the services are ended and reaped as this value goes: `Running`'s own `Drop` kills each child and reaps it
    //       under `PATIENCE`.
    // Why:  a control that ends here leaves no service running, and the bound of that reap is the type's own rather than a
    //       line of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(service);   // its Drop kills and reaps every child under PATIENCE
    // ```
    drop(service);
    remove_settled(&fixture);
}

/// The harness's per-fixture service takes the wrapped commit the way a person's commit is taken,
/// and goes when its owner goes,
/// with its runtime directory.
#[test]
fn the_fixture_service_takes_a_wrapped_commit_and_goes_with_its_owner() {
    let fixture: Fixture = fixture("service-harness");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    let service = crate::support_fixture_service_start::start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    let runtime: PathBuf = service.runtime.clone();
    let mut command: Command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "-m", "through the harness", "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", &runtime);
    let output: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let journal: PathBuf = crate::support_fixture_service_start::journal_of_a_worktree(
        &fixture,
        repo.join(".git").as_path(),
    );
    let finished: usize = std::fs::read_dir(journal.as_path())
        .expect("journal")
        .flatten()
        .filter(|entry| {
            return entry.path().extension().is_some_and(|extension| {
                return extension
                    == git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
            });
        })
        .count();
    assert_eq!(finished, 1, "the fixture's service landed it");
    drop(service);
    drop(
        fixture
            .service
            .lock()
            .expect("the fixture's service lock")
            .take(),
    );
    assert!(
        !runtime.exists(),
        "the runtime directory went with the service"
    );
    remove_settled(&fixture);
}

/// Real Git with `git-lfs` reachable,
/// in the fixture's hermetic environment,
/// and its answer whether it succeeded or refused.
fn git_with_lfs_output(
    fixture: &Fixture,
    repo: &Path,
    lfs: &Path,
    arguments: &[&str],
) -> Output {
    // What: the `git-lfs` run, given the bound the shared backstop names, which one native Git command of this
    //       harness carries in its own `timeout` line.
    // Why:  a Git or a `git-lfs` that never answers fails this control by name instead of holding the test binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, SHARED.backstop);
    // ```
    let mut command: Command = Command::new(crate::support_program_names_and_time_bound::REAL_GIT);
    command
        .current_dir(repo)
        .env_clear()
        .env("PATH", format!("/usr/bin:/bin:{}", lfs.display()))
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
        .args(arguments);
    return output_of_within_bound(&mut command, super::supervisor_limits::SHARED.backstop)
        .expect("git runs");
}

/// Real Git with `git-lfs` reachable,
/// in the fixture's hermetic environment,
/// and required to succeed.
fn git_with_lfs(
    fixture: &Fixture,
    repo: &Path,
    lfs: &Path,
    arguments: &[&str],
) {
    let output: Output = git_with_lfs_output(fixture, repo, lfs, arguments);
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The staged entry of the tracked LFS asset,
/// read from the index alone.
fn the_staged_large_file_line(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return query(fixture, repo, &["ls-files", "--stage", "--", "asset.bin"]);
}

/// Makes the tracked large file and the ordinary file modified in a repository,
/// stages the large file when `staged`,
/// and answers the large file's staged line before any store is made read-only.
fn prepare_a_scoped_lfs_fixture(
    fixture: &Fixture,
    repo: &Path,
    lfs: &Path,
    staged: bool,
) -> String {
    git_with_lfs(
        fixture,
        repo,
        lfs,
        &["lfs", "install", "--local", "--skip-repo"],
    );
    std::fs::write(
        repo.join(".gitattributes"),
        "*.bin filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("attributes");
    std::fs::write(repo.join("asset.bin"), vec![7u8; 4 << 20]).expect("asset");
    std::fs::write(repo.join("owned.txt"), "base\n").expect("owned file");
    git_with_lfs(
        fixture,
        repo,
        lfs,
        &["add", ".gitattributes", "asset.bin", "owned.txt"],
    );
    git_with_lfs(fixture, repo, lfs, &["commit", "--quiet", "--message=base"]);
    let mut modified: Vec<u8> = std::fs::read(repo.join("asset.bin")).expect("the asset bytes");
    modified.extend_from_slice(b"asset modified\n");
    std::fs::write(repo.join("asset.bin"), modified).expect("modified asset");
    std::fs::write(repo.join("owned.txt"), "base\nowned\n").expect("edited owned file");
    if staged {
        git_with_lfs(fixture, repo, lfs, &["add", "asset.bin"]);
        // What: a modification time later than the index file's own.
        // Why:  it makes Git compare the staged asset through its clean filter in the
        //       same commit, rather than trust the recorded stat data.
        let later: std::time::SystemTime = std::time::SystemTime::now() + Duration::from_secs(5);
        std::fs::File::options()
            .write(true)
            .open(repo.join("asset.bin"))
            .expect("asset")
            .set_modified(later)
            .expect("touch");
    }
    // What: an index file older than the files its entries record.
    // Why:  Git treats an entry as new as the index as racily clean and
    //       reads it through its clean filter in the same commit, the state
    //       the failing arms need whatever second the fixture runs in.
    let old: std::time::SystemTime = std::time::SystemTime::now() - Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(repo.join(".git").join("index"))
        .expect("index")
        .set_modified(old)
        .expect("age index");
    return the_staged_large_file_line(fixture, repo);
}

/// Removes the LFS temporary folder and makes the store read-only when `read_only`,
/// or gives the store its ordinary write permission back otherwise.
fn set_the_lfs_store(
    repo: &Path,
    read_only: bool,
) {
    let store: PathBuf = repo.join(".git").join("lfs");
    if read_only {
        let temporary: PathBuf = store.join("tmp");
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(&temporary);
        std::fs::set_permissions(
            &store,
            <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o555),
        )
        .expect("the LFS store becomes read-only");
    } else {
        std::fs::set_permissions(
            &store,
            <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o755),
        )
        .expect("the LFS store becomes writable");
    }
}

/// Issue 1770's three arms:
/// a scoped commit beside a modified tracked LFS asset,
/// with a writable store or with an unwritable one without `tmp`,
/// the large file unstaged or staged.
/// Through the wrapper every arm lands `owned.txt` and leaves the large file as it was;
/// real Git lands the writable arm and,
/// where it re-reads the unrelated entry,
/// refuses an unwritable arm with the LFS clean-filter error.
#[test]
fn the_three_scoped_commit_arms_beside_an_lfs_asset_match_real_git() {
    let Some(program) = super::real_git_lfs_the_run_requires::required(
        "the three scoped commit arms beside an LFS asset",
    ) else {
        return;
    };
    let lfs: PathBuf = program
        .parent()
        .expect("a program has a folder")
        .to_path_buf();
    let arms: &[(&str, bool, bool)] = &[
        ("writable", false, false),
        ("readonly-unstaged", true, false),
        ("readonly-staged", true, true),
    ];
    for &(label, read_only, staged) in arms {
        let wrapper_fixture: Fixture = fixture(format!("service-lfs-1770-{label}").as_str());
        let repo: PathBuf = repository(&wrapper_fixture, OsStr::new("repo"));
        let staged_before: String =
            prepare_a_scoped_lfs_fixture(&wrapper_fixture, &repo, lfs.as_path(), staged);
        let name: String = format!("lfs1770-{label}-{}", std::process::id());
        let mut service: Running = start(&wrapper_fixture, name.as_str());
        set_the_lfs_store(&repo, read_only);
        let mut command: Command = wrapped_commit(
            &wrapper_fixture,
            &repo,
            &["commit", "--message", "x", "--", "owned.txt"],
        );
        let path: String = command
            .get_envs()
            .find(|(key, _)| {
                return *key == "PATH";
            })
            .and_then(|(_, value)| {
                return value.map(|set| {
                    return set.to_string_lossy().into_owned();
                });
            })
            .unwrap_or_default();
        command
            .env("PATH", format!("{path}:{}", lfs.display()))
            .env("XDG_RUNTIME_DIR", runtime_for(name.as_str()));
        let observed = output_of_within_bound(&mut command, commit_ceiling());
        set_the_lfs_store(&repo, false);
        let ran: Output = observed.expect("the wrapped commit runs");
        let stderr: String = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert!(ran.status.success(), "wrapper arm {label}: {stderr}");
        assert!(
            !stderr.contains("lfs/tmp") && !stderr.contains("Error cleaning"),
            "wrapper arm {label}: {stderr}"
        );
        assert_eq!(
            query(&wrapper_fixture, &repo, &["log", "-1", "--format=%s"]),
            "x",
            "wrapper arm {label}"
        );
        assert_eq!(
            query(&wrapper_fixture, &repo, &["show", "HEAD:owned.txt"]),
            "base\nowned",
            "wrapper arm {label}"
        );
        assert_eq!(
            the_staged_large_file_line(&wrapper_fixture, &repo),
            staged_before,
            "wrapper arm {label} left the large file staged as it was"
        );
        let current: Vec<u8> = std::fs::read(repo.join("asset.bin")).expect("the modified asset");
        assert!(
            current.ends_with(b"asset modified\n"),
            "wrapper arm {label} rewrote the large file"
        );
        let _killed = service.kill();
        // What: the service is ended and reaped as the guard drops it.
        // Why:  a control that ends here leaves no service or child running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // drop(service);
        // ```
        drop(service);
        remove_settled(&wrapper_fixture);

        let real_fixture: Fixture = fixture(format!("real-git-lfs-1770-{label}").as_str());
        let real_repo: PathBuf = repository(&real_fixture, OsStr::new("repo"));
        let real_before: String =
            prepare_a_scoped_lfs_fixture(&real_fixture, &real_repo, lfs.as_path(), staged);
        set_the_lfs_store(&real_repo, read_only);
        let real: Output = git_with_lfs_output(
            &real_fixture,
            &real_repo,
            lfs.as_path(),
            &["commit", "--message", "x", "--", "owned.txt"],
        );
        set_the_lfs_store(&real_repo, false);
        let real_stderr: String = String::from_utf8_lossy(&real.stderr).into_owned();
        if real.status.success() {
            // What: a Git that does not re-read an unrelated entry still lands
            // the named file alone.
            // Why:  Git versions differ on whether a pathless re-read of an
            // unrelated modified entry runs its clean filter here.
            assert_eq!(
                query(&real_fixture, &real_repo, &["log", "-1", "--format=%s"]),
                "x",
                "real Git arm {label}"
            );
        } else {
            assert!(
                real_stderr.contains("lfs/tmp")
                    && real_stderr.contains("clean filter 'lfs' failed"),
                "real Git arm {label}: {real_stderr}"
            );
            assert_eq!(
                query(&real_fixture, &real_repo, &["log", "-1", "--format=%s"]),
                "base",
                "real Git arm {label} made a commit"
            );
        }
        assert_eq!(
            the_staged_large_file_line(&real_fixture, &real_repo),
            real_before,
            "real Git arm {label} left the large file staged as it was"
        );
        let real_current: Vec<u8> =
            std::fs::read(real_repo.join("asset.bin")).expect("the modified asset");
        assert!(
            real_current.ends_with(b"asset modified\n"),
            "real Git arm {label} rewrote the large file"
        );
        remove_settled(&real_fixture);
    }
}

/// The switches `unshare` takes before the program it runs in the namespace this control needs.
/// Why:
///  The PID namespace is the control's subject,
///  and the mount namespace is what lets it put the namespace's own procfs at `/proc`;
///  `private` keeps that mount inside the child,
///  and `--fork` makes the child the first process of the new PID namespace.
const NAMESPACE_SWITCHES: &[&str] = &[
    "--user",
    "--map-root-user",
    "--pid",
    "--fork",
    "--mount",
    "--propagation",
    "private",
];

/// The variable a run sets to state that this host lets no unprivileged user namespace.
/// Why:
///  A control that needs a namespace and quietly returns passes a run in which it never ran,
///  which is what every gate did with this one until 2026-11-29;
///  the repository's other namespace controls fail unless the run acknowledges the missing capability,
///  and this is the same rule for the kernel's namespaces
///  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/root_namespace_test_support.rs`,
///  which holds the same variable name for the same refusal).
const NO_USER_NAMESPACES_ACKNOWLEDGED_VARIABLE: &str = "CLI_GIT_TEST_NO_USER_NAMESPACES";

/// The variable that says a run of this test is the half inside the namespace.
const IN_THE_NAMESPACE_VARIABLE: &str = "CLI_GIT_TEST_IN_A_PID_NAMESPACE";

/// The variable that names the file holding the repository the outer half prepared,
/// and the runtime directory its service listens in.
/// Why:
///  One value whose two lines name both arrives with both or with neither,
///  and a path's bytes travel in that file rather than in an environment value.
const THE_WORK_VARIABLE: &str = "CLI_GIT_TEST_PID_NAMESPACE_WORK";

/// The subject the commit from inside the namespace is made with.
const THE_SUBJECT: &str = "from a namespace";

/// What:
///  Mount the procfs of this PID namespace at `/proc`,
///  as the restricted view `subset=pid` shows it.
/// Why:
///   Every process record the wrapper reads is a file of `/proc`,
///  and the numbers in it are this namespace's,
///  so this namespace's own procfs has to stand at that path before the commit runs.
///  The gate's container lets a user namespace mount this view and no full one:
///  podman overmounts parts of the container's `/proc`
///  (`/proc/sys` among them,
///  read-only),
///  so the kernel's visibility check refuses a full procfs mount there
///  (`proc(5)`,
///  "Mount restrictions",
///  and `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
///  A full instance is what this control asked for until 2026-11-29,
///  and the gate refused it in every run,
///  so the control passed without checking anything there.
fn mount_the_proc_of_this_pid_namespace() {
    let kind: std::ffi::CString =
        std::ffi::CString::new("proc").expect("a file system type holds no NUL");
    let target: std::ffi::CString = std::ffi::CString::new("/proc").expect("a path holds no NUL");
    let options: std::ffi::CString =
        std::ffi::CString::new("subset=pid").expect("a mount option holds no NUL");
    // SAFETY: all three values are NUL-terminated and outlive the call, and `mount` reads no other memory of ours.
    let mounted: libc::c_int = unsafe {
        libc::mount(
            std::ptr::null(),
            target.as_ptr(),
            kind.as_ptr(),
            0,
            options.as_ptr().cast(),
        )
    };
    assert_eq!(
        mounted,
        0,
        "the restricted procfs of this PID namespace mounts at {}: {}; \
         the kernel allows this view where it refuses a full procfs in a user namespace the mounter made \
         (`proc(5)`, \"Mount restrictions\")",
        target.to_string_lossy(),
        std::io::Error::last_os_error()
    );
}

/// What:
///  Assert that the `/proc` this process now reads is the restricted view of its own PID namespace.
/// Why:
///  The mount above could be a full procfs or no mount at all and the commit would still land,
///  so the state this control is about has to be proved and not assumed:
///  the view holds no `/proc/sys`,
///  and it numbers this process as the operating system does,
///  which is the one fact the wrapper's own process records rest on
///  (`holder_identity_parts_and_the_readers_own_facts`,
///  `check_procfs_view`).
fn assert_the_procfs_of_this_namespace_is_the_restricted_one() {
    assert!(
        std::fs::symlink_metadata("/proc/sys").is_err(),
        "the restricted view of a PID namespace holds no /proc/sys, so the files a commit would read there are absent \
         and not merely empty"
    );
    let stat: String =
        std::fs::read_to_string("/proc/self/stat").expect("this process's own record reads");
    let recorded: i64 = stat
        .split(' ')
        .next()
        .and_then(|field| {
            return field.parse::<i64>().ok();
        })
        .expect("the first field of /proc/self/stat is a process number");
    assert_eq!(
        recorded,
        i64::from(std::process::id()),
        "/proc/self/stat numbers this process as the operating system does, so the process records the commit \
         reads name the processes the commit started"
    );
}

/// What:
///  Whether `unshare` this run starts is there and may make the namespace the control needs,
///  and what it said when it may not.
/// Why:
///  A program that is not installed and a capability the kernel refuses are two facts,
///  and the refusal of either names one thing a person does next.
fn the_namespace_of_this_host(said: &mut String) -> bool {
    // What: the `unshare` probe, run under the bound the shared backstop names.
    // Why:  a program this harness starts that carries no line of its own must not hold the test binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probe = outputOfWithinBound(command, SHARED.backstop);
    // ```
    let mut command: Command = Command::new("unshare");
    command.args(NAMESPACE_SWITCHES).arg("/bin/true");
    let probe: Output =
        match output_of_within_bound(&mut command, super::supervisor_limits::SHARED.backstop) {
            Ok(ran) => ran,
            Err(error) => {
                said.push_str(format!("`unshare` could not be started: {error}").as_str());
                return false;
            }
        };
    if probe.status.success() {
        return true;
    }
    said.push_str(String::from_utf8_lossy(probe.stderr.as_slice()).trim());
    return false;
}

/// What:
///  Run the commit from inside a PID namespace of this run's own,
///  or answer that this host let no such namespace be made.
/// Why:
///  The client runs in the namespace,
///  with the restricted procfs mounted there,
///  while the fixture's service answers it from outside,
///  which is the side a person's commit service runs on.
///  The outer half is the child's own pass:
///  a child that ran nothing or failed makes this control fail,
///  so no run can report a namespace that never held its commit.
///
/// # Panics
///
/// When the host refuses an unprivileged user namespace and the run does not state that it has none,
/// and when the child the namespace runs fails or runs no test.
fn entered_a_pid_namespace(work: &Path) -> bool {
    let mut said: String = String::new();
    if !the_namespace_of_this_host(&mut said) {
        let acknowledged: bool = std::env::var_os(NO_USER_NAMESPACES_ACKNOWLEDGED_VARIABLE)
            .is_some_and(|value| {
                return !value.is_empty();
            });
        assert!(
            acknowledged,
            "the control needs an unprivileged user namespace and a PID namespace of its own, and this host allowed \
             neither: {said}; set {NO_USER_NAMESPACES_ACKNOWLEDGED_VARIABLE}=1 to state that this host has none"
        );
        eprintln!("USER NAMESPACE CONTROL NOT RUN: a_commit_from_a_pid_namespace_lands ({said})");
        return false;
    }
    let environment: [(&str, &OsStr); 2] = [
        (IN_THE_NAMESPACE_VARIABLE, OsStr::new("1")),
        (THE_WORK_VARIABLE, work.as_os_str()),
    ];
    let done: Output = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
        exact_test: "service_commit::a_commit_from_a_pid_namespace_lands",
        environment: environment.as_slice(),
        running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
            program: "unshare",
            arguments_before_the_test_binary: NAMESPACE_SWITCHES,
        }),
        ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
    });
    // What: the inner half's own error lines, printed here once it passed.
    // Why: a line written inside the namespace would otherwise die in this child's captured output,
    //  and the gate asks nextest for a passing test's output (`--success-output=final`).
    let inner_errors: String = String::from_utf8_lossy(done.stderr.as_slice())
        .trim()
        .to_string();
    if !inner_errors.is_empty() {
        eprintln!("{inner_errors}");
    }
    return true;
}

/// What:
///  The inner half:
///  put this namespace's own restricted procfs at `/proc`,
///  and make the commit the outer half prepared a repository for,
///  through the service that answers from outside this namespace.
/// Why:
///  The commit runs in this process's namespace,
///  and the wrapper's process records are read from the `/proc` this half mounts;
///  the repository and the runtime directory are the outer half's,
///  because the service that lands the commit must stay outside the namespace.
fn commit_from_inside_the_namespace() {
    mount_the_proc_of_this_pid_namespace();
    assert_the_procfs_of_this_namespace_is_the_restricted_one();
    // What: the identity this client would record for itself, as its own `/proc` answers for it.
    // Why: a view that holds no `/proc/sys/kernel/random/boot_id` is one whose boot ID cannot be named,
    //  so the client is the process whose own identity is unreadable here,
    //  and a commit from that client must land all the same.
    let identity: Result<String, monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::ProcessIdentityError> =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity();
    assert!(
        matches!(
            identity,
            Err(monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::ProcessIdentityError::BootUnavailable)
        ),
        "the client's own identity cannot name a boot ID here, because the restricted view holds no \
         /proc/sys/kernel/random/boot_id: {identity:?}"
    );
    // What: the repository and the service's runtime directory the outer half named, one per line.
    // Why: the lines are read as bytes, because a path need not be text,
    //  and a line that is not there is a value that half did not write, which this read refuses rather than guesses.
    use std::os::unix::ffi::OsStrExt;
    let written: Vec<u8> = std::fs::read(
        std::env::var_os(THE_WORK_VARIABLE).expect("the outer half names the file it worked in"),
    )
    .expect("the work file the outer half wrote reads");
    let mut lines = written.split(|byte| {
        return *byte == b'\n';
    });
    let first: &[u8] = lines.next().expect("the first line is the repository");
    let second: &[u8] = lines
        .next()
        .expect("the second line is the runtime directory");
    let repo: PathBuf = PathBuf::from(OsStr::from_bytes(first));
    let runtime: PathBuf = PathBuf::from(OsStr::from_bytes(second));
    // What: the fixture this half's wrapper link and environment come from.
    // Why: the outer half's fixture is named for the process that made it,
    //  so this half makes its own under its own name and never writes the outer half's tree.
    let fixture: Fixture = fixture("service-pidns-commit");
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "-m", THE_SUBJECT, "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    let ran: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    let stderr: String = String::from_utf8_lossy(ran.stderr.as_slice()).into_owned();
    assert!(
        ran.status.success(),
        "the commit made inside the PID namespace lands: status {:?}, stdout {:?}, stderr {stderr:?}",
        ran.status,
        String::from_utf8_lossy(ran.stdout.as_slice())
    );
    // What: the one line a passing run of this control leaves, so a log says the body ran and where.
    // Why: the gate asks nextest for a passing test's output (`--success-output=final`), and a control that
    //  skipped prints `NAMESPACE CONTROL NOT RUN` instead;
    //  a log holding this line and no such line is one where the commit from the namespace was asserted.
    eprintln!(
        "PID NAMESPACE CONTROL RAN: the commit client read /proc as subset=pid of its own PID namespace, its own \
         identity named no boot ID, and its commit landed through the service outside the namespace"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit made from inside a PID namespace of its own,
///  with the restricted procfs that namespace may mount,
///  reaches the commit service and lands.
/// Why:
///  Nothing about a commit depends on process ids:
///  the client's own record of itself comes from the `/proc` it sees,
///  and the service that lands the commit matches no process number of the client's.
///  That `/proc` is the restricted view `subset=pid`:
///  the process directories of this namespace and their files,
///  and nothing else.
///  It holds no `/proc/sys`,
///  no `/proc/locks`,
///  and no `/proc/stat`,
///  `/proc/meminfo` or `/proc/loadavg` of any namespace,
///  and its `/proc/<pid>` entries are this namespace's and no other's.
///  This namespace's client reads its own records and those of the processes it starts there,
///  and nothing of any other namespace.
///  That view is what the gate's container lets a control mount
///  (`doc/how-to-write-this-packages-code-and-tests.md`,
///  "A control that wants a namespace of its own holds in the gate's container"),
///  and this is the state a commit meets where the client's procfs is its namespace's alone.
///  The service answers from outside the namespace,
///  as the commit service of a container's repository answers from the host side of its socket.
///
/// What this proves here:
///  The client made the commit with every process record it read taken from that restricted view,
///  the service landed it,
///  and the branch moved to the commit with a clean worktree.
///  What the missing files cost this client is asserted beside the commit,
///  so the claim is about the client this control ran:
///  its own identity has no boot ID to name,
///  because `/proc/sys` is not there (measured 2026-11-29 with `strace` on this host:
///  `/proc/sys/kernel/random/boot_id` answers `ENOENT`),
///  and `service_index_identity::own_identity` answers `BootUnavailable` as a result;
///  a record it cannot write is one it leaves alone,
///  so the client writes no holder record of itself
///  (`lock_holder_records::record_this_process`).
///  The figures its host reading would take are absent the same way,
///  and a figure a reader cannot read is no bound
///  (`runtime_limits`).
///
/// Limits:
///  The service is this host's and reads this host's procfs,
///  not a container's,
///  so only the client's side of the commit is restricted here.
///  A full procfs of the namespace is not tested:
///  the gate's container refuses that mount
///  (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
///  A container's own `/proc` holds more than this view:
///  `/proc/sys` and `/proc/meminfo` of the container are there.
///  So this control proves a commit that lands with less than a container gives it,
///  apart from the `/proc/locks` a commit meets when another process holds the lock,
///  which this control's commit does not meet.
#[test]
fn a_commit_from_a_pid_namespace_lands() {
    if std::env::var_os(IN_THE_NAMESPACE_VARIABLE).is_some() {
        commit_from_inside_the_namespace();
        return;
    }
    // What: the run's own statement that this control ran outside the container which reads it, which is the gate's suite
    //       image.
    // Why: that image's engine lays files over parts of the container's `/proc`, so the kernel refuses the procfs the
    //      child would mount; the gate runs this control on the machine itself and states the place. The inner half above
    //      is read first, so a child that is in the namespace still runs its work whichever value this variable holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theRunStatesThisControlRanElsewhere(THE_COMMIT_CONTROL)) return;
    // ```
    if the_run_states_this_control_ran_elsewhere(THE_COMMIT_CONTROL) {
        return;
    }
    let fixture: Fixture = fixture("service-pidns");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), "base\nnamespaced\n").expect("edit");
    let name: String = format!("pidns-{}", std::process::id());
    // What: the file the inner half reads its two lines from.
    // Why: a repository's or a runtime directory's bytes need not be UTF-8,
    //  and a fixture's path is this half's to name, so neither travels as a variable's value.
    use std::os::unix::ffi::OsStrExt;
    let runtime: PathBuf = runtime_for(name.as_str());
    let mut written: Vec<u8> = Vec::new();
    for line in [repo.as_os_str().as_bytes(), runtime.as_os_str().as_bytes()] {
        written.extend_from_slice(line);
        written.push(b'\n');
    }
    let work: PathBuf = fixture.root.join("pid-namespace-work");
    std::fs::write(work.as_path(), written.as_slice()).expect("the work file this half writes");
    // The service runs here, outside the namespace the commit is made in, until this half ends it.
    let mut service: Running = start(&fixture, name.as_str());
    let entered: bool = entered_a_pid_namespace(work.as_path());
    let _killed = service.kill();
    // What: the services are ended and reaped as this value goes: `Running`'s own `Drop` kills each child and reaps it
    //       under `PATIENCE`.
    // Why:  a control that ends here leaves no service running, and the bound of that reap is the type's own rather than a
    //       line of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(service);   // its Drop kills and reaps every child under PATIENCE
    // ```
    drop(service);
    if !entered {
        remove_settled(&fixture);
        return;
    }
    assert_eq!(
        query(&fixture, &repo, &["log", "-1", "--format=%s"]),
        THE_SUBJECT,
        "the commit made inside the namespace is the branch's tip"
    );
    assert_eq!(
        query(&fixture, &repo, &["status", "--short"]),
        "",
        "the worktree is clean after it"
    );
    // What: the one finished batch the service that answered the commit leaves in the fixture's journal.
    // Why: it is the file proof that the commit reached the service, and not some other writer.
    let finished: usize = std::fs::read_dir(fixture.root.join("journal"))
        .expect("journal")
        .flatten()
        .filter(|entry| {
            return entry.path().extension().is_some_and(|extension| {
                return extension
                    == git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
            });
        })
        .count();
    assert_eq!(
        finished, 1,
        "the service landed it: one finished batch in its journal"
    );
    remove_settled(&fixture);
}

/// Issue 1770:
/// a scoped commit with an unrelated tracked LFS asset that is stat-dirty lands,
/// and no temporary path is printed.
/// Needs the real `git-lfs`;
/// without it the control says so and stops,
/// and a run that states the program must be there fails it instead.
#[test]
fn a_scoped_commit_beside_a_stat_dirty_lfs_asset_lands_through_the_service() {
    let Some(program) = super::real_git_lfs_the_run_requires::required(
        "the scoped commit beside a stat-dirty LFS asset",
    ) else {
        return;
    };
    // The program's own folder, which the commit's `PATH` names so the LFS filter finds the program there.
    let lfs: PathBuf = program
        .parent()
        .expect("a program has a folder")
        .to_path_buf();
    let fixture: Fixture = fixture("service-lfs");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    git_with_lfs(
        &fixture,
        &repo,
        lfs.as_path(),
        &["lfs", "install", "--local", "--skip-repo"],
    );
    std::fs::write(
        repo.join(".gitattributes"),
        "*.bin filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("attributes");
    std::fs::write(repo.join("asset.bin"), vec![7u8; 4 << 20]).expect("asset");
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git_with_lfs(
        &fixture,
        &repo,
        lfs.as_path(),
        &["add", ".gitattributes", "asset.bin", "a.txt"],
    );
    git_with_lfs(
        &fixture,
        &repo,
        lfs.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let later: std::time::SystemTime = std::time::SystemTime::now() + Duration::from_secs(5);
    std::fs::File::options()
        .write(true)
        .open(repo.join("asset.bin"))
        .expect("asset")
        .set_modified(later)
        .expect("touch");
    std::fs::write(repo.join("a.txt"), "base\nscoped\n").expect("edit");
    let name: String = format!("lfs-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let mut command: Command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--quiet", "-m", "scoped", "--", "a.txt"],
    );
    let path: String = command
        .get_envs()
        .find(|(key, _)| {
            return *key == "PATH";
        })
        .and_then(|(_, value)| {
            return value.map(|set| {
                return set.to_string_lossy().into_owned();
            });
        })
        .unwrap_or_default();
    command
        .env("PATH", format!("{path}:{}", lfs.display()))
        .env("XDG_RUNTIME_DIR", runtime_for(name.as_str()));
    let ran: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    let stderr: String = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(ran.status.success(), "{stderr}");
    assert!(
        !stderr.contains("lfs/tmp") && !stderr.contains("Error cleaning"),
        "{stderr}"
    );
    assert_eq!(
        query(&fixture, &repo, &["log", "-1", "--format=%s"]),
        "scoped"
    );
    let _killed = service.kill();
    // What: the services are ended and reaped as this value goes: `Running`'s own `Drop` kills each child and reaps it
    //       under `PATIENCE`.
    // Why:  a control that ends here leaves no service running, and the bound of that reap is the type's own rather than a
    //       line of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(service);   // its Drop kills and reaps every child under PATIENCE
    // ```
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  An amend of a commit a replace ref stands for lands with the parents Git reads,
///  in a files-backend repository and in a reftable one.
/// Why:
///   A reftable repository keeps `refs/replace/<name>` in its tables,
///  and the object reader the landing asks for the amended commit's parents scans
///  `refs/replace` and `packed-refs` only:
///  it answered the replaced commit's own parents while Git answers the replacement's,
///  so the amend built and landed a commit on a parent Git does not name.
///  The files-backend arm is the control that the difference is the ref store:
///  there the reader declines the database and Git's answer is used.
///  A linked worktree of the reftable repository is the third arm:
///  its replace ref reaches it through the common directory the reader declines.
#[test]
fn an_amend_of_a_replaced_commit_lands_with_gits_parents() {
    let fixture: Fixture = fixture("service-amend-replaced");
    let arms: [(&str, &[&str]); 2] = [("files", &[]), ("reftable", &["--ref-format=reftable"])];
    let mut repos: Vec<PathBuf> = Vec::new();
    for (arm, format) in arms {
        let repo: PathBuf = fixture.root.join(arm);
        std::fs::create_dir(repo.as_path()).expect("repository directory");
        let mut init: Vec<&str> = vec!["init", "--quiet", "--initial-branch=main"];
        init.extend_from_slice(format);
        git(&fixture, repo.as_path(), init.as_slice());
        std::fs::write(repo.join("a.txt"), "one\n").expect("a");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=first"],
        );
        std::fs::write(repo.join("a.txt"), "two\n").expect("a");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=second"],
        );
        let head: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        // A replacement commit with the head's tree and no parent, so Git gives the amended commit no parent either.
        let tree: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
        let replacement: String = query(
            &fixture,
            repo.as_path(),
            &["commit-tree", tree.as_str(), "-m", "replacement"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["replace", head.as_str(), replacement.as_str()],
        );
        // Positive control: Git answers the replacement, which stands on no parent.
        assert_eq!(
            query(
                &fixture,
                repo.as_path(),
                &["rev-list", "--parents", "--max-count=1", head.as_str()]
            ),
            head,
            "{arm}: Git reads the replacement's parents"
        );
        repos.push(repo);
    }
    // A linked worktree of the reftable repository reads the same replace ref through its common directory,
    // and its own Git directory is served before the service scans the fixture for the repositories it serves.
    let linked: PathBuf = fixture.root.join("reftable-linked");
    git(
        &fixture,
        repos[1].as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("UTF-8"),
            "-b",
            "topic",
        ],
    );
    let name: String = format!("amend-replaced-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    for (index, (arm, _format)) in arms.iter().enumerate() {
        let repo: &PathBuf = &repos[index];
        let before: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        std::fs::write(repo.join("a.txt"), "three\n").expect("a");
        let served: Output = through_service(
            &fixture,
            repo.as_path(),
            name.as_str(),
            &["commit", "--amend", "--message=amended", "--", "a.txt"],
        );
        assert!(
            served.status.success(),
            "{arm}: {}",
            String::from_utf8_lossy(&served.stderr)
        );
        let landed: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        assert_ne!(
            landed, before,
            "{arm}: the branch moved to the amended commit"
        );
        assert_eq!(
            query(
                &fixture,
                repo.as_path(),
                &["rev-list", "--parents", "--max-count=1", landed.as_str()]
            ),
            landed,
            "{arm}: the amended commit stands on the parents Git reads, which are none"
        );
    }
    // The control for the linked arm: Git reads the replacement's parents there as well.
    let linked_before: String = query(&fixture, linked.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        query(
            &fixture,
            linked.as_path(),
            &[
                "rev-list",
                "--parents",
                "--max-count=1",
                linked_before.as_str()
            ]
        ),
        linked_before,
        "linked: Git reads the replacement's parents in a linked worktree too"
    );
    std::fs::write(linked.join("a.txt"), "four\n").expect("a");
    let served: Output = through_service(
        &fixture,
        linked.as_path(),
        name.as_str(),
        &["commit", "--amend", "--message=amended", "--", "a.txt"],
    );
    assert!(
        served.status.success(),
        "linked: {}",
        String::from_utf8_lossy(&served.stderr)
    );
    let landed: String = query(&fixture, linked.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(
        query(
            &fixture,
            linked.as_path(),
            &["rev-list", "--parents", "--max-count=1", landed.as_str()]
        ),
        landed,
        "linked: the amended commit stands on the parents Git reads, which are none"
    );
    let _killed = service.kill();
    // What: the services are ended and reaped as this value goes: `Running`'s own `Drop` kills each child and reaps it
    //       under `PATIENCE`.
    // Why:  a control that ends here leaves no service running, and the bound of that reap is the type's own rather than a
    //       line of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(service);   // its Drop kills and reaps every child under PATIENCE
    // ```
    drop(service);
    remove_settled(&fixture);
}

/// The same settings as a *service* is given them,
/// each with a value that moves what the service's Git reads.
/// Why:
///  A `files://` payload store names the whole ref store of the command,
/// and a store that holds only a branch and a replacement is read by Git for `cat-file` and not for the branch;
///  a reftable store that holds no reference at all is the shape the service fails on,
/// which is what Git does under it.
const SETTINGS_ONLY_A_SERVICE_SEES: &[(&str, &str)] = &[
    ("GIT_REFERENCE_BACKEND", "reftable"),
    ("GIT_REPLACE_REF_BASE", "refs/probe/"),
    ("GIT_OBJECT_DIRECTORY", "emptystore"),
    ("GIT_ALTERNATE_OBJECT_DIRECTORIES", "emptystore"),
];

/// The value Git is given when a control needs a variable that moves nothing:
/// a name Git reads and the fixture's empty environment already honours.
const A_SETTING_THAT_MOVES_NOTHING: (&str, &str) = ("GIT_ATTR_NOSYSTEM", "1");

/// A repository of two commits with an edit staged for an amend,
/// and the store or the replacement base `variable` names written under `value`.
/// Why:
///  The setting has to move what Git answers for the base,
/// or the control proves nothing:
///  a replacement that stands on no parent makes an amended commit stand on none,
///  an empty object store makes Git find no base at all,
///  and a base moved into the alternate store is found only through it.
fn a_repository_a_setting_moves(
    fixture: &Fixture,
    repo: &Path,
    variable: &str,
    value: &str,
) {
    std::fs::create_dir(repo).expect("repository directory");
    git(fixture, repo, &["init", "--quiet", "--initial-branch=main"]);
    git(
        fixture,
        repo,
        &["commit", "--quiet", "--allow-empty", "--message=root"],
    );
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    git(fixture, repo, &["add", "--", "a.txt"]);
    git(fixture, repo, &["commit", "--quiet", "--message=base"]);
    let base: String = query(fixture, repo, &["rev-parse", "HEAD"]);
    let tree: String = query(fixture, repo, &["rev-parse", "HEAD^{tree}"]);
    let replacement: String = query(
        fixture,
        repo,
        &["commit-tree", tree.as_str(), "-m", "replacement"],
    );
    match variable {
        // Git resolves a relative payload against the common directory, so the store stands beside `config`.
        "GIT_REFERENCE_BACKEND" if value.starts_with("files://") => {
            let store: PathBuf = repo.join(".git").join(value.trim_start_matches("files://"));
            std::fs::create_dir_all(store.join("refs/replace")).expect("store");
            std::fs::create_dir_all(store.join("refs/heads")).expect("the store's branches");
            // The branch the amend moves, so the store can answer for `HEAD` as a whole ref store does.
            std::fs::write(store.join("refs/heads/main"), format!("{base}\n"))
                .expect("the branch in the store");
            std::fs::write(
                store.join("refs/replace").join(base.as_str()),
                format!("{replacement}\n"),
            )
            .expect("the replacement ref");
        }
        "GIT_REPLACE_REF_BASE" => {
            std::fs::create_dir_all(repo.join(".git").join(value)).expect("the named base");
            std::fs::write(
                repo.join(".git").join(value).join(base.as_str()),
                format!("{replacement}\n"),
            )
            .expect("the replacement ref");
        }
        // The alternate store holds the base commit alone, so only a read through it finds the base.
        "GIT_ALTERNATE_OBJECT_DIRECTORIES" => {
            let store: PathBuf = repo.join(value);
            std::fs::create_dir_all(store.join(&base[..2])).expect("the named store");
            std::fs::rename(
                repo.join(".git/objects").join(&base[..2]).join(&base[2..]),
                store.join(&base[..2]).join(&base[2..]),
            )
            .expect("the move");
        }
        _ => {
            std::fs::create_dir_all(repo.join(value)).expect("the named store");
        }
    }
    std::fs::write(repo.join("a.txt"), "two\n").expect("edit");
    git(fixture, repo, &["add", "--", "a.txt"]);
}

/// One real Git run in a fixture with `held` given to it,
/// bounded as every fixture Git run is.
fn git_holding(
    fixture: &Fixture,
    repo: &Path,
    held: &[(&str, &str)],
    arguments: &[&str],
) -> Output {
    let bound: &str = crate::support_program_names_and_time_bound::NATIVE_GIT_BOUND_SECONDS;
    let mut command: Command = crate::support_native_git_command::native_git_bound(fixture, bound);
    for (name, value) in held {
        command.env(name, value);
    }
    command.args(arguments);
    return crate::support_native_git_command::native_git_output(
        fixture,
        &mut command,
        repo,
        bound,
    );
}

/// What:
///  A merge concluded in a repository whose objects stand where `GIT_OBJECT_STORAGE_FORMAT` says lands with both of
///  its parents and the reflog row Git writes for a merge.
/// Why:
///  No file of the repository names that store,
///  so only the variable tells the service that `objects` in the common directory is not where Git reads.
/// The payload is absolute:
///  Git resolves a relative one against the common directory of whatever repository a command runs in,
///  the hidden copy a commit is prepared in included,
///  which holds no such folder.
/// Gotcha:
///  Git reads the variable from 2.98 on;
///  an older one is told apart and the control says it did not run.
#[test]
fn a_merge_commit_keeps_its_parents_where_a_variable_moves_the_objects() {
    let fixture: Fixture = fixture("moved-objects-by-variable");
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    let release: Option<(u64, u64, u64)> =
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::parse_git_version(
            query(&fixture, repo.as_path(), &["--version"]).as_bytes(),
        );
    if release.expect("a release number") < (2, 98, 0) {
        println!(
            "GIT CONTROL NOT RUN: Git {release:?} does not know GIT_OBJECT_STORAGE_FORMAT, which 2.98.0 added"
        );
        return;
    }
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    for (branch, file_name) in [("main", "a.txt"), ("side", "b.txt"), ("main", "c.txt")] {
        if branch == "side" {
            git(
                &fixture,
                repo.as_path(),
                &["switch", "--quiet", "--create", "side"],
            );
        }
        std::fs::write(repo.join(file_name), "one\n").expect("a file");
        git(&fixture, repo.as_path(), &["add", "--", file_name]);
        let message: String = format!("--message={file_name}");
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", message.as_str()],
        );
        if branch == "side" {
            git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
        }
    }
    let ours: String = query(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let theirs: String = query(&fixture, repo.as_path(), &["rev-parse", "side"]);
    git(
        &fixture,
        repo.as_path(),
        &["merge", "--quiet", "--no-commit", "--no-ff", "side"],
    );
    let git_dir: PathBuf = repo.join(".git");
    std::fs::rename(git_dir.join("objects"), git_dir.join("moved-objects"))
        .expect("move the objects");
    std::fs::create_dir(git_dir.join("objects")).expect("the empty usual folder");
    let payload: String = format!("files://{}", git_dir.join("moved-objects").display());
    let moved: (&str, &str) = ("GIT_OBJECT_STORAGE_FORMAT", payload.as_str());
    fixture
        .service_environment
        .lock()
        .expect("the service environment")
        .push((OsString::from(moved.0), OsString::from(moved.1)));
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, git_dir.as_path());
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=merged under the variable"],
    );
    command.env("XDG_RUNTIME_DIR", &service.runtime);
    command.env(moved.0, moved.1);
    let served: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    let said: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert!(served.status.success(), "the merge lands: {said}");
    let parents: String = text_of(git_holding(
        &fixture,
        repo.as_path(),
        &[moved],
        &["show", "--no-patch", "--format=%P", "HEAD"],
    ));
    assert_eq!(parents, format!("{ours} {theirs}"), "{said}");
    let row: String = text_of(git_holding(
        &fixture,
        repo.as_path(),
        &[moved],
        &["reflog", "show", "--max-count=1", "--format=%gs", "main"],
    ));
    assert_eq!(row, "commit (merge): merged under the variable", "{said}");
}

/// What:
///  A setting given to the service and not to the client lands as Git reads it,
///  or leaves the branch alone where Git cannot read the base either.
/// Why:
///  The service's own Git children inherit its environment,
///  so a replacement base it holds makes the amend stand on the parents Git reads,
///  and a store it names is what the landing asks;
///  a service that answered from its own reading while Git read elsewhere would be the wrong answer.
///  The answer is kept right by two doors together:
/// `history_is_plain` lists the variables,
/// so the landing leaves the parents to Git,
/// and the reader declines them,
/// so a landing that read in process asks Git too.
///  This control is therefore red only with both doors closed,
///  while at the unit level each door is isolated for the same variable by `main`'s own controls
///  (`every_setting_that_changes_the_history_git_shows_sends_the_checks_to_rev_list` and
///  `an_environment_that_moves_the_replacement_base_declines_the_database`);
///  `a_graft_file_the_service_names_lands_as_git_reads_it` and
///  `a_replace_ref_keeps_the_amendment_on_the_parents_git_reads` hold one door each.
#[test]
fn a_setting_only_the_service_sees_lands_as_git_reads_it() {
    for (variable, value) in SETTINGS_ONLY_A_SERVICE_SEES {
        let fixture: Fixture = fixture(format!("service-setting-{variable}").as_str());
        let repo: PathBuf = fixture.root.join("repo");
        a_repository_a_setting_moves(&fixture, repo.as_path(), variable, value);
        let base: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        // Git's own answers taken before the commit runs: whether the command could prepare this base at all, and what the
        // service's Git reads for it.
        let plain_read: Output = git_holding(
            &fixture,
            repo.as_path(),
            &[A_SETTING_THAT_MOVES_NOTHING],
            &["cat-file", "commit", base.as_str()],
        );
        let under_read: Output = git_holding(
            &fixture,
            repo.as_path(),
            &[(variable, value)],
            &["cat-file", "commit", base.as_str()],
        );
        {
            let mut environment = fixture
                .service_environment
                .lock()
                .expect("the service environment");
            environment.push((OsString::from(variable), OsString::from(value)));
        }
        let service: FixtureService = start_fixture_service(&fixture);
        service.serve(&fixture, repo.join(".git").as_path());
        let mut command: Command = wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--amend", "--message=amended", "--", "a.txt"],
        );
        command.env("XDG_RUNTIME_DIR", &service.runtime);
        let served: Output = output_of_within_bound(&mut command, commit_ceiling())
            .expect("the wrapped commit runs");
        let said: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
        let under_head: Output = git_holding(
            &fixture,
            repo.as_path(),
            &[(variable, value)],
            &["rev-parse", "HEAD"],
        );
        if plain_read.status.success() && under_read.status.success() && under_head.status.success()
        {
            assert!(
                served.status.success(),
                "{variable}: Git reads the base under the setting: {said}"
            );
            let landed: String = String::from_utf8_lossy(under_head.stdout.as_slice())
                .trim()
                .to_string();
            assert_ne!(
                landed, base,
                "{variable}: the branch moved to the amended commit"
            );
            let parents: Vec<String> = String::from_utf8_lossy(under_read.stdout.as_slice())
                .lines()
                .filter_map(|line| {
                    return line.strip_prefix("parent ").map(str::to_string);
                })
                .collect();
            let expected: String = std::iter::once(landed.clone())
                .chain(parents)
                .collect::<Vec<String>>()
                .join(" ");
            assert_eq!(
                query(
                    &fixture,
                    repo.as_path(),
                    &["rev-list", "--parents", "--max-count=1", landed.as_str()]
                ),
                expected,
                "{variable}: the amended commit stands on the parents Git reads under the setting"
            );
        } else {
            assert!(
                !served.status.success(),
                "{variable}: Git cannot read the base under the setting either (plain {:?}, under {:?}, head {:?}): {said}",
                plain_read.status.code(),
                under_read.status.code(),
                under_head.status.code()
            );
            assert_eq!(
                query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
                base,
                "{variable}: nothing landed"
            );
        }
        remove_settled(&fixture);
    }
}

/// The paths one environment row works in.
struct RowPaths {
    /// The repository the row commits in.
    repo: PathBuf,
    /// Its object store.
    objects: PathBuf,
    /// The directory the row's alternate reads are given.
    cache: PathBuf,
}

/// The paths of the row `fixture` and `repo` belong to.
fn row_paths(
    fixture: &Fixture,
    repo: &Path,
) -> RowPaths {
    return RowPaths {
        repo: repo.to_path_buf(),
        objects: repo.join(".git/objects"),
        cache: fixture.root.join("cache"),
    };
}

/// Nothing held by the process this is asked of.
fn nothing_held(_paths: &RowPaths) -> Vec<(&'static str, String)> {
    return Vec::new();
}

/// The repository's own object store,
/// as Git reads it when told nothing.
fn the_object_store_in_use(paths: &RowPaths) -> Vec<(&'static str, String)> {
    return vec![("GIT_OBJECT_DIRECTORY", paths.objects.display().to_string())];
}

/// The same store,
/// spelled the way the worktree's own pathspecs would spell it.
fn the_object_store_in_use_spelled_relatively(_paths: &RowPaths) -> Vec<(&'static str, String)> {
    return vec![("GIT_OBJECT_DIRECTORY", String::from(".git/objects"))];
}

/// An empty directory beside the repository,
/// as a cache a CI job would name.
fn an_empty_cache_directory(paths: &RowPaths) -> Vec<(&'static str, String)> {
    return vec![(
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        paths.cache.display().to_string(),
    )];
}

/// The repository's own store as an alternate,
/// which adds no object at all.
fn the_object_store_as_an_alternate(paths: &RowPaths) -> Vec<(&'static str, String)> {
    return vec![(
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        paths.objects.display().to_string(),
    )];
}

/// A base of replacement refs with nothing under it.
fn a_replacement_base_with_nothing_under_it(_paths: &RowPaths) -> Vec<(&'static str, String)> {
    return vec![("GIT_REPLACE_REF_BASE", String::from("refs/probe/"))];
}

/// The reference store the repository already keeps,
/// named for the command.
fn the_ref_store_the_repository_already_keeps(_paths: &RowPaths) -> Vec<(&'static str, String)> {
    return vec![("GIT_REFERENCE_BACKEND", String::from("reftable"))];
}

/// A row that changes nothing before the commit.
fn nothing_to_prepare(
    _fixture: &Fixture,
    _paths: &RowPaths,
) {
}

/// Move every loose object of the base history into the row's cache directory,
/// as a repository whose history only the alternate lets Git read.
fn move_the_history_into_the_cache(
    _fixture: &Fixture,
    paths: &RowPaths,
) {
    std::fs::create_dir_all(paths.cache.as_path()).expect("the cache directory");
    for entry in std::fs::read_dir(paths.objects.as_path())
        .expect("the object store")
        .flatten()
    {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let a_fan_out: bool = name.len() == 2
            && name.bytes().all(|byte| {
                return byte.is_ascii_hexdigit();
            });
        if a_fan_out {
            std::fs::rename(entry.path(), paths.cache.join(name.as_str())).expect("the move");
        }
    }
}

/// Put a replacement that stands on no parent under the base's name in the row's replacement base.
fn put_a_parentless_replacement_under_the_base(
    fixture: &Fixture,
    paths: &RowPaths,
) {
    let base: String = query(fixture, paths.repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = query(fixture, paths.repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let replacement: String = query(
        fixture,
        paths.repo.as_path(),
        &["commit-tree", tree.as_str(), "-m", "replacement"],
    );
    std::fs::create_dir_all(paths.repo.join(".git/refs/probe")).expect("the named base");
    std::fs::write(
        paths.repo.join(".git/refs/probe").join(base.as_str()),
        format!("{replacement}\n"),
    )
    .expect("the replacement ref");
}

/// One environment row:
/// what the command's own environment holds,
/// what the service's holds,
/// what the row does first,
/// and whether its commit is an amend.
struct AnEnvironmentRow {
    /// What the row is called here.
    name: &'static str,
    /// Whether the repository keeps its references in reftable tables.
    reftable: bool,
    /// The variables the command's own environment is given.
    command: fn(&RowPaths) -> Vec<(&'static str, String)>,
    /// The variables the service's environment is given.
    service: fn(&RowPaths) -> Vec<(&'static str, String)>,
    /// What the row does to the repository before the commit.
    prepare: fn(&Fixture, &RowPaths),
    /// Whether the commit is an amend.
    amend: bool,
}

/// The environment rows this control lists,
/// in which `main` lands the right commit,
/// each named for what it holds.
/// Why:
///  A value that names what the repository already uses,
///  an empty cache directory,
///  a replacement base with nothing under it,
///  a reftable store naming what it is,
///  and an effective setting the service holds too are all cases `main` lands,
///  and a commit refusal this branch once held refused every one of them.
fn rows_of_the_environment() -> Vec<AnEnvironmentRow> {
    return vec![
        AnEnvironmentRow {
            name: "r01 the object store in use",
            reftable: false,
            command: the_object_store_in_use,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r02 the object store in use, held by the service too",
            reftable: false,
            command: the_object_store_in_use,
            service: the_object_store_in_use,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r03 the object store in use, spelled relatively",
            reftable: false,
            command: the_object_store_in_use_spelled_relatively,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r04 the object store in use, a reftable repository",
            reftable: true,
            command: the_object_store_in_use,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r10 an empty cache directory",
            reftable: false,
            command: an_empty_cache_directory,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r11 an empty cache directory, held by the service too",
            reftable: false,
            command: an_empty_cache_directory,
            service: an_empty_cache_directory,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r12 the object store as an alternate",
            reftable: false,
            command: the_object_store_as_an_alternate,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r13 the history in the alternate, held by the service too",
            reftable: false,
            command: an_empty_cache_directory,
            service: an_empty_cache_directory,
            prepare: move_the_history_into_the_cache,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r14 a parentless replacement under the base, held by the service too",
            reftable: false,
            command: a_replacement_base_with_nothing_under_it,
            service: a_replacement_base_with_nothing_under_it,
            prepare: put_a_parentless_replacement_under_the_base,
            amend: true,
        },
        AnEnvironmentRow {
            name: "r21 a replacement base with nothing under it",
            reftable: false,
            command: a_replacement_base_with_nothing_under_it,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r22 a replacement base with nothing under it, held by the service too",
            reftable: false,
            command: a_replacement_base_with_nothing_under_it,
            service: a_replacement_base_with_nothing_under_it,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r31 a reftable store naming what it is",
            reftable: true,
            command: the_ref_store_the_repository_already_keeps,
            service: nothing_held,
            prepare: nothing_to_prepare,
            amend: false,
        },
        AnEnvironmentRow {
            name: "r32 a reftable store naming what it is, held by the service too",
            reftable: true,
            command: the_ref_store_the_repository_already_keeps,
            service: the_ref_store_the_repository_already_keeps,
            prepare: nothing_to_prepare,
            amend: false,
        },
    ];
}

/// What:
///  Every row of the list above,
/// in which `main` lands the right commit,
/// still lands it,
///  with the parents Git reads and a whole commit,
///  and every row that does not is named in one failure.
/// Why:
///  A commit refusal this branch once held refused these rows,
/// and the merge bar is that a branch may not make anything `main` does well worse:
///  a value that names what the repository already uses,
/// an empty cache directory,
/// a replacement base with nothing under it,
/// a reftable store naming what it is,
/// and an effective setting the service holds too are all cases `main` lands.
///  Each row has a fixture and a commit service of its own,
/// and a row that fails is collected rather than thrown,
/// so a regression names every row it breaks and not only the first of a variable.
#[test]
fn a_setting_the_command_or_the_service_holds_still_lands() {
    let rows: Vec<AnEnvironmentRow> = rows_of_the_environment();
    let mut failures: Vec<String> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if let Err(why) = one_row_lands(index, row) {
            failures.push(why);
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} rows do not land as they do on main:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

/// What:
///  One row:
/// a fixture,
///  a commit service with what the row gives it,
///  the command with what the row gives it,
///  and the checks the row must pass.
/// Why:
///  A row that cannot be prepared (a fixture that does not build) is reported with its own name like one that fails a
///  check,
/// so the collection above names it too.
///
/// # Errors
///
/// The row's name and what it did not do,
/// in words.
fn one_row_lands(
    index: usize,
    row: &AnEnvironmentRow,
) -> Result<(), String> {
    let fixture: Fixture = fixture(format!("environment-row-{index}").as_str());
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    let mut init: Vec<&str> = vec!["init", "--quiet", "--initial-branch=main"];
    if row.reftable {
        init.push("--ref-format=reftable");
    }
    git(&fixture, repo.as_path(), init.as_slice());
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=root"],
    );
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let paths: RowPaths = row_paths(&fixture, repo.as_path());
    std::fs::create_dir_all(paths.cache.as_path()).expect("the directory the row names");
    (row.prepare)(&fixture, &paths);
    let base: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let held_by_the_command: Vec<(&'static str, String)> = (row.command)(&paths);
    {
        let mut environment = fixture
            .service_environment
            .lock()
            .expect("the service environment");
        for (name, value) in (row.service)(&paths) {
            environment.push((OsString::from(name), OsString::from(value)));
        }
    }
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    std::fs::write(repo.join("a.txt"), "two\n").expect("edit");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    let arguments: &[&str] = match row.amend {
        true => &[
            "commit",
            "--quiet",
            "--amend",
            "--message=amended",
            "--",
            "a.txt",
        ],
        false => &["commit", "--quiet", "--message=under test", "--", "a.txt"],
    };
    let mut command: Command = wrapped_commit(&fixture, repo.as_path(), arguments);
    command.env("XDG_RUNTIME_DIR", &service.runtime);
    for (name, value) in &held_by_the_command {
        command.env(name, value);
    }
    let served: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    let said: String = String::from_utf8_lossy(served.stderr.as_slice())
        .trim_end()
        .to_owned();
    let answer: Result<(), String> = (|| {
        if served.status.code() != Some(0) {
            return Err(format!(
                "it lands on main and it exited {:?}: {said}",
                served.status.code()
            ));
        }
        // What Git reads for the commit under the same environment, and what the landing made of it.
        let judging: Vec<(&str, &str)> = held_by_the_command
            .iter()
            .map(|(name, value)| {
                return (*name, value.as_str());
            })
            .collect();
        let landed: String = text_of(git_holding(
            &fixture,
            repo.as_path(),
            judging.as_slice(),
            &["rev-parse", "HEAD"],
        ));
        if landed == base {
            return Err(String::from("the branch did not move"));
        }
        let expected: String = match row.amend {
            true => landed.clone(),
            false => format!("{landed} {base}"),
        };
        let parents: String = text_of(git_holding(
            &fixture,
            repo.as_path(),
            judging.as_slice(),
            &["rev-list", "--parents", "--max-count=1", landed.as_str()],
        ));
        if parents != expected {
            return Err(format!("it stands on {parents} where Git reads {expected}"));
        }
        let whole: Output = git_holding(
            &fixture,
            repo.as_path(),
            judging.as_slice(),
            &["fsck", "--no-progress"],
        );
        if !whole.status.success() {
            return Err(format!(
                "Git does not find every object it names: {}",
                String::from_utf8_lossy(whole.stderr.as_slice()).trim_end()
            ));
        }
        let status: String = text_of(git_holding(
            &fixture,
            repo.as_path(),
            judging.as_slice(),
            &["status", "--porcelain"],
        ));
        if !status.is_empty() {
            return Err(format!("the worktree is not clean: {status}"));
        }
        return Ok(());
    })();
    remove_settled(&fixture);
    return answer.map_err(|why| {
        return format!("{}: {why}", row.name);
    });
}

/// The text of one Git answer,
/// without its trailing line feed.
fn text_of(output: Output) -> String {
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// What:
///  A graft file the service names is what Git reads,
/// and the amendment stands where Git reads it.
/// Why:
///  This is the landing's first door for a history Git may show differently:
/// `history_is_plain` lists `GIT_GRAFT_FILE`,
/// so the parents are left to Git.
///  The repository's own `info/grafts` is empty here,
/// so the reader opens and the second door does not apply:
///  this control is red with `GIT_GRAFT_FILE` taken out of that list and nothing else.
#[test]
fn a_graft_file_the_service_names_lands_as_git_reads_it() {
    let fixture: Fixture = fixture("service-graft-file");
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=root"],
    );
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    // A graft file beside the repository, not the repository's own `info/grafts`: Git reads the base as standing on no parent.
    let graft: PathBuf = fixture.root.join("grafts");
    std::fs::write(graft.as_path(), format!("{base}\n")).expect("the graft file");
    let named: &str = graft.to_str().expect("a text path");
    let held: &[(&str, &str)] = &[("GIT_GRAFT_FILE", named)];
    assert_eq!(
        text_of(git_holding(
            &fixture,
            repo.as_path(),
            held,
            &["rev-list", "--parents", "--max-count=1", base.as_str()]
        )),
        base,
        "the positive control: Git reads the graft file, and the base stands on no parent"
    );
    {
        let mut environment = fixture
            .service_environment
            .lock()
            .expect("the service environment");
        environment.push((OsString::from("GIT_GRAFT_FILE"), OsString::from(named)));
    }
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    std::fs::write(repo.join("a.txt"), "two\n").expect("edit");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--amend",
            "--message=amended",
            "--",
            "a.txt",
        ],
    );
    command.env("XDG_RUNTIME_DIR", &service.runtime);
    let served: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    let said: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert!(served.status.success(), "the amendment lands: {said}");
    let landed: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(landed, base, "the branch moved to the amended commit");
    assert_eq!(
        query(
            &fixture,
            repo.as_path(),
            &["rev-list", "--parents", "--max-count=1", landed.as_str()]
        ),
        landed,
        "the amended commit stands on the parents Git reads under the graft file, which are none"
    );
    remove_settled(&fixture);
}

/// What:
///  Whether a drawn folder holds a tree the service drew ahead of a commit.
/// Why:
///   A commit's service draws the next commit's tree beside its landing,
///  and that draw is the piece of work whose tree the service must let go of when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drew = (folder: string): boolean => readdirSync(folder).some((name) => name.startsWith('drawn-'));
/// ```
fn a_drawn_tree_stands_in(folder: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return false;
    };
    return entries.flatten().any(|entry| {
        return entry.file_name().to_string_lossy().starts_with("drawn-") && entry.path().is_dir();
    });
}

/// What:
///  Every descriptor of one process whose link names a path below one of `roots`,
///  as the process number and that path.
/// Why:
///   `/proc/<pid>/fd` is the kernel's record of the files a process holds open,
///  and a service that keeps a worktree's Git files or drawn tree open after its work there holds one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const open = openFilesBelow(pid, roots); // [{ pid, path }]
/// ```
fn open_files_below(
    pid: u32,
    roots: &[PathBuf],
) -> Vec<(u32, PathBuf)> {
    let folder: PathBuf = PathBuf::from(format!("/proc/{pid}/fd"));
    let Ok(entries) = std::fs::read_dir(folder.as_path()) else {
        return Vec::new();
    };
    let mut open: Vec<(u32, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(target) = std::fs::read_link(entry.path()) else {
            continue;
        };
        if roots.iter().any(|root| return target.starts_with(root)) {
            open.push((pid, target));
        }
    }
    return open;
}

/// What:
///  A commit in a linked worktree,
///  served by its resident service,
///  ends with the service holding no file of that worktree open while the service still runs.
/// Why:
///  The service kept the tree it drew ahead open through its stock's claim,
///  and the markers it made ahead open through their slots,
///  so a linked worktree's clone could not be unmounted or removed while the service lived.
///  This is the control at the user boundary:
///  the commit lands through the built wrapper and the real service,
///  and the kernel's own descriptor table of every service process is read while that service is still alive.
#[test]
fn a_service_that_finished_work_in_a_linked_worktree_keeps_no_file_of_it_open() {
    let fixture: Fixture = fixture("service-linked-open");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("UTF-8"),
            "-b",
            "topic",
        ],
    );
    std::fs::write(linked.join("a.txt"), "base\nlinked\n").expect("the linked edit");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    let name: String = format!("linked-open-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let served: Output = through_service(
        &fixture,
        linked.as_path(),
        name.as_str(),
        &["commit", "--quiet", "--message=linked", "--", "a.txt"],
    );
    assert!(
        served.status.success(),
        "the linked commit lands: {}",
        String::from_utf8_lossy(served.stderr.as_slice())
    );
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("the common directory");
    let linked_git_dir: PathBuf =
        crate::support_fixture_services_of_the_worktrees::worktree_git_dirs(
            fixture.root.as_path(),
            4,
        )
        .into_iter()
        .find(|git_dir| {
            return std::fs::canonicalize(git_dir)
                .is_ok_and(|dir| return dir == common.join("worktrees/linked"));
        })
        .expect("the linked worktree's own Git directory");
    let drawn_folder: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::drawn_root_for(
            common.as_path(),
            linked_git_dir.as_path(),
        );
    let roots: Vec<PathBuf> = vec![
        std::fs::canonicalize(linked.as_path()).expect("the linked worktree root"),
        linked_git_dir,
        drawn_folder.clone(),
    ];
    // Wait for the draw beside the landing to finish its work, so the service is checked after that work and not mid-way.
    let began: Instant = Instant::now();
    while !a_drawn_tree_stands_in(drawn_folder.as_path()) {
        assert!(
            began.elapsed() < PATIENCE,
            "the service of the linked worktree drew no tree for its next commit within {PATIENCE:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let polled: Instant = Instant::now();
    let mut open: Vec<(u32, PathBuf)> = Vec::new();
    loop {
        open.clear();
        let pids: Vec<u32> = service.process_ids();
        assert!(service.all_still_running(), "the services still run");
        for pid in pids {
            open.extend(open_files_below(pid, roots.as_slice()));
        }
        if open.is_empty() {
            break;
        }
        assert!(
            polled.elapsed() < PATIENCE,
            "the service still holds files of the linked worktree open while it runs: {open:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let _killed = service.kill();
    remove_settled(&fixture);
}

/// What:
///  A replace ref keeps the amendment on the parents Git reads,
///  with no variable of the landing's history list set anywhere.
/// Why:
///  This is the landing's second door alone:
/// the reader declines a repository holding a replace ref,
///  so the base's parents are asked of Git,
/// and the fixture closes the first door by setting nothing that
///  `history_is_plain` lists (a `refs/replace` entry is not one of its variables).
///  This control is red with the replace refs taken out of the reader's decline and nothing else.
#[test]
fn a_replace_ref_keeps_the_amendment_on_the_parents_git_reads() {
    let fixture: Fixture = fixture("service-replace-ref-door");
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=root"],
    );
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let replacement: String = query(
        &fixture,
        repo.as_path(),
        &["commit-tree", tree.as_str(), "-m", "replacement"],
    );
    // A replacement that stands on no parent, under `refs/replace`, where Git reads it and the reader declines the store.
    git(
        &fixture,
        repo.as_path(),
        &["replace", base.as_str(), replacement.as_str()],
    );
    assert_eq!(
        query(
            &fixture,
            repo.as_path(),
            &["rev-list", "--parents", "--max-count=1", base.as_str()]
        ),
        base,
        "the positive control: Git reads the replacement, which stands on no parent"
    );
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    std::fs::write(repo.join("a.txt"), "two\n").expect("edit");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--amend",
            "--message=amended",
            "--",
            "a.txt",
        ],
    );
    command.env("XDG_RUNTIME_DIR", &service.runtime);
    let served: Output =
        output_of_within_bound(&mut command, commit_ceiling()).expect("the wrapped commit runs");
    let said: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert!(served.status.success(), "the amendment lands: {said}");
    let landed: String = query(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    assert_ne!(landed, base, "the branch moved to the amended commit");
    assert_eq!(
        query(
            &fixture,
            repo.as_path(),
            &["rev-list", "--parents", "--max-count=1", landed.as_str()]
        ),
        landed,
        "the amended commit stands on the parents Git reads under the replace ref, which are none"
    );
    remove_settled(&fixture);
}

/// What:
///  A run that states the real `git-lfs` must be there fails the scoped commit beside an LFS asset,
///  rather than passing it without an LFS filter running.
/// Why:
///   The gate image installs `git-lfs` and sets `CLI_GIT_REQUIRE_REAL_GIT_LFS`,
/// so an image that lost the program has to be red,
/// and the decision that control makes is what turns the old line into a failure.
///  The absence and the statement are passed in because a control cannot change this process's environment beside the
/// other controls of this binary;
/// the variable itself is proved where a child process can set it
///  (`the_real_git_and_the_stand_ins_a_control_starts/real_git_lfs_the_run_requires_tests.rs`).
#[test]
#[should_panic(expected = "CLI_GIT_REQUIRE_REAL_GIT_LFS")]
fn the_scoped_commit_beside_an_lfs_asset_fails_where_the_run_requires_the_program_and_path_finds_none()
 {
    let _absent: Option<PathBuf> = super::real_git_lfs_the_run_requires::decided(
        "the scoped commit beside a stat-dirty LFS asset",
        None,
        true,
    );
}

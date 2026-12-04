//! What:
//!  The built wrapper starting its own commit service:
//!  the first commit starts it,
//!  the next finds it,
//!  two starts at once leave one,
//!  and a start that cannot greet says where its output went.
//! Why:
//!  This is the base the whole design rests on
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`):
//!  nothing here may need a service manager,
//!  a session bus or a unit file,
//!  and every control runs with none of them.
//!  Each control names the service by its address and by the line the service writes about itself,
//!  never by the note round A3 adds beside it:
//!  the address is what a commit is sent to,
//!  in a runtime directory or under the kernel's own name for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const first = commit(fixture, repo, runtime); expect(first.status).toBe(0); expect(addressIsThere(address)).toBe(true);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::service_commit::runtime_for;
use super::support::{
    Fixture,
    fixture,
    git,
    repository,
};
use git_policy_cli::service_address_of_a_worktree::{
    socket_address_of,
    the_address_is_there,
};
use git_policy_cli::service_instance::instance_of;
use git_policy_cli::service_server::Bind;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;
use std::time::{
    Duration,
    Instant,
};

/// A repository with one committed file,
/// edited,
/// and a short runtime directory of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = fixture(name); const repo = repository(fixture, 'repo'); commitBase(repo); edit(repo); const runtime = runtimeFor(name);
/// ```
pub(super) fn prepared(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    let runtime: PathBuf = runtime_for(name);
    std::fs::create_dir_all(&runtime).expect("runtime directory");
    return (fixture, repo, runtime);
}

/// A commit through the wrapper in `repo`,
/// with `XDG_RUNTIME_DIR` set and no session bus,
/// which is the state of a machine that has no service manager for this account.
pub(super) fn commit(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
) -> Output {
    let mut command: std::process::Command =
        wrapped_commit(fixture, repo, &["commit", "-m", "subject", "--", "a.txt"]);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    return command.output().expect("the wrapped commit runs");
}

/// The subject of the newest commit.
pub(super) fn subject(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["log", "-1", "--format=%s"])
        .trim_end()
        .to_string();
}

/// The address this worktree's service listens at under `runtime`.
pub(super) fn address_of(
    runtime: &Path,
    repo: &Path,
) -> Bind {
    return socket_address_of(runtime, instance_of(repo.join(".git").as_path()).as_str());
}

/// What:
///  The one file in this worktree's instance folder whose name ends in `.log`,
///  which is where the service's output goes.
/// Why:
///  The control names the file the way a person would find it rather than importing the name:
///  the whole subject here is a file that appears beside the address,
///  and a control that imports the constant cannot say
///  that it found one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theLogBeside(runtime, repo) // the entry of the instance folder whose name ends with '.log'
/// ```
pub(super) fn the_log_beside(
    runtime: &Path,
    repo: &Path,
) -> PathBuf {
    let instance: String = instance_of(repo.join(".git").as_path());
    let folder: PathBuf = runtime.join(git_policy_cli::service_instance::SOCKET_DIRECTORY);
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder.as_path())
        .expect("the folder this worktree's service files sit in")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .filter(|path| {
            return path.to_string_lossy().ends_with(".log")
                && path.to_string_lossy().contains(instance.as_str());
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one log beside the address, named after the instance: {found:?}"
    );
    return found.remove(0);
}

/// What:
///  Every file under `root` whose name says it is a unit file.
/// Why:
///  The control's subject is that this release writes none:
///  a walk that found a `.service` or a `.socket` names one wherever it sits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unitFilesUnder(root) // readdir recursively, filter /\.(service|socket)$/
/// ```
fn unit_files_under(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return found;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            found.extend(unit_files_under(path.as_path()));
            continue;
        }
        let name: &std::ffi::OsStr = path.extension().unwrap_or_default();
        if name == std::ffi::OsStr::new("service") || name == std::ffi::OsStr::new("socket") {
            found.push(path);
        }
    }
    return found;
}

/// What:
///  Asks the service at `address` to finish and leave,
///  then waits bounded for its address to go,
///  and removes the runtime directory the control made.
/// Why:
///  The service outlives the command that started it by design,
///  so a control ends it the way the product ends one and never by a signal to a number it read from a file.
///  A retire on a service that served nothing stops the service's own socket,
///  which is what the wait sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// askToRetire(address); await until(() => !addressIsThere(address), 15_000); rm(runtime); removeSettled(fixture);
/// ```
pub(super) fn leave(
    address: &Bind,
    runtime: &Path,
    fixture: &Fixture,
) {
    git_policy_cli::service_client_listen_and_ask_to_retire::ask_to_retire(address);
    let began: Instant = Instant::now();
    while the_address_is_there(address) && began.elapsed() < Duration::from_secs(15) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(runtime);
    remove_settled(fixture);
}

/// What:
///  A first commit starts the service itself,
///  and leaves the files this design names and no unit file at all.
/// Why:
///   This is the whole base in one control:
///  no session bus,
///  no manager,
///  and the commit lands.
#[test]
fn a_first_commit_starts_the_service_itself_and_writes_no_unit_file() {
    let (fixture, repo, runtime) = prepared("starts-first");
    let committed: Output = commit(&fixture, repo.as_path(), runtime.as_path());
    assert!(
        committed.status.success(),
        "the commit lands without a manager: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    assert_eq!(subject(&fixture, repo.as_path()), "subject");
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    assert!(
        the_address_is_there(&address),
        "the address the service listened at is there: {address:?}"
    );
    let log: PathBuf = the_log_beside(runtime.as_path(), repo.as_path());
    let written: String = std::fs::read_to_string(log.as_path())
        .expect("the service's output has a home beside its address");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "exactly one service started, and it says so once: {written}"
    );
    let units: Vec<PathBuf> = unit_files_under(runtime.as_path())
        .into_iter()
        .chain(unit_files_under(fixture.root.join("home").as_path()))
        .collect();
    assert!(
        units.is_empty(),
        "no unit file is written anywhere: {units:?}"
    );
    leave(&address, runtime.as_path(), &fixture);
}

/// What:
///  The next command finds the service the first one started,
///  and does not start a second one.
/// Why:
///   One service per worktree is what keeps two commits from landing at once,
///  and a start per command would put two servers on one address.
#[test]
fn the_next_command_finds_the_service_the_first_one_started() {
    let (fixture, repo, runtime) = prepared("starts-finds");
    let first: Output = commit(&fixture, repo.as_path(), runtime.as_path());
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    let log: PathBuf = the_log_beside(runtime.as_path(), repo.as_path());
    let started: String = std::fs::read_to_string(log.as_path()).expect("the service's output");
    std::fs::write(repo.join("a.txt"), "base\nmore\nagain\n").expect("second edit");
    let second: Output = commit(&fixture, repo.as_path(), runtime.as_path());
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(second.stderr.as_slice())
    );
    assert_eq!(subject(&fixture, repo.as_path()), "subject");
    let after: String = std::fs::read_to_string(log.as_path()).expect("the service's output");
    // What: The file the two commits' own service writes holds one start line, and it holds the first read's start line.
    // Why:  The service writes about every landing it serves, so the two reads of the file differ by the second commit's own
    //       lines; what this control's subject is, is that no second service wrote a second start.
    assert_eq!(
        after.matches("started release=").count(),
        1,
        "the second commit reached the service the first one started, and started nothing: {after}"
    );
    assert!(
        started.contains("started release="),
        "the first read holds the service's own start line: {started}"
    );
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    assert!(
        the_address_is_there(&address),
        "the same service is still there"
    );
    leave(&address, runtime.as_path(), &fixture);
}

/// What:
///  Two commands that both find no service start one service between them,
///  and the one that loses waits.
/// Why:
///   The start is coordinated by one exclusive publication (`service_server_start_by_the_wrapper.rs`),
///  and the address itself is the ownership:
///  a lost race costs a wait and never two services.
///  What the two leave is one line in the service's own log and one address,
///  and the marker of the start is gone once a start is over.
#[test]
fn two_starts_at_once_leave_one_service() {
    let (fixture, repo, runtime) = prepared("starts-race");
    let instance: String = instance_of(repo.join(".git").as_path());
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    let server = git_policy_cli::service_server_start_what_a_start_needs::ServerToStart {
        address: address.clone(),
        directory: runtime.join(git_policy_cli::service_instance::SOCKET_DIRECTORY),
        runtime_dir: runtime.clone(),
        instance: instance.clone(),
        git_dir: repo.join(".git"),
        journal: fixture.root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program: PathBuf::from(super::support::service_executable()),
    };
    let one = server.clone();
    let two = server.clone();
    let first = std::thread::spawn(move || {
        return git_policy_cli::service_server_start_by_the_wrapper::start(&one);
    });
    let second = std::thread::spawn(move || {
        return git_policy_cli::service_server_start_by_the_wrapper::start(&two);
    });
    let outcomes: Vec<git_policy_cli::service_server_start_what_a_start_needs::StartAttempt> = vec![
        first.join().expect("the first start ends"),
        second.join().expect("the second start ends"),
    ];
    assert!(
        outcomes.iter().any(|outcome| {
            return matches!(
                outcome,
                git_policy_cli::service_server_start_what_a_start_needs::StartAttempt::Greeted
            );
        }),
        "one of the two starts greeted: {outcomes:?}"
    );
    assert!(
        the_address_is_there(&address),
        "a service is there: {address:?}"
    );
    assert!(
        !server.starter_marker().exists(),
        "the marker of the start is gone once a start is over"
    );
    let log: PathBuf = the_log_beside(runtime.as_path(), repo.as_path());
    let written: String = std::fs::read_to_string(log.as_path()).expect("the service's output");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "one server's lines are in the log, not two: {written}"
    );
    leave(&address, runtime.as_path(), &fixture);
}

/// What:
///  A start that cannot greet fails the commit with a message that names the service's output.
/// Why:
///   The one failure left on the commit path is a service the wrapper started that never came up,
///  and the only record of why is the file beside its address.
#[test]
fn a_start_that_cannot_greet_names_its_log() {
    let (fixture, repo, runtime) = prepared("starts-no-greeting");
    // What: A directory where the service's output would go, so the start itself is refused.
    // Why:  A start that cannot greet is a service the wrapper tried to start and could not, and the base's one such
    //       refusal is a log it cannot open: a directory at the log's name is what a person finds after a wipe that left a
    //       folder behind, and it is a start that never greets rather than an address that is already there (a directory at
    //       the address is a socket this release does not make, and the route uses it as it is).
    let log: PathBuf = runtime
        .join(git_policy_cli::service_instance::SOCKET_DIRECTORY)
        .join(format!(
            "{}{}",
            instance_of(repo.join(".git").as_path()),
            ".log"
        ));
    std::fs::create_dir_all(log.as_path()).expect("a directory where the log goes");
    let committed: Output = commit(&fixture, repo.as_path(), runtime.as_path());
    assert!(
        !committed.status.success(),
        "a service that never comes up does not land a commit"
    );
    let stderr: String = String::from_utf8_lossy(committed.stderr.as_slice()).to_string();
    assert!(
        stderr.contains(".log"),
        "the message names the file the service's output went to: {stderr}"
    );
    assert_eq!(
        subject(&fixture, repo.as_path()),
        "base",
        "nothing was committed"
    );
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(runtime.as_path());
    remove_settled(&fixture);
}

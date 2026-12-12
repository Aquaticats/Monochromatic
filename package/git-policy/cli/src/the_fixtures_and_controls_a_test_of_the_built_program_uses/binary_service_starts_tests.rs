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
    COMMIT_BOUND_SECONDS,
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::service_commit::runtime_for;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::{
    socket_address_of,
    the_address_is_there,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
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
    // What: the wrapped commit, run under the ceiling its own `/usr/bin/timeout` line states
    //       (`COMMIT_BOUND_SECONDS`).
    // Why:  the commit already runs under `/usr/bin/timeout`; this wait carries the same bound as its own ceiling, so a
    //       wrapper that never ends fails here and not at the run's own end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outputOfWithinBound(command, seconds(Number(COMMIT_BOUND_SECONDS)));
    // ```
    let ceiling: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the commit bound is a number of seconds"),
    );
    return output_of_within_bound(&mut command, ceiling).expect("the wrapped commit runs");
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
    let folder: PathBuf = runtime.join(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY);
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
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire(address);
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
///  A `git merge` that leaves the branch ahead of its upstream hands its push over to a service the command
///  started itself,
///  with no service manager and with no unit file written.
/// Why:
///   The hand-over is the second path that used to ask a manager and nothing else,
///   so a merge on a machine with no service manager recorded the push and woke nothing.
///  Round A1's report named exactly this state as left open.
///  The `main` this control merges is published to a bare remote,
///  so the merge leaves the branch ahead of its upstream and the trigger hands the push over.
///  The start is the command's own,
///  and no file under the runtime directory's `systemd` folder is written.
#[test]
fn a_merges_push_is_handed_over_by_a_service_the_command_started_itself() {
    let fixture: Fixture = fixture("starts-merge");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    let remote: PathBuf = fixture.root.join("remote.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a text path"),
        ],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    git(
        &fixture,
        &repo,
        &["config", "maintenance.autoDetach", "false"],
    );
    git(
        &fixture,
        &repo,
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a text path"),
        ],
    );
    git(
        &fixture,
        &repo,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    git(&fixture, &repo, &["switch", "--quiet", "--create", "topic"]);
    std::fs::write(repo.join("b.txt"), "topic\n").expect("b");
    git(&fixture, &repo, &["add", "b.txt"]);
    git(
        &fixture,
        &repo,
        &["commit", "--quiet", "--message=topic work"],
    );
    git(&fixture, &repo, &["switch", "--quiet", "main"]);
    let runtime: PathBuf = runtime_for("starts-merge");
    std::fs::create_dir_all(runtime.as_path()).expect("a runtime directory of this control's own");
    let mut command: std::process::Command =
        wrapped_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    // What: the merge is waited for under the bound every command of this target carries.
    // Why:  a wrapper that never ends fails here and not at the run's own end.
    let ceiling: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the command bound is a number of seconds"),
    );
    let merged: Output =
        monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
            &mut command,
            ceiling,
        )
        .expect("the wrapped merge runs");
    assert!(
        merged.status.success(),
        "the merge lands without a manager: {}",
        String::from_utf8_lossy(merged.stderr.as_slice())
    );
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    assert!(
        the_address_is_there(&address),
        "the merge's hand-over started the service itself: {address:?}"
    );
    let log: PathBuf = the_log_beside(runtime.as_path(), repo.as_path());
    let written: String = std::fs::read_to_string(log.as_path()).expect("the service's output");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "exactly one service started for the hand-over: {written}"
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
    let server = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::ServerToStart {
        address: address.clone(),
        directory: runtime.join(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY),
        runtime_dir: runtime.clone(),
        instance: instance.clone(),
        git_dir: repo.join(".git"),
        journal: fixture.root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program: PathBuf::from(crate::support_fixture_service_start::service_executable()),
        manager: None,
    };
    let one = server.clone();
    let two = server.clone();
    let first = std::thread::spawn(move || {
        return git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start(&one);
    });
    let second = std::thread::spawn(move || {
        return git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start(&two);
    });
    let outcomes: Vec<
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::StartAttempt,
    > = vec![
        first.join().expect("the first start ends"),
        second.join().expect("the second start ends"),
    ];
    assert!(
        outcomes.iter().any(|outcome| {
            return matches!(
                outcome,
                git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::StartAttempt::Greeted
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
///  A `systemd-run` stand-in for this control's fixture that records the words it was given
///  and then does what `--scope` does:
///  it runs the command after the `--`.
/// Why:
///  A control that needs this machine's manager cannot have one,
///  and what the wrapper hands the manager is the whole subject:
///  the probe's words and the service's own words after it.
///  It is a stand-in written here and says so;
///  the round's container run answers the same question with the real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = join(fixture.root, 'manager-calls.txt'); writeStandIn(join(fixture.root, 'bin/systemd-run'), `#!/bin/sh\nprintf '%s\\n' "$*" >> '${record}'\nwhile [ "$#" -gt 0 ] && [ "$1" != "--" ]; do shift; done\n[ "$#" -gt 0 ] && shift\nexec "$@"\n`); return record;
/// ```
fn a_manager_that_runs_the_command(fixture: &Fixture) -> PathBuf {
    // What: the file the stand-in appends every word list to.
    // Why: the control reads it to see what the wrapper asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(fixture.root, 'manager-calls.txt');
    // ```
    let record: PathBuf = fixture.root.join("manager-calls.txt");
    // What: the program's path, in the first folder of the command's `PATH`.
    // Why: the wrapper finds the manager's client there and nowhere else in this fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = join(fixture.root, 'bin/systemd-run');
    // ```
    let program: PathBuf = fixture.root.join("bin/systemd-run");
    std::fs::write(
        program.as_path(),
        format!(
            "#!/bin/sh\n# The words this start asked the manager for.\nprintf '%s\\n' \"$*\" >> '{record}'\n# Past the `--`, the command the manager would run as its scope's own child.\nwhile [ \"$#\" -gt 0 ] && [ \"$1\" != \"--\" ]; do shift; done\n[ \"$#\" -gt 0 ] && shift\nexec \"$@\"\n",
            record = record.display()
        ),
    )
    .expect("the stand-in is written");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    return record;
}

/// What:
///  A `systemd-run` stand-in that records the words it was given and then never answers,
///  as a manager re-reading its units does not.
/// Why:
///  The probe's bound is the only thing that ends such a wait,
///  and what the control then proves is that the base's start ran instead.
///  The stand-in `exec`s the sleep,
///  so the child the probe ends is the sleep itself and nothing outlives the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = join(fixture.root, 'manager-calls.txt'); writeStandIn(join(fixture.root, 'bin/systemd-run'), `#!/bin/sh\nprintf '%s\\n' "$*" >> '${record}'\nexec sleep 30\n`); return record;
/// ```
fn a_manager_that_never_answers(fixture: &Fixture) -> PathBuf {
    // What: the file the stand-in appends every word list to.
    // Why: the control proves the probe was asked and the service was not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(fixture.root, 'manager-calls.txt');
    // ```
    let record: PathBuf = fixture.root.join("manager-calls.txt");
    // What: the program's path, in the first folder of the command's `PATH`.
    // Why: the wrapper finds the manager's client there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = join(fixture.root, 'bin/systemd-run');
    // ```
    let program: PathBuf = fixture.root.join("bin/systemd-run");
    std::fs::write(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{record}'\n# The `exec` makes the sleep the probe's own child, so the bound's ending ends it.\nexec sleep 30\n",
            record = record.display()
        ),
    )
    .expect("the stand-in is written");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    return record;
}

/// What:
///  A commit whose command may ask a manager:
///  the runtime directory is named,
///  and the bus address lies inside it,
///  which is what makes the manager this session's own.
/// Why:
///  The gate compares the bus socket's directory with the runtime directory,
///  and nothing listens on that file:
///  the stand-in interpreter never speaks the protocol.
///  No bus of this machine is named or reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = wrappedCommit(fixture, repo, ['commit', '-m', 'subject', '--', 'a.txt']); command.env('XDG_RUNTIME_DIR', runtime); command.env('DBUS_SESSION_BUS_ADDRESS', `unix:path=${runtime}/bus`); return command.output();
/// ```
fn commit_with_a_manager_of_this_session(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
) -> Output {
    let mut command: std::process::Command =
        wrapped_commit(fixture, repo, &["commit", "-m", "subject", "--", "a.txt"]);
    command.env("XDG_RUNTIME_DIR", runtime);
    // What: an address inside the runtime directory, on a file nothing listens at.
    // Why:  the gate reads the address's directory and never connects, so no bus is needed.
    command.env(
        "DBUS_SESSION_BUS_ADDRESS",
        format!("unix:path={}", runtime.join("bus").display()),
    );
    // What: the commit is waited for under the bound every commit of this target carries, so a wrapper that never ends fails here and not at the run's own end.
    // Why:  the command already runs under `/usr/bin/timeout`; this wait carries the same bound as its own ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outputOfWithinBound(command, Duration.fromSecs(COMMIT_BOUND_SECONDS));
    // ```
    let ceiling: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the commit bound is a number of seconds"),
    );
    return monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        ceiling,
    )
    .expect("the wrapped commit runs");
}

/// What:
///  With a manager of this session there,
///  the server is started as a scope of it,
///  and the commit lands.
/// Why:
///  This is the whole of what the enhancement gives:
///  the service's cgroup is the scope's,
///  so a kill under memory pressure in the command's own cgroup cannot end it,
///  and the words prove the base's own service words travel inside the manager's.
///  One service answers,
///  which the log's single start line proves:
///  the base did not start a second one beside the scope's.
#[test]
fn with_a_manager_of_this_session_the_service_is_started_as_its_scope() {
    let (fixture, repo, runtime) = prepared("starts-through-the-manager");
    let calls: PathBuf = a_manager_that_runs_the_command(&fixture);
    let met: Instant = Instant::now();
    let committed: Output =
        commit_with_a_manager_of_this_session(&fixture, repo.as_path(), runtime.as_path());
    assert!(
        committed.status.success(),
        "the commit lands through a scope: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    assert_eq!(subject(&fixture, repo.as_path()), "subject");
    let asked: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    assert!(
        asked.contains("--user --scope"),
        "the manager's own words are used: {asked}"
    );
    assert!(
        asked.contains("-- /bin/true"),
        "the probe comes first: {asked}"
    );
    assert!(
        asked.contains("service run --path"),
        "and the start it then makes carries the base's own service words: {asked}"
    );
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    assert!(
        the_address_is_there(&address),
        "the service listens where the base says: {address:?}"
    );
    let log: PathBuf = the_log_beside(runtime.as_path(), repo.as_path());
    let written: String = std::fs::read_to_string(log.as_path()).expect("the service's output");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "exactly one service started, the scope's, and the base started none beside it: {written}"
    );
    assert!(
        met.elapsed() < Duration::from_secs(120),
        "the whole start is bounded: {:?}",
        met.elapsed()
    );
    leave(&address, runtime.as_path(), &fixture);
}

/// What:
///  With a manager that does not answer in time,
///  the result is exactly the base's:
///  one server,
///  the same files,
///  one commit.
/// Why:
///  An enhancement that can fail a commit is not one;
///  the probe's bound is what makes a busy manager
///  (one re-reading its units answers after the reload,
///  which took 139,770 ms once on this machine)
///  cost a first commit at most `PROBE_WAIT` and nothing at all afterwards.
///  What the command pays is the bound and nothing more,
///  which the elapsed time states.
#[test]
fn with_a_manager_that_does_not_answer_in_time_the_base_starts_the_service() {
    let (fixture, repo, runtime) = prepared("starts-manager-too-slow");
    let calls: PathBuf = a_manager_that_never_answers(&fixture);
    let began: Instant = Instant::now();
    let committed: Output =
        commit_with_a_manager_of_this_session(&fixture, repo.as_path(), runtime.as_path());
    let took: Duration = began.elapsed();
    assert!(
        committed.status.success(),
        "the commit lands with a manager that does not answer: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    assert_eq!(subject(&fixture, repo.as_path()), "subject");
    assert!(
        took < Duration::from_secs(120),
        "and within the command's own bound: {took:?}"
    );
    let asked: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    assert!(
        asked.contains("-- /bin/true"),
        "the probe was asked: {asked}"
    );
    assert!(
        !asked.contains("service run"),
        "the manager that did not answer was not asked to start the service: {asked}"
    );
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    assert!(
        the_address_is_there(&address),
        "the address is the base's: {address:?}"
    );
    let log: PathBuf = the_log_beside(runtime.as_path(), repo.as_path());
    let written: String = std::fs::read_to_string(log.as_path()).expect("the service's output");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "exactly one server started, and it is the base's: {written}"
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
        .join(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY)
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

/// What:
///  Greet the client as a service of this protocol and an earlier release.
///  Leave on the retirement request.
/// Why:
///  A check of the address can connect and close without sending a line.
///  A service that starts a replacement itself would conceal a client waiting for a manager nobody asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const request of connectionsUntilTheCommitBound) {
///     greetWithAnEarlierRelease();
///     if (request.line) return request.line;
/// }
/// ```
fn serve_until_the_client_asks_for_retirement(
    listener: std::os::unix::net::UnixListener
) -> String {
    use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
        PROTOCOL_VERSION,
        ServiceMessage,
    };
    use std::io::{
        BufRead,
        BufReader,
        ErrorKind,
        Write,
    };
    let bound: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("commit bound in seconds"),
    );
    let until: Instant = Instant::now() + bound;
    let earliest: &str = "0.0.0";
    assert_ne!(env!("CARGO_PKG_VERSION"), earliest);
    let greeting: String = encode_service(&ServiceMessage::Welcome {
        version: PROTOCOL_VERSION,
        release: Some(String::from(earliest)),
    });
    listener.set_nonblocking(true).expect("bound the accept");
    while Instant::now() < until {
        let (mut stream, _) = match listener.accept() {
            Ok(connection) => connection,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            Err(error) => panic!("the earlier service accepts: {error}"),
        };
        stream
            .set_read_timeout(Some(bound))
            .expect("bound the read");
        stream
            .set_nonblocking(false)
            .expect("read the line with a timeout");
        if let Err(error) = writeln!(stream, "{greeting}") {
            assert!(
                matches!(
                    error.kind(),
                    ErrorKind::BrokenPipe | ErrorKind::ConnectionReset
                ),
                "{error}"
            );
            continue;
        }
        let mut request = String::new();
        match BufReader::new(&stream).read_line(&mut request) {
            Ok(0) => {}
            Ok(_) => return request,
            Err(error) if error.kind() == ErrorKind::ConnectionReset => {}
            Err(error) => panic!("the earlier service reads the request: {error}"),
        }
    }
    panic!("the client never asked the earlier service to leave");
}

/// What:
///  The first real commit after a release starts a replacement once the earlier service lets go of its address.
/// Why:
///  A stand-in that takes over the socket would make the test pass even if the wrapper itself never starts anything.
///  The earlier service receives only the retirement request,
///  and the commit lands exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const old = serveUntilRetired();
/// expect(commit().status).toBe(0);
/// expect(await old).toEqual(retire);
/// expect(tip.parent).toEqual(before);
/// ```
#[test]
fn the_first_commit_after_a_release_starts_its_own_replacement_service() {
    use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_retire;
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION;
    use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind;
    let (fixture, repo, runtime) = prepared("starts-after-upgrade");
    let before: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"]);
    let address: Bind = address_of(runtime.as_path(), repo.as_path());
    if let Bind::Path(path) = &address {
        std::fs::create_dir_all(path.parent().expect("socket directory"))
            .expect("socket directory");
    }
    let old = bind(&address).expect("the earlier release has the address");
    let hearing =
        std::thread::spawn(move || return serve_until_the_client_asks_for_retirement(old));
    let committed: Output = commit(&fixture, repo.as_path(), runtime.as_path());
    let asked: String = hearing.join().expect("the earlier service left");
    assert_eq!(asked.trim_end(), encode_retire(PROTOCOL_VERSION));
    assert!(
        committed.status.success(),
        "the same command must start the replacement: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    assert_eq!(subject(&fixture, repo.as_path()), "subject");
    assert_eq!(git_text(&fixture, &repo, &["rev-parse", "HEAD^"]), before);
    let log: String =
        std::fs::read_to_string(the_log_beside(&runtime, &repo)).expect("replacement log");
    assert_eq!(log.matches("started release=").count(), 1, "{log}");
    assert!(the_address_is_there(&address));
    leave(&address, runtime.as_path(), &fixture);
}

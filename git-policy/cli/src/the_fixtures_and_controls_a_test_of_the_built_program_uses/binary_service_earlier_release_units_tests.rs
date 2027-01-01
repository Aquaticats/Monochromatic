//! What:
//!  The upgrade from the release that ran one commit service for the account from a unit:
//!  the earlier release's two unit files are installed and name a program an upgrade deleted,
//!  a program of that service is still running on the one socket every worktree shared,
//!  and the next signed commit meets it with no service manager able to provision anything.
//! Why:
//!  This is the state a base start meets after an upgrade:
//!  the manager's socket unit owns an address for as long as the unit is loaded,
//!  its program is gone,
//!  and no provisioning runs on a machine whose manager cannot be asked.
//!  So the commit is served by this release only because the start retires what the earlier release left
//!  (`service_server_earlier_release_units.rs`).
//!  The 0.5.4 program itself is not installed on a machine that runs these controls,
//!  and nothing here reads its protocol:
//!  the running program is a stand-in of this build's own service at the earlier release's socket,
//!  and the two unit files name a path that is not there,
//!  which is the deleted program the state is about.
//!  The manager's own client is a stand-in as well,
//!  and what it does is what a manager does with a stopped socket unit:
//! it ends the program that unit started.
//!  No real unit and no real runtime directory is touched.

use super::binary_support_an_edited_repository_with_a_short_runtime_directory::{
    PATIENCE,
    finish,
    prepared,
    subject,
};
use super::commit::{
    COMMIT_BOUND_SECONDS,
    git_text,
    wrapped_commit,
};
use super::the_unit_files_an_earlier_release_left::{
    THE_FOLDER_AN_EARLIER_RELEASE_WROTE_IN,
    THE_SHARED_SERVICE_UNIT_NAME,
    THE_SHARED_SOCKET_UNIT_NAME,
};
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    LEGACY_SOCKET_RELATIVE,
    earlier_socket_unit_instance,
    socket_unit_instance,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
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

/// What:
///  The text an earlier release wrote on its unit files:
///  the marker that says the file is this program's own,
///  and an `ExecStart=` line naming the program the upgrade deleted.
/// Why:
///  A file of one of those names that carries no marker is somebody else's and is never removed,
///  so the state this control is about is a file this program wrote.
/// Gotcha:
///  this is a stand-in for the whole text of a 0.5.4 unit file and not a copy of one:
///  the retirement reads the marker and the file's name alone,
///  and no other line of this text is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_UNIT_FILE_OF_THE_EARLIER_RELEASE = '# Written by the git wrapper for its commit service (cli-git-unit)\n[Unit]\nExecStart=/nonexistent/cli-git-native\n';
/// ```
const A_UNIT_FILE_OF_THE_EARLIER_RELEASE: &str = "# Written by the git wrapper for its commit service (cli-git-unit)\n[Unit]\nExecStart=/nonexistent/cli-git-native\n";

/// What:
///  The release text the earlier release's running program announces to this build's client.
/// Why:
///  It is older than every release of this build,
///  which is the state an account that upgraded meets:
///  a program of an earlier release still holds the address,
///  and its own program is the one the upgrade deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AN_OLDER_RELEASE = '0.5.4';
/// ```
const AN_OLDER_RELEASE: &str = "0.5.4";

/// The ceiling one throwaway signing key of this control is made under,
/// as `output_of_within_bound` takes it.
/// Why sixty seconds:
///  `ssh-keygen -q -t ed25519 -N '' -C fixture -f <key>` of this control's own command took 4 to 6 ms over twenty runs
///  on a rented `c3-16-flex` machine (the round's `keep/measure-ssh-keygen-02-twenty-runs.log`),
///  so sixty seconds is ten thousand times the slowest of them.
const KEYGEN_CEILING: Duration = Duration::from_secs(60);

/// What:
///  A program of this build's service,
/// started at the earlier release's one socket,
///  as the manager left the earlier release's program running before the upgrade deleted it.
/// Why:
///   The socket file and its holder are what this control is about,
///  and a service of this build listens there exactly as that program did.
///  It is started through `spawn_owned`,
///  so a control that fails before the stop ends leaves no service running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const old = spawnOwned(serviceCommand().args(['--path', socket, '--journal', journal, '--instance', instance]));
/// ```
fn the_earlier_releases_running_service(
    root: &Path,
    runtime: &Path,
    instance: &str,
) -> Child {
    let socket: PathBuf = runtime.join(LEGACY_SOCKET_RELATIVE);
    std::fs::create_dir_all(socket.parent().expect("the socket's folder")).expect("socket folder");
    let journal: PathBuf = root.join("journal");
    return spawn_owned(
        crate::support_fixture_service_start::service_command()
            .args([
                "--journal",
                journal.to_str().expect("UTF-8"),
                "--path",
                socket.to_str().expect("UTF-8"),
            ])
            .args(["--instance", instance, "--release", AN_OLDER_RELEASE])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", root.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG)
            .env(
                git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
                crate::support_fixture_service_start::journal_nobody_listens_at(),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(crate::support_fixture_service_start::the_stream_a_fixture_service_writes_to()),
    )
    .expect("the earlier release's program starts");
}

/// What:
///  A stand-in for the manager's own client,
///  first on the fixture's search path,
///  which records the words it is given and ends the program its unit started.
/// Why:
///   The words are the control's subject,
///  and ending the program is what a manager does when a socket unit is stopped,
///  so the stand-in plays the manager's half of the stop.
///  The program number is the one this control got back when it started the service,
///  which is the only number it may signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executable(join(bin, 'systemctl'), `#!/bin/sh\nprintf '%s\n' "$*" >> '${words}'\nkill -TERM ${old.pid}\n`);
/// ```
fn a_stand_in_for_the_managers_client(
    fixture: &Fixture,
    words: &Path,
    service: &Child,
) -> PathBuf {
    let program: PathBuf = fixture.root.join("bin").join("systemctl");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nkill -TERM {}\n",
        words.display(),
        service.id()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        text.as_bytes(),
    );
    return program;
}

/// What:
///  One wrapped commit with a runtime directory of this fixture,
///  a bus address inside it that nothing listens at,
///  and the state folder of the fixture as the place its service keeps its journal.
/// Why:
///   A session bus address whose socket is not there is a session whose manager this machine cannot provision through,
///  and the runtime directory is the one the environment named,
///  so the commit takes the wrapper's own start of its service and no provisioning.
///  The state folder is where the service the wrapper starts writes its journal,
///  which is the record that says which program landed the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commit.env({ XDG_RUNTIME_DIR: runtime, XDG_STATE_HOME: state, DBUS_SESSION_BUS_ADDRESS: `unix:path=${runtime}/bus` }).output();
/// ```
fn a_commit(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    state: &Path,
) -> Output {
    let mut command: Command =
        wrapped_commit(fixture, repo, &["commit", "-m", "subject", "--", "a.txt"]);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.env("XDG_STATE_HOME", state);
    command.env(
        "DBUS_SESSION_BUS_ADDRESS",
        format!("unix:path={}", runtime.join("bus").display()),
    );
    // What: the wrapped commit, run under the ceiling its own `/usr/bin/timeout` line states
    //       (`COMMIT_BOUND_SECONDS`).
    // Why:  a commit whose service never answers fails this control by name instead of holding the test binary.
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

/// What:
///  How many batches the service of this worktree finished,
///  read from the journal folder this release's own units give an instance.
/// Why:
///   The service the wrapper starts writes there and the earlier release's program writes nowhere in it,
///  so this count is the record of which program served the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(journalOf(join(state, 'monochromatic-git-policy-cli'), instance)).filter((f) => f.endsWith('.done')).length
/// ```
fn batches_this_release_landed(
    state: &Path,
    instance: &str,
) -> usize {
    let journal: PathBuf =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of(
            state
                .join(git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT.current)
                .as_path(),
            instance,
        );
    return std::fs::read_dir(journal).map_or(0, |entries| {
        return entries
            .flatten()
            .filter(|entry| {
                return entry.path().extension().is_some_and(|extension| {
                    return extension
                        == git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
                });
            })
            .count();
    });
}

/// Waits for the process to exit by itself for at most `limit`.
fn exited_within(
    child: &mut Child,
    limit: Duration,
) -> Option<std::process::ExitStatus> {
    let began: Instant = Instant::now();
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        if began.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A signed commit replaces the earlier release's running service,
/// its two unit files and its socket file,
/// and is served by this worktree's own service.
/// The stop is asked in the manager's own words,
/// and ends the program the earlier release's unit started.
#[test]
fn a_signed_commit_replaces_a_running_0_5_4_service_whose_program_was_deleted() {
    let (fixture, repo, runtime) = prepared("upgrade-earlier-units");
    let key: PathBuf = fixture.root.join("signing-key");
    // What: the throwaway signing key, made under this control's own `KEYGEN_CEILING`.
    // Why:  a `ssh-keygen` that never answers fails this control by name instead of holding the test binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = outputOfWithinBound(command, KEYGEN_CEILING);
    // ```
    let mut command: Command = Command::new("ssh-keygen");
    command
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "fixture", "-f"])
        .arg(&key);
    let made: Output =
        output_of_within_bound(&mut command, KEYGEN_CEILING).expect("ssh-keygen starts");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let public: String = std::fs::read_to_string(key.with_extension("pub")).expect("public key");
    let allowed: PathBuf = fixture.root.join("allowed-signers");
    std::fs::write(
        &allowed,
        format!("fixture@example.invalid {}", public.trim()),
    )
    .expect("allowed signers");
    for (setting, value) in [
        ("gpg.format", "ssh"),
        ("user.signingkey", key.to_str().expect("UTF-8")),
        (
            "gpg.ssh.allowedsignersfile",
            allowed.to_str().expect("UTF-8"),
        ),
        ("commit.gpgsign", "true"),
    ] {
        git(&fixture, &repo, &["config", setting, value]);
    }
    let instance: String = instance_of(repo.join(".git").as_path());
    // The two units the earlier release installed, whose program the upgrade deleted.
    let units: PathBuf = runtime.join(THE_FOLDER_AN_EARLIER_RELEASE_WROTE_IN);
    std::fs::create_dir_all(units.as_path()).expect("unit directory");
    for name in [THE_SHARED_SOCKET_UNIT_NAME, THE_SHARED_SERVICE_UNIT_NAME] {
        std::fs::write(units.join(name), A_UNIT_FILE_OF_THE_EARLIER_RELEASE).expect("old unit");
    }
    let mut old: Child = the_earlier_releases_running_service(
        fixture.root.as_path(),
        runtime.as_path(),
        instance.as_str(),
    );
    let socket: PathBuf = runtime.join(LEGACY_SOCKET_RELATIVE);
    let began: Instant = Instant::now();
    while UnixStream::connect(&socket).is_err() {
        assert!(
            began.elapsed() < PATIENCE,
            "the earlier release's program never listened at {}",
            socket.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let words: PathBuf = runtime.join("stop-words.txt");
    let _client: PathBuf = a_stand_in_for_the_managers_client(&fixture, words.as_path(), &old);
    let state: PathBuf = fixture.root.join("state");
    std::fs::create_dir_all(state.as_path()).expect("the state folder");
    let output: Output = a_commit(&fixture, &repo, runtime.as_path(), state.as_path());
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stderr}");
    assert_eq!(subject(&fixture, &repo), "subject");
    assert_eq!(
        batches_this_release_landed(state.as_path(), instance.as_str()),
        1,
        "the worktree's own service landed it, which the earlier release's program never writes"
    );
    assert!(
        git_text(&fixture, &repo, &["cat-file", "commit", "HEAD"])
            .contains("\ngpgsig -----BEGIN SSH SIGNATURE-----"),
        "the commit is signed"
    );
    git(&fixture, &repo, &["verify-commit", "HEAD"]);
    // What: The manager's own client was given the words for this worktree's socket units, one unit at a time.
    // Why:  A socket unit is named by its unit name, the earlier release's instance name is this worktree's instance,
    //       and a call naming a unit the manager does not hold is refused whole, so each unit is a call of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readFileSync(words, 'utf8').trimEnd().split('\n')).toEqual([
    //   `--user stop ${earlierSocketUnitInstance(i)}`, '--user stop cli-git.socket', `--user stop ${socketUnitInstance(i)}`,
    // ]);
    // ```
    let asked: String = std::fs::read_to_string(words.as_path())
        .expect("the manager's client was asked to stop the socket units");
    let calls: Vec<&str> = asked.lines().collect();
    let expected: Vec<String> = [
        earlier_socket_unit_instance(instance.as_str()),
        String::from("cli-git.socket"),
        socket_unit_instance(instance.as_str()),
    ]
    .into_iter()
    .map(|name| {
        return format!("--user stop {name}");
    })
    .collect();
    assert_eq!(
        calls, expected,
        "the stop is asked in the manager's own words, one unit at a time"
    );
    // The service the stop ended is the one this control started, and nothing else was signalled.
    let exited: Option<std::process::ExitStatus> = exited_within(&mut old, PATIENCE / 6);
    assert!(
        exited.is_some(),
        "the earlier release's program was ended by the stop the wrapper asked for"
    );
    for gone in [
        units.join(THE_SHARED_SOCKET_UNIT_NAME),
        units.join(THE_SHARED_SERVICE_UNIT_NAME),
        socket.clone(),
    ] {
        assert!(!gone.exists(), "{} is gone", gone.display());
    }
    finish(&fixture, runtime.as_path());
}

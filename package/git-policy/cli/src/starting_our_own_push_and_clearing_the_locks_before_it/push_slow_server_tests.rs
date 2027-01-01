//! Controls for a push whose server runs a check after the pack is sent and says nothing for longer than the stall window,
//!  with real Git:
//! over HTTP to Git's own `http-backend` behind a loopback port,
//! and over a local path as the control.
//! Why:
//!  GitHub checks a push (its pre-receive hooks) after the pack arrived,
//! and a push that waits for that is not stuck.
//! The remote here sets `receive.keepAlive` to 0 ("set to 0 to disable keepalives entirely",
//! `git help config`) so the server is exactly silent,
//! and its `pre-receive` hook sleeps past the window:
//! the push must land on its first try over a connection that is open,
//! however long the server takes,
//! and be stopped as before where there is no connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const attempt = await runBoundedPush(pushTo(httpRemoteWithSilentHook), { kind: 'progress', stallMs });
//! expect(attempt.exitCode).toBe(0);
//! ```
#![cfg(unix)]

use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_bounded_push::run_push;
/// The push that clears a stale reference lock before it runs.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::clearing_locks_around_a_push::run_bounded_push;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::PushAttempt;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::WAIT_NOTE_PHRASE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::STOPPED_EXIT_CODE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::smart_http_support::SmartHttp;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
    scratch_environment,
};
use std::ffi::OsString;
use std::io::Read;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// The stall window of the controls,
/// a whole second as the environment variable of the push takes it.
const STALL: Duration = Duration::from_secs(1);

/// How many stall windows the server's hook stays silent.
const SILENCE_WINDOWS: u32 = 4;

/// The grace after the polite stop request.
const GRACE: Duration = Duration::from_secs(2);

/// How long a loaded host may take over a stop beyond its limit and the grace.
const STOP_SLACK: Duration = Duration::from_secs(30);

/// How long the fixture's server reads what the push sends between two looks at whether this control let
///  the connection go.
const READ_SLICE: Duration = Duration::from_millis(50);

/// What the fixture's listener did with the push's connection.
enum Reached {
    /// The connection was taken and is held.
    Connected,
    /// The listener refused it,
    /// so no connection was ever held and the push has nothing to wait on.
    Failed(std::io::Error),
}

/// A bare remote whose `pre-receive` hook sleeps for `silence` and whose server sends no keepalive.
fn silent_remote(
    projects: &std::path::Path,
    silence: Duration,
) -> PathBuf {
    let remote: PathBuf = projects.join("remote.git");
    git(
        projects,
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(remote.as_path(), &["config", "http.receivepack", "true"]);
    git(remote.as_path(), &["config", "receive.keepAlive", "0"]);
    let hook: PathBuf = remote.join("hooks").join("pre-receive");
    std::fs::write(
        hook.as_path(),
        format!("#!/bin/sh\nexec sleep {}\n", silence.as_secs()),
    )
    .expect("hook");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook mode");
    return remote;
}

/// The push of `main` to `origin`,
/// with the environment the wrapper gives its pushes and nothing from the host.
fn push_command(repo: &std::path::Path) -> Command {
    let mut command: Command = Command::new(REAL_GIT);
    command
        .args(["push", "origin", "main"])
        .current_dir(repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .env("GIT_TERMINAL_PROMPT", "0");
    return command;
}

/// Run the push under a patience,
/// with its time.
fn run(
    repo: &std::path::Path,
    patience: Patience,
) -> (PushAttempt, Duration) {
    let started: Instant = Instant::now();
    let attempt: PushAttempt = run_bounded_push(
        push_command(repo),
        patience,
        GRACE,
        scratch_environment().as_slice(),
    )
    .expect("runs");
    return (attempt, started.elapsed());
}

/// A push over HTTP to a server that checks the push in silence for longer than the stall window lands on its first try,
/// and its output names the wait.
#[test]
fn a_push_over_http_waits_for_a_silent_server_check_and_lands() {
    let root: PathBuf = fixture("slow-server-http");
    let projects: PathBuf = root.join("projects");
    std::fs::create_dir(&projects).expect("projects");
    let remote: PathBuf = silent_remote(projects.as_path(), STALL * SILENCE_WINDOWS);
    let server: SmartHttp = SmartHttp::start(projects.as_path());
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            format!("http://127.0.0.1:{}/remote.git", server.port()).as_str(),
        ],
    );
    let (attempt, elapsed): (PushAttempt, Duration) = run(
        repo.as_path(),
        Patience::Progress {
            stall: STALL,
            connected: Duration::ZERO,
        },
    );
    assert_eq!(attempt.exit_code, 0, "{}", attempt.output);
    assert!(
        elapsed >= STALL * SILENCE_WINDOWS,
        "the push waited out the server's silence: {elapsed:?}"
    );
    assert!(
        attempt.output.contains(WAIT_NOTE_PHRASE),
        "the output names the wait: {}",
        attempt.output
    );
    assert_eq!(
        git_text(remote.as_path(), &["rev-parse", "main"]),
        git_text(repo.as_path(), &["rev-parse", "main"]),
        "the commit arrived"
    );
    drop(server);
    remove(root.as_path());
}

/// The same silent check behind a local path has no connection to wait on (the hook is a child of the push),
/// so the push is stopped on a stall,
/// as before.
#[test]
fn the_same_silence_behind_a_local_path_is_still_a_stall() {
    let root: PathBuf = fixture("slow-server-local");
    let remote: PathBuf = silent_remote(root.as_path(), STALL * SILENCE_WINDOWS);
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    let (attempt, elapsed): (PushAttempt, Duration) = run(
        repo.as_path(),
        Patience::Progress {
            stall: STALL,
            connected: Duration::ZERO,
        },
    );
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE, "{}", attempt.output);
    assert!(attempt.output.contains("limit=stall"), "{}", attempt.output);
    assert!(
        !attempt.output.contains(WAIT_NOTE_PHRASE),
        "{}",
        attempt.output
    );
    assert!(elapsed >= STALL, "{elapsed:?}");
    assert!(
        elapsed < STALL * SILENCE_WINDOWS + GRACE + STOP_SLACK,
        "{elapsed:?}"
    );
    remove(root.as_path());
}

/// A server that took the connection and says nothing for longer than the stall window is a connected remote,
/// not a stalled push:
/// the wrapper does not stop the push for time,
/// and the push ends when the server lets the connection go.
///
/// The fixture lets the connection go only when this control says so,
/// so the claim is an ordering and never a clock:
/// the push is still running after the server has kept the connection open and silent for several stall windows,
/// and it ends only once the server lets go.
/// A fixture that closed the connection first,
/// or that never took it,
/// is named as that,
/// which is what the fixture's own 4 s sleep could not tell from a wrapper that stopped the push.
#[test]
fn a_server_that_holds_the_connection_without_answering_is_waited_for() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("a local listener");
    let port: u16 = listener.local_addr().expect("its address").port();
    let silence: Duration = STALL * SILENCE_WINDOWS;
    let (reached, arriving) = std::sync::mpsc::channel::<Reached>();
    let (let_go, letting_go) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        // What:
        //  Take every connection the push opens, read what it sends, answer nothing, and hold all of them until this
        //  control lets go.
        // Why:
        //  A fixture that holds one connection and refuses to take another leaves the second one to the kernel's backlog,
        //  where nobody answers it, and an accept that failed used to end the thread in silence,
        // which is a push that failed for the fixture's sake and read as a wrapper that stopped it.
        listener
            .set_nonblocking(true)
            .expect("the fixture's listener can be looked at between two readers");
        let mut held: Vec<std::net::TcpStream> = Vec::new();
        let mut told: bool = false;
        let mut sink: [u8; 4096] = [0; 4096];
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _blocking = stream.set_nonblocking(false);
                    let _timeout = stream.set_read_timeout(Some(READ_SLICE));
                    if !told && reached.send(Reached::Connected).is_err() {
                        return;
                    }
                    told = true;
                    held.push(stream);
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(error) => {
                    let _sent = reached.send(Reached::Failed(error));
                    return;
                }
            }
            for stream in &mut held {
                let _read = stream.read(&mut sink);
            }
            if letting_go.try_recv().is_ok() {
                return;
            }
            std::thread::sleep(READ_SLICE);
        }
    });
    let root: PathBuf = fixture("slow-server-holds-connection");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            format!("http://127.0.0.1:{port}/silent.git").as_str(),
        ],
    );
    std::thread::scope(|scope| {
        let push = scope.spawn(|| {
            return run(
                repo.as_path(),
                Patience::Progress {
                    stall: STALL,
                    connected: Duration::ZERO,
                },
            );
        });
        // The arrival is waited for as long as the push runs and no longer: a push that ends first is reported with its own
        //  output, which is the difference between a fixture that lost the connection and a Git that gave up.
        let arrival: Reached = loop {
            match arriving.recv_timeout(READ_SLICE) {
                Ok(answer) => break answer,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    let _let_go = let_go.send(());
                    let (attempt, elapsed): (PushAttempt, Duration) =
                        push.join().expect("the push thread ends");
                    panic!(
                        "the fixture's server thread ended before this control let the connection go, and the push ended after {elapsed:?} with {}: {}",
                        attempt.exit_code, attempt.output
                    );
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) if push.is_finished() => {
                    let _let_go = let_go.send(());
                    let (attempt, elapsed): (PushAttempt, Duration) =
                        push.join().expect("the push thread ends");
                    panic!(
                        "the push ended before the fixture's listener took its connection: after {elapsed:?} with {}: {}",
                        attempt.exit_code, attempt.output
                    );
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            }
        };
        if let Reached::Failed(error) = arrival {
            let _let_go = let_go.send(());
            let (attempt, elapsed): (PushAttempt, Duration) =
                push.join().expect("the push thread ends");
            panic!(
                "the fixture's listener refused the push's connection ({error}), and the push ended after {elapsed:?} with {}: {}",
                attempt.exit_code, attempt.output
            );
        }
        // The connection is open and silent for longer than several stall windows. A wrapper that stopped the push for time
        //  would have ended it by now, and so would a Git that gave up on its own.
        std::thread::sleep(silence);
        let ended_while_held: bool = push.is_finished();
        let _let_go = let_go.send(());
        let (attempt, elapsed): (PushAttempt, Duration) =
            push.join().expect("the push thread ends");
        assert!(
            !ended_while_held,
            "the push ended while the server still held the connection, so the wrapper stopped it or Git gave up on its own: after {elapsed:?} \
             with {}: {}",
            attempt.exit_code, attempt.output
        );
        assert_ne!(
            attempt.exit_code, STOPPED_EXIT_CODE,
            "the wrapper did not stop a connected push: {}",
            attempt.output
        );
        assert!(
            !attempt.output.contains("limit=stall"),
            "{}",
            attempt.output
        );
        assert!(
            attempt.output.contains(WAIT_NOTE_PHRASE),
            "the output names the wait: {}",
            attempt.output
        );
    });
    server.join().expect("the fixture's server thread ends");
    remove(root.as_path());
}

/// The variable a control sets to shorten the window a connected run may stay silent for;
/// no shipped run sets it.
const WINDOW_VARIABLE: &str = "CLI_GIT_TEST_ONLY_CONNECTED_WINDOW_SECONDS";

/// The connected window a control asks for,
/// in whole seconds.
const CONTROL_WINDOW_SECONDS: u64 = 2;

/// How many connected windows the fixture holds its connection open and silent before it lets go,
/// so a wrapper that stopped the push is told apart from a fixture that ended it.
const WINDOWS_HELD: u32 = 3;

/// Run the push under a patience and the environment a control needs besides,
/// with its time.
fn run_with(
    repo: &std::path::Path,
    patience: Patience,
    extra: &[(&str, &str)],
) -> (PushAttempt, Duration) {
    let mut environment: Vec<(OsString, OsString)> = scratch_environment();
    for (name, value) in extra {
        environment.push((OsString::from(name), OsString::from(value)));
    }
    let started: Instant = Instant::now();
    let attempt: PushAttempt =
        run_bounded_push(push_command(repo), patience, GRACE, environment.as_slice())
            .expect("runs");
    return (attempt, started.elapsed());
}

/// What:
///  A push to a server that takes the connection and answers nothing is ended at the connected window,
///  although the helper that holds the connection uses processor time while it waits,
///  and the stop names the server and the window.
/// Why:
///   The audit's F8 measured the service's push to such a server running for 290 to 330 seconds with a 150 second
///  window,
/// and the helper's own polling ticks were why:
/// the clock counted them as work,
/// so the silence it measures never reached the window.
///  The fixture holds the connection for several windows before it lets go,
/// so an ending before that is the wrapper's and never the server's.
#[test]
fn a_server_that_takes_the_connection_and_answers_nothing_is_ended_at_the_connected_window() {
    let listener: std::net::TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("a local listener");
    let port: u16 = listener.local_addr().expect("its address").port();
    let (reached, arriving) = std::sync::mpsc::channel::<Reached>();
    let (let_go, letting_go) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        // Take the connection, read what the push sends, answer nothing, and hold it until this control lets go.
        listener
            .set_nonblocking(true)
            .expect("the fixture's listener can be looked at between two readers");
        let mut held: Vec<std::net::TcpStream> = Vec::new();
        let mut told: bool = false;
        let mut sink: [u8; 4096] = [0; 4096];
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    let _blocking = stream.set_nonblocking(false);
                    let _timeout = stream.set_read_timeout(Some(READ_SLICE));
                    if !told && reached.send(Reached::Connected).is_err() {
                        return;
                    }
                    told = true;
                    held.push(stream);
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(error) => {
                    let _sent = reached.send(Reached::Failed(error));
                    return;
                }
            }
            for stream in &mut held {
                let _read = stream.read(&mut sink);
            }
            if letting_go.try_recv().is_ok() {
                return;
            }
            std::thread::sleep(READ_SLICE);
        }
    });
    let root: PathBuf = fixture("silent-server-window");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            format!("http://127.0.0.1:{port}/silent.git").as_str(),
        ],
    );
    let window: Duration = Duration::from_secs(CONTROL_WINDOW_SECONDS);
    let window_value: String = CONTROL_WINDOW_SECONDS.to_string();
    let extra: [(&str, &str); 1] = [(WINDOW_VARIABLE, window_value.as_str())];
    std::thread::scope(|scope| {
        let push = scope.spawn(|| {
            return run_with(
                repo.as_path(),
                Patience::Progress {
                    stall: STALL,
                    connected: Duration::ZERO,
                },
                extra.as_slice(),
            );
        });
        let arrival: Reached = arriving
            .recv_timeout(STOP_SLACK)
            .expect("the fixture's listener took the push's connection");
        if let Reached::Failed(error) = arrival {
            let _let_go = let_go.send(());
            let (attempt, elapsed): (PushAttempt, Duration) =
                push.join().expect("the push thread ends");
            panic!(
                "the fixture's listener refused the push's connection ({error}), and the push ended after {elapsed:?} with {}: {}",
                attempt.exit_code, attempt.output
            );
        }
        std::thread::sleep(window * WINDOWS_HELD);
        let ended_while_held: bool = push.is_finished();
        let _let_go = let_go.send(());
        let (attempt, elapsed): (PushAttempt, Duration) =
            push.join().expect("the push thread ends");
        assert!(
            ended_while_held,
            "the push was still running while the server held the connection open and silent for {:?}, so the wrapper did not end it at its window: {}: {}",
            window * WINDOWS_HELD,
            attempt.exit_code,
            attempt.output
        );
        assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE, "{}", attempt.output);
        assert!(
            attempt.output.contains("limit=connected"),
            "the stop names the connected window: {}",
            attempt.output
        );
        assert!(
            attempt
                .output
                .contains(&format!("to the server `127.0.0.1:{port}`")),
            "the stop names the server: {}",
            attempt.output
        );
        // The line names the window that ended it, which is the one this control set and not the stall window beside it.
        assert!(
            attempt.output.contains(&format!(
                "open for {CONTROL_WINDOW_SECONDS} seconds with nothing moving"
            )),
            "the stop names the window it was ended by: {}",
            attempt.output
        );
        assert!(
            attempt.output.contains(WAIT_NOTE_PHRASE),
            "the output names the wait: {}",
            attempt.output
        );
        assert!(
            elapsed >= window && elapsed < window + STOP_SLACK,
            "ended near its window: {elapsed:?}"
        );
    });
    server.join().expect("the fixture's server thread ends");
    remove(root.as_path());
}

/// A server check that outlasts several stall windows does not stop the push,
/// and no total time does:
/// it lands.
#[test]
fn a_push_over_http_is_not_stopped_for_time_while_the_server_checks() {
    let root: PathBuf = fixture("slow-server-no-ceiling");
    let projects: PathBuf = root.join("projects");
    std::fs::create_dir(&projects).expect("projects");
    let remote: PathBuf = silent_remote(projects.as_path(), STALL * SILENCE_WINDOWS);
    let server: SmartHttp = SmartHttp::start(projects.as_path());
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            format!("http://127.0.0.1:{}/remote.git", server.port()).as_str(),
        ],
    );
    let (attempt, elapsed): (PushAttempt, Duration) = run(
        repo.as_path(),
        Patience::Progress {
            stall: STALL,
            connected: Duration::ZERO,
        },
    );
    assert_eq!(attempt.exit_code, 0, "{}", attempt.output);
    assert!(
        elapsed >= STALL * SILENCE_WINDOWS,
        "the push waited out the server's silence: {elapsed:?}"
    );
    assert_eq!(
        git_text(remote.as_path(), &["rev-parse", "main"]),
        git_text(repo.as_path(), &["rev-parse", "main"]),
        "the commit arrived"
    );
    drop(server);
    remove(root.as_path());
}

/// The low-speed time in seconds that the wrapper used to give a push (`GIT_HTTP_LOW_SPEED_TIME`),
/// kept here only to put the silence past it.
const FORMER_LOW_SPEED_SECONDS: u64 = 60;

/// The low-speed limit in bytes per second that the wrapper used to give a push (`GIT_HTTP_LOW_SPEED_LIMIT`).
const FORMER_LOW_SPEED_BYTES: &str = "1000";

/// How much longer than the wrapper's former low-speed cutoff the server's check stays silent.
const PAST_THE_CUTOFF: Duration = Duration::from_secs(5);

/// The low-speed time a person sets in the control that proves the person's own value still applies,
/// in whole seconds.
const PERSON_LOW_SPEED_SECONDS: u64 = 2;

/// How many times the person's low-speed time the server's check stays silent in that control.
const PERSON_SILENCE_FACTOR: u32 = 6;

/// The coordinator of the wrapper's own push for the repository,
/// as the service builds it:
/// the stall window of the controls in its environment,
/// and whatever the person set besides.
fn push_git(
    repo: &std::path::Path,
    person: &[(&str, &str)],
) -> PushGit {
    let mut environment: Vec<(OsString, OsString)> = [
        ("PATH", "/usr/bin:/bin"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ("GIT_TERMINAL_PROMPT", "0"),
        (PUSH_DEADLINE_VARIABLE, "1"),
    ]
    .iter()
    .chain(person.iter())
    .map(|(name, value)| {
        return (OsString::from(name), OsString::from(value));
    })
    .collect();
    environment.extend(scratch_environment());
    return PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from(REAL_GIT),
        cwd: repo.to_path_buf(),
        environment,
        lfs: false,
    };
}

/// A silent HTTP server and a repository that pushes to it,
/// for a silence of `silence`.
fn http_stage(
    name: &str,
    silence: Duration,
) -> (PathBuf, PathBuf, PathBuf, SmartHttp) {
    let root: PathBuf = fixture(name);
    let projects: PathBuf = root.join("projects");
    std::fs::create_dir(&projects).expect("projects");
    let remote: PathBuf = silent_remote(projects.as_path(), silence);
    let server: SmartHttp = SmartHttp::start(projects.as_path());
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            format!("http://127.0.0.1:{}/remote.git", server.port()).as_str(),
        ],
    );
    return (root, repo, remote, server);
}

/// The wrapper's own push,
/// as the service runs it.
fn run_wrapper_push(git: &PushGit) -> (PushAttempt, Duration) {
    let started: Instant = Instant::now();
    let arguments: Vec<OsString> = ["push", "origin", "main"]
        .iter()
        .map(OsString::from)
        .collect();
    let attempt: PushAttempt = run_push(git, arguments.as_slice()).expect("runs");
    return (attempt, started.elapsed());
}

/// A server check that stays silent past the 60 seconds after which the wrapper used to have Git end an HTTP transfer lands on
///  the first try:
/// the wrapper's push sets no low-speed limit of its own,
/// so nothing but the server or TCP ends the wait.
#[test]
fn a_push_over_http_waits_past_the_old_low_speed_cutoff_and_lands() {
    let cutoff: Duration = Duration::from_secs(FORMER_LOW_SPEED_SECONDS);
    let (root, repo, remote, server) =
        http_stage("slow-server-past-cutoff", cutoff + PAST_THE_CUTOFF);
    let (attempt, elapsed): (PushAttempt, Duration) =
        run_wrapper_push(&push_git(repo.as_path(), &[]));
    assert_eq!(attempt.exit_code, 0, "{}", attempt.output);
    assert!(
        elapsed >= cutoff,
        "the push waited past the cutoff: {elapsed:?}"
    );
    assert!(
        attempt.output.contains(WAIT_NOTE_PHRASE),
        "{}",
        attempt.output
    );
    assert_eq!(
        git_text(remote.as_path(), &["rev-parse", "main"]),
        git_text(repo.as_path(), &["rev-parse", "main"]),
        "the commit arrived"
    );
    drop(server);
    remove(root.as_path());
}

/// A low-speed limit and time the person set reach Git unchanged,
/// so they still end a silent HTTP wait:
/// a person who wants a shorter cutoff has it,
/// and the wrapper's push neither adds nor lengthens one.
#[test]
fn a_low_speed_setting_the_person_made_still_ends_a_silent_http_wait() {
    let person_time: Duration = Duration::from_secs(PERSON_LOW_SPEED_SECONDS);
    let silence: Duration = person_time * PERSON_SILENCE_FACTOR;
    let (root, repo, _remote, server) = http_stage("slow-server-person-cutoff", silence);
    let seconds: String = PERSON_LOW_SPEED_SECONDS.to_string();
    let git: PushGit = push_git(
        repo.as_path(),
        &[
            ("GIT_HTTP_LOW_SPEED_LIMIT", FORMER_LOW_SPEED_BYTES),
            ("GIT_HTTP_LOW_SPEED_TIME", seconds.as_str()),
        ],
    );
    let (attempt, elapsed): (PushAttempt, Duration) = run_wrapper_push(&git);
    assert_ne!(attempt.exit_code, 0, "{}", attempt.output);
    assert_ne!(
        attempt.exit_code, STOPPED_EXIT_CODE,
        "Git ended it, not the wrapper: {}",
        attempt.output
    );
    assert!(
        attempt.output.to_lowercase().contains("too slow"),
        "{}",
        attempt.output
    );
    assert!(
        elapsed < silence,
        "the person's cutoff ended the wait before the server's check did: {elapsed:?}"
    );
    drop(server);
    remove(root.as_path());
}

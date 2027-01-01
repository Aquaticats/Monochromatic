//! What:
//!  Drives the full scenario service lifecycle and records one typed fixture observation.
//! Why:
//!  The recording module keeps the lifecycle test body short while exercising every member in capture order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using service = await startScenarioService({ root });
//! const record = { initial, bind, ensureRunningWhileRunning, stalled, resumed, killed, restarted, ... };
//! ```

/// Import the short-root,
/// environment,
/// event and normalization helpers.
/// What:
///     They create the disposable root,
/// build the complete environment,
/// wait for the listening event and normalize paths and pids.
/// Why:
///     Every step records the same placeholder spelling as the captured lifecycle fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = scenarioRuntimeDirectory(root);
/// const normalize = makeNormalizer(root, runtime, pids);
/// ```
use super::concurrent_service_normalization::Normalizer;
use super::concurrent_service_observation::{
    BindObservation,
    DisposedObservation,
    InitialObservation,
    InitialPidObservation,
    KilledObservation,
    LaunchObservation,
    LifecycleObservation,
    RestartAfterExitObservation,
    StallObservation,
    UnchangedObservation,
};
use super::{
    ShortRoot,
    error_record,
    helper_environment,
    kill_outside,
    pid_token,
    service_config,
    wait_for_listening,
};

/// Import the public scenario service surface.
/// What:
///     `start_scenario_service`,
/// `ScenarioService` and `listening` are the production behavior under test.
/// Why:
///     Every launch goes through the real helper and shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startScenarioService } from './service-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_service::{
    ScenarioService,
    start_scenario_service,
};
use git_policy_cli_e2e::concurrent_service_connection::listening;

/// Import the deterministic path helpers and timing defaults.
/// What:
///     The runtime directory,
/// instance name and socket path are computed independently for assertions.
/// Why:
///     The observation must name the same deterministic paths the service computes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtime = scenarioRuntimeDirectory(root);
/// const instance = await instanceOf('/usr/bin');
/// ```
use git_policy_cli_e2e::concurrent_service_model::ScenarioServiceTiming;
use git_policy_cli_e2e::concurrent_service_paths::{
    instance_of,
    scenario_runtime_directory,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;

/// Import filesystem stat reads for the stopped process state.
/// What:
///     `read_to_string` reads `/proc/<pid>/stat` to see the state letter.
/// Why:
///     The fixture records whether `SIGSTOP` and `SIGCONT` took effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(`/proc/${pid}/stat`, 'utf8');
/// ```
use std::fs;

/// Import path views and owned buffers.
/// What:
///     `Path` borrows fixed paths and `PathBuf` owns the root,
/// runtime and socket.
/// Why:
///     Bind and connection probes borrow paths without owning them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = await mkdtemp(...);
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the bounded wait primitives.
/// What:
///     `Duration` bounds the state polls and `Instant` reads the monotonic clock.
/// Why:
///     A process state that never changes fails the test instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now() + 5000
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Read the kernel state letter from `/proc/<pid>/stat`,
///  or `None` when gone.
/// Why:
///  `SIGSTOP` is visible as state `T` and `SIGCONT` ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stat = readFileSync(`/proc/${pid}/stat`, 'utf8');
/// return stat.slice(stat.lastIndexOf(')') + 2)[0];
/// ```
fn process_state(pid: u32) -> Option<char> {
    let text: String = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let close: usize = text.rfind(')')?;
    return text.get(close + 2..)?.chars().next();
}

/// What:
///  Wait,
///  bounded,
///  until a process is stopped (`T`) or no longer stopped.
/// Why:
///  The kernel takes a moment to deliver `SIGSTOP` and `SIGCONT`,
///  so the recording polls the state letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while ((await state(pid) === 'T') !== stopped) await sleep(5);
/// ```
async fn wait_stopped(
    pid: u32,
    stopped: bool,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    loop {
        let state: Option<char> = process_state(pid);
        let matches: bool = match state {
            Some('T') => stopped,
            Some(_) => !stopped,
            None => !stopped,
        };
        if matches {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "process {pid} reached stopped={stopped}"
        );
        // What: `tokio::time::sleep` yields to other tasks while polling the process state.
        // Why:  The background exit task and the helper process keep running during the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(5);
        // ```
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// What:
///  Drive every lifecycle member in capture order and return the normalized observation record.
/// Why:
///  One function keeps all step snapshots consistent and the test compares its JSON value with the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the lifecycle capture sequence
/// ```
pub async fn record_lifecycle() -> LifecycleObservation {
    let short: ShortRoot = ShortRoot::new("cs-life-");
    let runtime: PathBuf = short.runtime.clone();
    let root: PathBuf = short.root.clone();
    let mut normalize: Normalizer = Normalizer::new(root.as_path(), runtime.as_path());
    let service: ScenarioService = start_scenario_service(service_config(
        &short,
        helper_environment(&short, false, false),
        None,
        ScenarioServiceTiming::default(),
    ));
    let expected_runtime: PathBuf = scenario_runtime_directory(root.as_path());
    let initial_pid_error: String = match service.pid() {
        Ok(pid) => panic!("pid before bind returned {pid}"),
        Err(message) => normalize.normalize_text(message.as_str()),
    };
    let initial: InitialObservation = InitialObservation {
        runtime: normalize.normalize_text(service.runtime.to_string_lossy().as_ref()),
        runtime_matches: service.runtime == expected_runtime,
        has_exited: service.has_exited(),
        log: normalize.normalize_text(service.log().as_str()),
        pid: InitialPidObservation {
            ok: false,
            error: error_record(initial_pid_error),
        },
    };

    service
        .bind(Path::new("/usr/bin"))
        .await
        .expect("bind succeeds");
    let (pid1, token1): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid1).await;
    let instance: String = instance_of(Path::new("/usr/bin"));
    let socket: PathBuf = socket_path(runtime.as_path(), instance.as_str());
    let bind: BindObservation = BindObservation {
        instance,
        socket: normalize.normalize_text(socket.to_string_lossy().as_ref()),
        pid: token1,
        has_exited: service.has_exited(),
        log: normalize.normalize_text(service.log().as_str()),
        listening: listening(socket.as_path())
            .await
            .expect("the bound socket probe succeeds"),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    let before_pid: u32 = service.pid().expect("a service is running");
    let before_log: String = service.log();
    let before_events: usize = short.events().len();
    service
        .ensure_running()
        .await
        .expect("ensureRunning while running succeeds");
    let ensure_running_while_running: UnchangedObservation = UnchangedObservation {
        same_pid: service.pid().expect("the pid is readable") == before_pid,
        same_log: service.log() == before_log,
        same_events: short.events().len() == before_events,
    };

    service.stall().expect("stall sends SIGSTOP");
    wait_stopped(pid1, true).await;
    let stalled: StallObservation = StallObservation {
        stopped: process_state(pid1) == Some('T'),
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the frozen listener probe succeeds"),
    };
    service.resume().expect("resume sends SIGCONT");
    wait_stopped(pid1, false).await;
    let resumed: StallObservation = StallObservation {
        stopped: process_state(pid1) == Some('T'),
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the resumed listener probe succeeds"),
    };

    service.kill().await.expect("kill sends SIGKILL");
    let killed: KilledObservation = KilledObservation {
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the dead socket probe succeeds"),
        socket_file_exists: socket.exists(),
        pid: normalize.token_for(service.pid().expect("the dead pid remains readable")),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    service.restart(None).await.expect("plain restart succeeds");
    let (pid2, token2): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid2).await;
    let restarted: LaunchObservation = LaunchObservation {
        pid: token2,
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the restarted socket probe succeeds"),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    service
        .restart(Some("after-ref"))
        .await
        .expect("faulted restart succeeds");
    let (pid3, token3): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid3).await;
    let restarted_with_fault: LaunchObservation = LaunchObservation {
        pid: token3,
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the faulted socket probe succeeds"),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    service
        .restart(None)
        .await
        .expect("restart without fault succeeds");
    let (pid4, token4): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid4).await;
    let restarted_without_fault: LaunchObservation = LaunchObservation {
        pid: token4,
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the clear-fault socket probe succeeds"),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    let external_pid: u32 = service.pid().expect("the fourth service runs");
    kill_outside(external_pid);
    service
        .restart_after_exit()
        .await
        .expect("restartAfterExit succeeds");
    let (pid5, token5): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid5).await;
    let restart_after_exit: RestartAfterExitObservation = RestartAfterExitObservation {
        pid: token5,
        differs_from_killed: pid5 != external_pid,
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the recovered socket probe succeeds"),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    service.kill().await.expect("second kill succeeds");
    service
        .ensure_running()
        .await
        .expect("ensureRunning after exit succeeds");
    let (pid6, token6): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid6).await;
    let ensure_running_after_exit: LaunchObservation = LaunchObservation {
        pid: token6,
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the ensured socket probe succeeds"),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };

    service.dispose().await.expect("dispose stops the service");
    let disposed: DisposedObservation = DisposedObservation {
        has_exited: service.has_exited(),
        listening: listening(socket.as_path())
            .await
            .expect("the disposed socket probe succeeds"),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };
    let disposed_pid: u32 = service.pid().expect("the disposed pid remains readable");
    let disposed_log: String = service.log();
    let disposed_events: usize = short.events().len();
    service
        .restart_after_exit()
        .await
        .expect("restartAfterExit after dispose returns");
    let after_dispose_restart_after_exit: UnchangedObservation = UnchangedObservation {
        same_pid: service.pid().expect("the disposed pid remains readable") == disposed_pid,
        same_log: service.log() == disposed_log,
        same_events: short.events().len() == disposed_events,
    };

    return LifecycleObservation {
        initial,
        bind,
        ensure_running_while_running,
        stalled,
        resumed,
        killed,
        restarted,
        restarted_with_fault,
        restarted_without_fault,
        restart_after_exit,
        ensure_running_after_exit,
        disposed,
        after_dispose_restart_after_exit,
    };
}

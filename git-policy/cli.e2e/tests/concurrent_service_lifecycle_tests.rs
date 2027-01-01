//! What:
//!  Captured-fixture controls for the scenario commit service lifecycle and its native helper.
//! Why:
//!  The lifecycle must match the TypeScript fixture's paths,
//!  launch arguments,
//!  fault handling,
//!  signals,
//!  restart behavior and startup failure while launching a real helper through the shared supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // service-fixture lifecycle cases against the captured reference
//! ```

use monochromatic_empty_home as _;

/// Import the shared test support modules.
/// What:
///  `concurrent_service_support` provides short roots,
/// helper events,
/// normalization and recording.
/// Why:
///  The lifecycle cases share one disposable root builder and one fixture normalizer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startScenarioService, listening } from './service-fixture.ts';
/// ```
mod concurrent_service_support;

/// Import the recording function and normalization helper.
/// What:
///  `record_lifecycle` drives the full sequence and `Normalizer` builds placeholder strings.
/// Why:
///  The main test compares one typed record and the smaller tests normalize their errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await recordLifecycle();
/// ```
use concurrent_service_support::concurrent_service_lifecycle_recording::record_lifecycle;
use concurrent_service_support::concurrent_service_normalization::Normalizer;

/// Import the observation records constructed by the smaller tests.
/// What:
///  `BindFailureObservation`,
/// `StartupFailureObservation` and `InitialFaultObservation` match the fixture subtrees.
/// Why:
///  Startup rejection and initial fault are separate captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { runtime, bind, pid, hasExited, log, events };
/// ```
use concurrent_service_support::concurrent_service_observation::{
    BindFailureObservation,
    InitialFaultObservation,
    StartupFailureObservation,
};

/// Import the short-root,
/// fixture,
/// config and comparison helpers.
/// What:
///  They create disposable roots,
/// build the complete environment and serialize records to JSON values.
/// Why:
///  Every test supplies the native helper binary,
/// a short socket parent and a fixed environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = await mkdtemp(...);
/// ```
use concurrent_service_support::{
    ShortRoot,
    as_value,
    error_record,
    helper_environment,
    lifecycle_fixture,
    pid_token,
    service_config,
    wait_for_listening,
};

/// Import the public scenario service functions under test.
/// What:
///  `start_scenario_service`,
/// `ScenarioService` and `listening` are the production surface exercised here.
/// Why:
///  The controls launch the real helper through the public API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using service = await startScenarioService({ root });
/// ```
/// Exercise the service bind used by live checkout creation.
use git_policy_cli_e2e::concurrent_repository_model::ScenarioServiceBinding;
use git_policy_cli_e2e::concurrent_service::{
    ScenarioService,
    start_scenario_service,
};
use git_policy_cli_e2e::concurrent_service_connection::listening;

/// Import the deterministic path helpers and timing defaults.
/// What:
///  `instance_of`,
/// `socket_path` and `ScenarioServiceTiming` build expected paths and bounds.
/// Why:
///  Tests assert the same runtime,
/// socket and fault behavior as the TypeScript fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { instanceOf } from './service-launch-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_service_model::ScenarioServiceTiming;
use git_policy_cli_e2e::concurrent_service_paths::instance_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;

/// Import the JSON fixture value type.
/// What:
///  `Value` holds the captured top-level fixture document and its subtrees.
/// Why:
///  Each test compares one JSON value against a named fixture section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;

/// Import path views.
/// What:
///  `Path` borrows fixed paths such as `/usr/bin` and socket paths.
/// Why:
///  Bind and connection probes borrow paths without owning them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// service.bind({ gitDir: '/usr/bin' });
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import one duration for the deadline control.
/// What:
///  `Duration` is a span of time (siblings `Instant` a clock mark and `u64` a plain count).
/// Why:
///  The deadline test shortens the start deadline so it runs quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { startDeadline: 60, stopDeadline: 1000, pollInterval: 5 }
/// ```
use std::time::Duration;

/// What:
///  Run the whole captured lifecycle sequence and compare it with the fixture.
/// Why:
///  One scenario service must match every member,
///  observation and helper event of the TypeScript reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the lifecycle capture sequence against service_lifecycle_cases.json
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lifecycle_matches_captured_reference() {
    let reference: Value = lifecycle_fixture();
    let actual = record_lifecycle().await;
    assert_eq!(as_value(&actual), reference["lifecycle"]);
}

/// What:
///  Binding a helper that exits before listening returns the socket path and startup log.
/// Why:
///  Startup fault handling must report the rejection,
///  exit state,
///  log and helper event exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(service.bind({ gitDir })).rejects.toThrow('the commit service did not listen at');
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn startup_failure_matches_captured_reference() {
    let reference: Value = lifecycle_fixture();
    let short: ShortRoot = ShortRoot::new("cs-fail-");
    let runtime: PathBuf = short.runtime.clone();
    let root: PathBuf = short.root.clone();
    let mut normalize: Normalizer = Normalizer::new(root.as_path(), runtime.as_path());
    let service: ScenarioService = start_scenario_service(service_config(
        &short,
        helper_environment(&short, true, false),
        None,
        ScenarioServiceTiming::default(),
    ));
    let bind_error: String = ScenarioServiceBinding::bind(&service, Path::new("/usr/bin"))
        .await
        .expect_err("the refusing helper fails the bind");
    let pid: u32 = service.pid().expect("the refusing process keeps its pid");
    let token: String = normalize.token_for(pid);
    let record = StartupFailureObservation {
        runtime: normalize.normalize_text(service.runtime.to_string_lossy().as_ref()),
        bind: BindFailureObservation {
            ok: false,
            error: error_record(normalize.normalize_text(bind_error.as_str())),
        },
        pid: token,
        has_exited: service.has_exited(),
        log: normalize.normalize_text(service.log().as_str()),
        events: normalize.normalize_events(short.events().as_slice()),
    };
    service
        .dispose()
        .await
        .expect("dispose after failed bind succeeds");
    assert_eq!(as_value(&record), reference["startupFailure"]);
}

/// What:
///  A fault supplied at construction reaches the first bind launch.
/// Why:
///  The initial fault must appear in the helper environment,
///  log and recorded event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using service = await startScenarioService({ root, fault: 'after-intent' });
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn initial_fault_matches_captured_reference() {
    let reference: Value = lifecycle_fixture();
    let short: ShortRoot = ShortRoot::new("cs-fault-");
    let runtime: PathBuf = short.runtime.clone();
    let root: PathBuf = short.root.clone();
    let mut normalize: Normalizer = Normalizer::new(root.as_path(), runtime.as_path());
    let service: ScenarioService = start_scenario_service(service_config(
        &short,
        helper_environment(&short, false, false),
        Some("after-intent"),
        ScenarioServiceTiming::default(),
    ));
    ScenarioServiceBinding::bind(&service, Path::new("/usr/bin"))
        .await
        .expect("bind succeeds");
    let (pid, token): (u32, String) = pid_token(&service, &mut normalize);
    wait_for_listening(&short, pid).await;
    let instance: String = instance_of(Path::new("/usr/bin"));
    let socket: PathBuf = socket_path(runtime.as_path(), instance.as_str());
    let runtime_text: String = normalize.normalize_text(service.runtime.to_string_lossy().as_ref());
    let log_text: String = normalize.normalize_text(service.log().as_str());
    let events: Vec<Value> = normalize.normalize_events(short.events().as_slice());
    let has_exited: bool = service.has_exited();
    let listening_now: bool = listening(socket.as_path())
        .await
        .expect("the armed socket probe succeeds");
    service
        .dispose()
        .await
        .expect("dispose stops the armed service");
    let record = InitialFaultObservation {
        runtime: runtime_text,
        pid: token,
        has_exited,
        listening: listening_now,
        log: log_text,
        events,
        disposed_has_exited: service.has_exited(),
    };
    assert_eq!(as_value(&record), reference["initialFault"]);
}

/// What:
///  A live helper that never listens fails bind at the configured start deadline.
/// Why:
///  Startup fault handling covers both an exited process and the deadline branch without waiting thirty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // helper stays alive without binding, bind rejects at the deadline
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_deadline_rejects_a_live_non_listener() {
    // A machine may need longer than a deadline to start the helper at all, and then its log is still empty.
    // The first deadline that leaves room for the helper's first line decides, so a quick machine waits only for the first.
    let mut carried_the_log: bool = false;
    let mut last_error: String = String::new();
    for milliseconds in [60, 500, 4_000] {
        let short: ShortRoot = ShortRoot::new("cs-deadline-");
        let timing = ScenarioServiceTiming {
            start_deadline: Duration::from_millis(milliseconds),
            stop_deadline: Duration::from_secs(1),
            poll_interval: Duration::from_millis(5),
        };
        let service: ScenarioService = start_scenario_service(service_config(
            &short,
            helper_environment(&short, false, true),
            None,
            timing,
        ));
        last_error = ScenarioServiceBinding::bind(&service, Path::new("/usr/bin"))
            .await
            .expect_err("a live non-listener reaches the deadline");
        assert!(
            last_error.starts_with("the commit service did not listen at "),
            "deadline error names the socket and log: {last_error}"
        );
        assert!(!service.has_exited(), "the non-listener is still alive");
        service
            .dispose()
            .await
            .expect("dispose ends the non-listening helper");
        assert!(service.has_exited(), "disposal ends the helper");
        carried_the_log = last_error.contains("context-service: started instance=");
        if carried_the_log {
            break;
        }
    }
    assert!(
        carried_the_log,
        "deadline error carries the startup log: {last_error}"
    );
}

/// What:
///  Calling pid,
///  stall or resume before bind reports the missing service and kill or dispose is harmless.
/// Why:
///  These rejected and no-op branches are part of the lifecycle surface even though the fixture records only the pid error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = await startScenarioService({ root });
/// expect(() => service.pid()).toThrow('the scenario has no running commit service');
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_service_members_report_or_return_safely() {
    let short: ShortRoot = ShortRoot::new("cs-empty-");
    let service: ScenarioService = start_scenario_service(service_config(
        &short,
        helper_environment(&short, false, false),
        None,
        ScenarioServiceTiming::default(),
    ));
    assert_eq!(
        service.pid().expect_err("pid without a service fails"),
        "the scenario has no running commit service"
    );
    assert_eq!(
        service.stall().expect_err("stall without a service fails"),
        "the scenario has no running commit service"
    );
    assert_eq!(
        service
            .resume()
            .expect_err("resume without a service fails"),
        "the scenario has no running commit service"
    );
    assert!(service.has_exited(), "no process counts as exited");
    assert_eq!(service.log(), "", "no process wrote a log");
    service
        .kill()
        .await
        .expect("kill without a process succeeds");
    service
        .dispose()
        .await
        .expect("dispose without a process succeeds");
}

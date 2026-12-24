//! What:
//!  Disposable short roots,
//!  helper event reading and normalization for the scenario service tests.
//! Why:
//!  Unix socket paths must stay short,
//!  the native helper records JSONL events,
//!  and captured fixtures replace temporary roots and process numbers with placeholders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // root, records and pid normalization helpers used by the lifecycle tests
//! ```

/// Import the observation structs compared with the captured fixture.
/// What:
///     The submodule holds typed serde records matching the fixture field names.
/// Why:
///     The lifecycle test serializes typed observations instead of untyped maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // typed observation records
/// ```
pub mod concurrent_service_observation;

/// Import the shared serialization derive.
/// What:
///     `Serialize` lets `as_value` convert any typed observation record to JSON.
/// Why:
///     Each test compares one serialized record against a fixture subtree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(record)
/// ```
use serde::Serialize;

/// Import the error observation record type.
/// What:
///     `ErrorRecord` holds the captured error class name and message.
/// Why:
///     Rejected pid and bind calls are built as the same typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: 'Error', message }
/// ```
use concurrent_service_observation::ErrorRecord;

/// Import the second normalization submodule.
/// What:
///     The submodule replaces roots,
/// runtime paths and process IDs in strings and JSON events.
/// Why:
///     One normalizer is shared by every snapshot comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pid and path normalization
/// ```
pub mod concurrent_service_normalization;

/// Import the lifecycle recording module.
/// What:
///     The submodule drives the full lifecycle and returns one typed observation record.
/// Why:
///     The test body stays short and the recording module stays under the file line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await recordLifecycle();
/// ```
pub mod concurrent_service_lifecycle_recording;

/// Import the shared service constants and configuration type.
/// What:
///     `ScenarioServiceConfig` builds a service from supplied paths and environment,
///     and the helper variable names build deterministic test environments.
/// Why:
///     Every lifecycle test supplies the same complete environment and short-root paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startScenarioService } from './service-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_service::ScenarioService;
use git_policy_cli_e2e::concurrent_service_model::{
    HELPER_FAIL_START_VARIABLE,
    HELPER_NO_LISTEN_VARIABLE,
    HELPER_RECORD_DIRECTORY_VARIABLE,
    ScenarioServiceConfig,
    ScenarioServiceTiming,
};
use git_policy_cli_e2e::concurrent_service_paths::scenario_runtime_directory;

/// Import the JSON value and map types.
/// What:
///     `Value` is a dynamic JSON tree and `Map` its object form.
/// Why:
///     Helper JSONL events and fixture subtrees are read and compared as JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;

/// Import filesystem calls for fixture directories and cleanup.
/// What:
///     `create_dir_all` makes the short parent and case directories,
/// and `remove_dir_all` removes the runtime.
/// Why:
///     Every test root is disposable and its sibling runtime directory must not remain after the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(path, { recursive: true }); rmSync(runtime, { recursive: true, force: true });
/// ```
use std::fs;

/// Import the complete environment map type.
/// What:
///     `BTreeMap<String, String>` holds every child variable in sorted order.
/// Why:
///     The service receives a complete environment rather than inheriting the test runner's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { PATH: '/usr/bin:/bin', HOME: join(root, 'home'), ... };
/// ```
use std::collections::BTreeMap;

/// Import owned and borrowed path types.
/// What:
///     `PathBuf` owns the fixture root and `Path` borrows it for normalization.
/// Why:
///     The root must live through the service lifecycle and cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = await mkdtemp(...);
/// ```
use std::path::PathBuf;

/// Import the shared supervisor pidfd pin and process-record reader.
/// What:
///     `member_read` reads `/proc/<pid>/stat` and `PinnedMember::open` pins the found process.
/// Why:
///     External-kill controls signal the service through a pinned descriptor rather than a reused number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(service.pid(), 'SIGKILL');
/// ```
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    MemberRead,
    member_read,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    Pinned,
    PinnedMember,
};

/// Import the OS signal type for the external kill.
/// What:
///     `Signal::KILL` names the abrupt signal the lifecycle test sends from outside.
/// Why:
///     `restartAfterExit` must observe an external exit before launching again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 'SIGKILL');
/// ```
use rustix::process::Signal;

/// Import a duration for the bounded event wait.
/// What:
///     `Duration` is a time span (siblings `Instant` a clock mark and `u64` a plain count).
/// Why:
///     The test waits at most a fixed span for the helper's listening event file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // wait up to five seconds
/// ```
use std::time::Duration;

/// What:
///  Read the committed scenario service lifecycle fixture.
/// Why:
///  The test compares every normalized observation and helper event against the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('service_lifecycle_cases.json', 'utf8'))
/// ```
pub fn lifecycle_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/concurrent-service/service_lifecycle_cases.json"
    ))
    .expect("the service lifecycle fixture is JSON");
}

/// What:
///  One disposable scenario root directly under the short scratch parent.
/// Why:
///  The runtime directory is a sibling of the root,
///  so the parent path alone decides socket path length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using root = await mkdtemp(join(shortParent, 'cs-'));
/// ```
pub struct ShortRoot {
    /// The owned temporary directory handle whose drop removes the scenario root.
    _temporary: tempfile::TempDir,
    /// The scenario root path itself.
    pub root: PathBuf,
    /// The deterministic runtime directory that the service creates.
    pub runtime: PathBuf,
    /// The directory where the helper appends its JSONL events.
    pub records: PathBuf,
    /// The fixture HOME directory inside the root.
    pub home: PathBuf,
}

/// Methods that create a short root and remove its sibling runtime directory.
impl ShortRoot {
    /// What:
    ///  Create a fresh root under `$HOME/temp/agent` with records and home directories.
    /// Why:
    ///  The fixture root is short enough for a Unix socket path and has no unset helper directories.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mkdirSync(join(root, 'records'), { recursive: true });
    /// mkdirSync(join(root, 'home'), { recursive: true });
    /// ```
    pub fn new(prefix: &str) -> Self {
        let home_value = std::env::var_os("HOME").expect("HOME names the short fixture parent");
        let parent: PathBuf = PathBuf::from(home_value).join("temp").join("agent");
        fs::create_dir_all(parent.as_path()).expect("the short fixture parent is created");
        let temporary = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(parent)
            .expect("the short fixture root is created");
        let root: PathBuf = temporary.path().to_path_buf();
        let runtime: PathBuf = scenario_runtime_directory(root.as_path());
        let records: PathBuf = root.join("records");
        let home: PathBuf = root.join("home");
        fs::create_dir_all(records.as_path()).expect("the records directory is created");
        fs::create_dir_all(home.as_path()).expect("the home directory is created");
        return Self {
            _temporary: temporary,
            root,
            runtime,
            records,
            home,
        };
    }

    /// What:
    ///  The path of the helper events JSONL file.
    /// Why:
    ///  Every launch appends one line and tests read the file between steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// join(root, 'records', 'events.jsonl')
    /// ```
    pub fn events_path(&self) -> PathBuf {
        return self.records.join("events.jsonl");
    }

    /// What:
    ///  Read every helper event currently recorded,
    ///  parsing each JSONL line.
    /// Why:
    ///  The lifecycle fixture compares launch order,
    ///  arguments and fault per step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readFileSync(path, 'utf8').trim().split('\n').map(JSON.parse)
    /// ```
    pub fn events(&self) -> Vec<Value> {
        let path: PathBuf = self.events_path();
        let Ok(text) = fs::read_to_string(path.as_path()) else {
            return Vec::new();
        };
        let mut events: Vec<Value> = Vec::new();
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }
            let parsed: Value = serde_json::from_str(line).expect("a helper event line is JSON");
            events.push(parsed);
        }
        return events;
    }
}

/// What:
///  Remove the sibling runtime directory when the short root ends.
/// Why:
///  The runtime folder is outside the temporary root,
///  so the temporary directory's own drop cannot remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(runtime, { recursive: true, force: true });
/// ```
impl Drop for ShortRoot {
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = fs::remove_dir_all(self.runtime.as_path());
    }
}

/// What:
///  Build the complete deterministic environment for one helper launch.
/// Why:
///  The fixture records selected variables,
///  and controls opt into failure or no-listening modes with explicit switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: '/usr/bin:/bin', HOME: join(root, 'home'), CONCURRENT_SERVICE_HELPER_RECORD_DIR: join(root, 'records') }
/// ```
pub fn helper_environment(
    short: &ShortRoot,
    fail_start: bool,
    no_listen: bool,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    environment.insert("HOME".to_owned(), short.home.to_string_lossy().into_owned());
    environment.insert(
        HELPER_RECORD_DIRECTORY_VARIABLE.to_owned(),
        short.records.to_string_lossy().into_owned(),
    );
    if fail_start {
        environment.insert(HELPER_FAIL_START_VARIABLE.to_owned(), "1".to_owned());
    }
    if no_listen {
        environment.insert(HELPER_NO_LISTEN_VARIABLE.to_owned(), "1".to_owned());
    }
    return environment;
}

/// What:
///  Build the scenario service configuration for one short root.
/// Why:
///  The supplied wrapper binary is the native test helper and the Git path is the captured `/usr/bin/git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startScenarioService({ root, fault })
/// ```
pub fn service_config(
    short: &ShortRoot,
    environment: BTreeMap<String, String>,
    fault: Option<&str>,
    timing: ScenarioServiceTiming,
) -> ScenarioServiceConfig {
    return ScenarioServiceConfig {
        root: short.root.clone(),
        wrapper_binary: PathBuf::from(env!("CARGO_BIN_EXE_concurrent_service_test_helper")),
        git_path: PathBuf::from("/usr/bin/git"),
        environment,
        fault: fault.map(str::to_owned),
        timing,
    };
}

/// What:
///  Wait,
///  bounded,
///  until the helper recorded a listening event for one process.
/// Why:
///  The listener is created before the helper records its event line,
///  so a bind return may race that write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!events.some(e => e.pid === pid && e.event === 'listening')) await sleep(5);
/// ```
pub async fn wait_for_listening(
    short: &ShortRoot,
    pid: u32,
) {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let recorded: bool = short.events().iter().any(|event| {
            return event["event"].as_str() == Some("listening")
                && event["pid"].as_u64() == Some(u64::from(pid));
        });
        if recorded {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "helper listening event for process {pid} is recorded"
        );
        // What: `tokio::time::sleep(duration).await` pauses this task briefly between event-file reads.
        // Why:  Other tasks and the helper process keep running while this test waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(5);
        // ```
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// What:
///  Send `SIGKILL` to one test service from outside the service record.
/// Why:
///  `restartAfterExit` must observe an exit it did not trigger through `kill`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(service.pid(), 'SIGKILL');
/// ```
pub fn kill_outside(pid: u32) {
    let raw: i32 = i32::try_from(pid).expect("the service process number fits");
    let member = match member_read(raw) {
        MemberRead::Found {
            member,
            ..
        } => member,
        _ => panic!("the service process {pid} is present and readable"),
    };
    let pin: Pinned = PinnedMember::open(&member);
    let signal: i32 = Signal::KILL.as_raw();
    let delivered: Delivered = match &pin {
        Pinned::Held(held) => held.signal(signal),
        Pinned::Gone => Delivered::Gone,
        Pinned::Unproven => Delivered::Unproven,
    };
    assert_eq!(delivered, Delivered::Sent, "external SIGKILL reaches {pid}");
}

/// What:
///  Read one current service process number and register its placeholder token.
/// Why:
///  Bind,
///  restart and recovery each produce a new pid that every snapshot writes as `<pidN>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const token = tokenFor(service.pid());
/// ```
pub fn pid_token(
    service: &ScenarioService,
    normalize: &mut concurrent_service_normalization::Normalizer,
) -> (u32, String) {
    let pid: u32 = service.pid().expect("the service has a process");
    let token: String = normalize.token_for(pid);
    return (pid, token);
}

/// What:
///  Build one error observation record with the captured class name.
/// Why:
///  The TypeScript fixture records `Error` for rejected pid and bind calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: 'Error', message }
/// ```
pub fn error_record(message: String) -> ErrorRecord {
    return ErrorRecord {
        name: "Error".to_owned(),
        message,
    };
}

/// What:
///  Convert one serialized observation record into a JSON value.
/// Why:
///  Comparison against a fixture subtree needs the serde field names converted to JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(record))
/// ```
pub fn as_value<T: Serialize>(record: &T) -> Value {
    return serde_json::to_value(record).expect("the observation serializes to JSON");
}

//! What:
//!  The constants and configuration records shared by the scenario commit service.
//! Why:
//!  The TypeScript fixture fixes its mode words,
//!  fault variable,
//!  deadlines and poll interval,
//!  and Rust callers supply the wrapper binary,
//!  Git path and complete environment explicitly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SERVICE_MODE_WORDS } from './service-launch-fixture.ts';
//! const FAULT_VARIABLE = 'CLI_GIT_TEST_ONLY_SERVICE_FAULT';
//! ```

/// Import the wrapper's three service mode words.
/// What:
///     `SERVICE_WORDS` is the wrapper library's `&[&str]` slice of the words that select service mode.
/// Why:
///     Reusing the shipped declaration keeps the fixture from starting words the wrapper no longer dispatches on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_WORDS } from '../../cli/src/.../service_main.rs';
/// ```
use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS;

/// Import the wrapper's test-only fault environment variable name.
/// What:
///     `WRAPPER_FAULT_VARIABLE` is the `&str` name of the service fault enabling variable.
/// Why:
///     The fixture arms the real wrapper's fault points with the same name the wrapper reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAULT_VARIABLE as WRAPPER_FAULT_VARIABLE } from '../../cli/src/.../service_fault.rs';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE as WRAPPER_FAULT_VARIABLE;

/// Import the owned key-value map type for a complete child environment.
/// What:
///     `BTreeMap<String, String>` is the sorted map from variable name to UTF-8 value.
/// Why:
///     Supply every child variable explicitly and record fixture environments in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Readonly<Record<string, string>>;
/// ```
use std::collections::BTreeMap;

/// Import owned filesystem path buffers.
/// What:
///     `PathBuf` is an owned OS path string (siblings `&Path` is borrowed and `String` is UTF-8 text).
/// Why:
///     The service keeps its root,
/// runtime,
/// journal and socket paths beyond the call that built them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string paths are owned strings in Rust
/// ```
use std::path::PathBuf;

/// Import a non-negative time span.
/// What:
///     `Duration` is a span of seconds and nanoseconds (siblings `Instant` is a clock mark and `u64` is a count).
/// Why:
///     Deadlines and poll pauses are configured as durations for the service lifecycle controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // number of milliseconds
/// ```
use std::time::Duration;

/// What:
///  The three leading words that select the wrapper's resident commit service mode.
/// Why:
///  Each launched test service receives the same argument prefix as the TypeScript fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_MODE_WORDS = ['monochromatic-git-policy-cli', 'service', 'run'] as const;
/// ```
pub const SERVICE_MODE_WORDS: &[&str] = SERVICE_WORDS;

/// What:
///  The environment variable that arms one service fault point.
/// Why:
///  The stand-in helper and a wrapper built with `test-only-switches` both read this one name.
///  The call that ends the service at a fault point stands in the release executable,
///  and the read of the variable does not,
///  so setting it changes nothing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAULT_VARIABLE = 'CLI_GIT_TEST_ONLY_SERVICE_FAULT';
/// ```
pub const FAULT_VARIABLE: &str = WRAPPER_FAULT_VARIABLE;

/// What:
///  The environment variable naming the directory where the test helper records launches.
/// Why:
///  Lifecycle tests read the helper's arguments and selected environment from its JSONL log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_RECORD_DIRECTORY_VARIABLE = 'CONCURRENT_SERVICE_HELPER_RECORD_DIR';
/// ```
pub const HELPER_RECORD_DIRECTORY_VARIABLE: &str = "CONCURRENT_SERVICE_HELPER_RECORD_DIR";

/// What:
///  The environment variable that makes the test helper refuse to start.
/// Why:
///  Startup-failure controls need a deterministic process that writes its error and exits before listening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_FAIL_START_VARIABLE = 'CONCURRENT_SERVICE_HELPER_FAIL_START';
/// ```
pub const HELPER_FAIL_START_VARIABLE: &str = "CONCURRENT_SERVICE_HELPER_FAIL_START";

/// What:
///  The environment variable that makes the test helper stay alive without binding its socket.
/// Why:
///  The start-deadline control needs a live process that never reaches listening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_NO_LISTEN_VARIABLE = 'CONCURRENT_SERVICE_HELPER_NO_LISTEN';
/// ```
pub const HELPER_NO_LISTEN_VARIABLE: &str = "CONCURRENT_SERVICE_HELPER_NO_LISTEN";

/// What:
///  How long the fixture waits for a launched service to listen.
/// Why:
///  The TypeScript fixture uses 30 seconds and the Rust controls keep the same default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START_DEADLINE_MILLISECONDS = 30_000;
/// ```
pub const START_DEADLINE_MILLISECONDS: u64 = 30_000;

/// What:
///  How long a stopping service gets after `SIGTERM` before `SIGKILL`.
/// Why:
///  The TypeScript fixture allows five seconds before forcing the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_DEADLINE_MILLISECONDS = 5_000;
/// ```
pub const STOP_DEADLINE_MILLISECONDS: u64 = 5_000;

/// What:
///  The pause between two polls of the service socket or exit state.
/// Why:
///  The TypeScript fixture polls listening every 10 milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 10;
/// ```
pub const POLL_MILLISECONDS: u64 = 10;

/// What:
///  The three waits that bound one scenario service lifecycle.
/// Why:
///  Tests can shorten the waits to exercise the deadline path while production keeps the TypeScript values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Timing = { startDeadline: number; stopDeadline: number; poll: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScenarioServiceTiming {
    /// How long `bind` or `launch` waits for the socket to accept a connection.
    pub start_deadline: Duration,
    /// How long `stop` waits after `SIGTERM` before sending `SIGKILL`,
    /// and after `SIGKILL` before failing.
    pub stop_deadline: Duration,
    /// The pause between two listening or exit polls.
    pub poll_interval: Duration,
}

/// What:
///  The default timings matching the TypeScript fixture constants.
/// Why:
///  Callers that do not override timing get the same 30 second start,
///  5 second stop and 10 ms poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_TIMING = { startDeadline: 30_000, stopDeadline: 5_000, poll: 10 };
/// ```
impl Default for ScenarioServiceTiming {
    /// What:
    ///  `default` builds the captured timing defaults:
    ///  a 30 second start deadline,
    ///  a 5 second stop deadline and a 10 millisecond poll interval.
    /// Why:
    ///  callers that do not override timing get the same waits the TypeScript fixture used.
    fn default() -> Self {
        // What:     `Duration::from_millis` builds a span from whole milliseconds.
        // Why:      The fixture constants are stated in milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { startDeadline: 30_000, stopDeadline: 5_000, poll: 10 };
        // ```
        return Self {
            start_deadline: Duration::from_millis(START_DEADLINE_MILLISECONDS),
            stop_deadline: Duration::from_millis(STOP_DEADLINE_MILLISECONDS),
            poll_interval: Duration::from_millis(POLL_MILLISECONDS),
        };
    }
}

/// What:
///  Everything one scenario service needs before it starts any process.
/// Why:
///  The TypeScript fixture hardcodes its wrapper and Git paths and inherits the process environment;
///  Rust callers supply all four explicitly so the module runs only its own disposable helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Config = { root: string; wrapper: string; git: string; env: Record<string,string>; fault?: string; timing: Timing };
/// ```
#[derive(Clone, Debug)]
pub struct ScenarioServiceConfig {
    /// Scenario root whose parent receives the deterministic `r/<digest>` runtime directory.
    pub root: PathBuf,
    /// Executable launched with the service mode words and options.
    pub wrapper_binary: PathBuf,
    /// Git executable path passed to the service as `--git`.
    pub git_path: PathBuf,
    /// Complete child environment,
    /// without inheriting any host variable.
    pub environment: BTreeMap<String, String>,
    /// Fault point armed on the first launched process,
    /// when present.
    pub fault: Option<String>,
    /// Bounded waits and poll pause of the lifecycle.
    pub timing: ScenarioServiceTiming,
}

/// Methods that build one configuration record.
impl ScenarioServiceConfig {
    /// What:
    ///  Build a configuration with no initial fault and the default timings.
    /// Why:
    ///  Callers naming only the four required inputs avoid repeating default fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function config(root, wrapper, git, env) { return { root, wrapper, git, env, timing: DEFAULT_TIMING }; }
    /// ```
    pub fn new(
        root: PathBuf,
        wrapper_binary: PathBuf,
        git_path: PathBuf,
        environment: BTreeMap<String, String>,
    ) -> Self {
        return Self {
            root,
            wrapper_binary,
            git_path,
            environment,
            fault: None,
            timing: ScenarioServiceTiming::default(),
        };
    }
}

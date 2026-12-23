//! What:
//!  Scripted check layers and fixture helpers shared by the pair controls.
//! Why:
//!  Each captured pair case configures the same two run layer results,
//!  records the bounds each received and the order reached,
//!  and compares the printed lines or refusal sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Fake GateChecks whose testRun and clippyRun push into a reached list and settle as the case says.
//! ```

/// Import the future trait of a check layer's async answer.
///
/// What:
///  `Future` is the trait of a value that answers later;
///  its sibling `std::future::IntoFuture` is what an `await` accepts.
/// Why:
///  each scripted layer method answers a pinned future the gate check awaits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<void>;
/// ```
use std::future::Future;
/// Import the pinned reference type.
///
/// What:
///  `Pin` guarantees a value stays at one address while a reference to it exists;
///  its sibling `Box` may move its contents freely.
/// Why:
///  each scripted layer answers a `Pin<Box<dyn Future<...>>>`,
///  because a boxed trait object future is asserted immovable once polled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no move semantics; addresses are stable
/// ```
use std::pin::Pin;
/// Import the shared reference-counted pointer.
///
/// What:
///  `Arc` is a reference-counted pointer that can be shared between threads;
///  its sibling `Rc` counts references too but is not thread-safe.
/// Why:
///  a scripted action hands its notify and finished flag to the layer and the test at once,
///  and the two run on different tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = new SharedSignal();
/// ```
use std::sync::Arc;
/// Import the mutual exclusion lock.
///
/// What:
///  `Mutex` guards a value so only one thread reads or writes it at a time;
///  its sibling `RefCell` checks borrows at run time instead but is neither thread-safe nor blocking.
/// Why:
///  the recorded bounds and reached labels are written from the async layers
///  and read by the test afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // single-threaded event loop: plain arrays
/// ```
use std::sync::Mutex;
/// Import the boolean atomic type.
///
/// What:
///  `AtomicBool` is a boolean one thread writes and another reads without a lock;
///  its sibling `Cell<bool>` is not safe to share between threads.
/// Why:
///  the wait-then-pass case sets a flag the test polls to see the check answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let finished = false;
/// ```
use std::sync::atomic::AtomicBool;
/// Import the memory ordering an atomic store uses.
///
/// What:
///  `Ordering` names how much reordering an atomic access allows around it,
///  `SeqCst` being the strictest;
///  its sibling `Relaxed` orders nothing beyond the access itself.
/// Why:
///  the finished flag is stored and later read across two tasks,
///  so the store uses `SeqCst` to be visible to the test's load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finished = true;
/// ```
use std::sync::atomic::Ordering;
/// Import `Duration` for the delayed Clippy failure's wait.
use std::time::Duration;

/// Import the JSON value type the pair fixture row is read as.
///
/// What:
///  `Value` is one JSON value of any shape;
///  its sibling a typed struct would fix one row layout per fixture file.
/// Why:
///  `pair_cases` reads `pair.json` rows and indexes their fields by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture: unknown = JSON.parse(readFileSync('pair.json', 'utf8'));
/// ```
use serde_json::Value;
/// Import the async notification a scripted check can wait on.
///
/// What:
///  `Notify` wakes one task waiting on it;
///  its sibling `tokio::sync::oneshot` carries one value to one waiter instead.
/// Why:
///  the two signal cases let one check's start wake the other;
///  no value is carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await promise;
/// ```
use tokio::sync::Notify;

/// Import the fixture readers the pair controls share.
///
/// What:
///     `read_fixture_json` parses one fixture JSON file,
///     and `string_list` turns a JSON array into a `Vec<String>`;
///     their siblings are the field readers of the other fixtures.
/// Why:
///     `pair_cases` reads each case row from `pair.json` and its printed lines through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFixtureJson, stringList } from './gate-checks-fixture-support.ts';
/// ```
use crate::gate_checks_fixture_support::{
    read_fixture_json,
    string_list,
};
/// Import the nearly finished pair types the scripted layer implements.
///
/// What:
///     `CaughtCheckValue` is the caught reason a throwing check answers,
///     `CommandOutcome` is one command's streams and status,
///     `GateCheckRunLayers` is the two-method layer the harness awaits,
///     `GateChecksOptions` are the bounds and roots one run takes,
///     and `run_gate_checks` is the tested pair runner;
///     their siblings are the production layers.
/// Why:
///     `FakeLayers` implements the trait these controls script,
///     and the tests call `run_gate_checks`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateChecks } from './gate-checks-pair.ts';
/// ```
use crate::gate_checks_pair::{
    CaughtCheckValue,
    CommandOutcome,
    GateCheckRunLayers,
    GateChecksOptions,
    run_gate_checks,
};

/// One scripted test-suite behavior.
#[derive(Clone)]
pub(crate) enum TestAction {
    /// Answer success immediately.
    Pass,
    /// Record start,
    /// yield once and record finish.
    YieldPass,
    /// Record an optional signal and throw a message.
    Fail {
        /// The thrown text.
        message: String,
        /// Whether the thrown value is a plain value rather than an Error.
        plain_text: bool,
        /// Optional signal another check waits for.
        notify: Option<Arc<Notify>>,
    },
}

/// One scripted Clippy behavior.
#[derive(Clone)]
pub(crate) enum ClippyAction {
    /// Record the start and answer this outcome.
    Outcome(
        /// The command outcome Clippy's layer answers.
        CommandOutcome,
    ),
    /// Throw this message.
    Fail {
        /// The thrown message.
        message: String,
    },
    /// Wait past the deadline but inside the grace,
    /// then throw this message.
    DelayedFail {
        /// The thrown message.
        message: String,
        /// How long the check lasts before throwing.
        delay_milliseconds: u64,
    },
    /// Never settle.
    WaitForever,
    /// Wait for a signal then answer green.
    WaitThenPass {
        /// Signal awaited before answering.
        notify: Arc<Notify>,
        /// Flag set when the check answered.
        finished: Arc<AtomicBool>,
    },
}

/// The two scripted layers plus recorded bounds and reached order.
pub(crate) struct FakeLayers {
    /// What the suite does.
    pub test_action: TestAction,
    /// What Clippy does.
    pub clippy_action: ClippyAction,
    /// The bound each layer received,
    /// in call order.
    pub bounds: Arc<Mutex<Vec<u64>>>,
    /// The start and finish labels reached.
    pub reached: Arc<Mutex<Vec<String>>>,
}

/// What:
///  `impl GateCheckRunLayers for FakeLayers` scripts both layers from its two actions:
///  each method records the bound it was handed and answers a future that settles as the case says.
/// Why:
///  each captured pair case configures two outcomes and the bounds and order the runner reached,
///  without starting a container or Clippy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fake: GateCheckRunLayers = { testRun, clippyRun };
/// ```
impl GateCheckRunLayers for FakeLayers {
    /// What:
    ///  record `deadline_milliseconds` in `bounds` and answer a future that runs the scripted suite action:
    ///  pass at once,
    ///  yield and pass,
    ///  or throw the configured value or error after an optional signal.
    /// Why:
    ///  the suite run is the first of the two checks the pair runner awaits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// testRun(deadlineMilliseconds) { bounds.push(deadlineMilliseconds); return (async () => { ... })(); }
    /// ```
    fn test_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>> {
        self.bounds
            .lock()
            .expect("bounds lock")
            .push(deadline_milliseconds);
        let action = self.test_action.clone();
        let reached = self.reached.clone();
        return Box::pin(async move {
            match action {
                TestAction::Pass => {
                    return Ok(());
                }
                TestAction::YieldPass => {
                    reached
                        .lock()
                        .expect("reached lock")
                        .push(String::from("the test run started"));
                    tokio::task::yield_now().await;
                    reached
                        .lock()
                        .expect("reached lock")
                        .push(String::from("the test run finished"));
                    return Ok(());
                }
                TestAction::Fail {
                    message,
                    plain_text,
                    notify,
                } => {
                    if let Some(notifier) = notify {
                        notifier.notify_one();
                    }
                    if plain_text {
                        return Err(CaughtCheckValue::value(message));
                    }
                    return Err(CaughtCheckValue::error(message));
                }
            }
        });
    }

    /// What:
    ///  record `deadline_milliseconds` in `bounds` and answer a future that runs the scripted Clippy action:
    ///  its outcome,
    ///  a thrown message,
    ///  a delayed throw,
    ///  a wait that never settles,
    ///  or a wait on a signal then success.
    /// Why:
    ///  the Clippy run is the second check,
    ///  and its scripted timing exercises the deadline and grace branch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clippyRun(deadlineMilliseconds) { bounds.push(deadlineMilliseconds); return (async () => { ... })(); }
    /// ```
    fn clippy_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'a>> {
        self.bounds
            .lock()
            .expect("bounds lock")
            .push(deadline_milliseconds);
        let action = self.clippy_action.clone();
        let reached = self.reached.clone();
        return Box::pin(async move {
            match action {
                ClippyAction::Outcome(outcome) => {
                    reached
                        .lock()
                        .expect("reached lock")
                        .push(String::from("Clippy started"));
                    return Ok(outcome);
                }
                ClippyAction::Fail {
                    message,
                } => {
                    return Err(CaughtCheckValue::error(message));
                }
                ClippyAction::DelayedFail {
                    message,
                    delay_milliseconds,
                } => {
                    tokio::time::sleep(Duration::from_millis(delay_milliseconds)).await;
                    return Err(CaughtCheckValue::error(message));
                }
                ClippyAction::WaitForever => {
                    return std::future::pending::<Result<CommandOutcome, CaughtCheckValue>>()
                        .await;
                }
                ClippyAction::WaitThenPass {
                    notify,
                    finished,
                } => {
                    notify.notified().await;
                    reached
                        .lock()
                        .expect("reached lock")
                        .push(String::from("Clippy started"));
                    finished.store(true, Ordering::SeqCst);
                    return Ok(green_clippy());
                }
            }
        });
    }
}

/// A green Clippy outcome.
pub(crate) fn green_clippy() -> CommandOutcome {
    return CommandOutcome {
        status: Some(0),
        stdout: String::new(),
        stderr: String::new(),
    };
}

/// A Clippy outcome that warned and exited one.
pub(crate) fn warned_clippy() -> CommandOutcome {
    return CommandOutcome {
        status: Some(1),
        stdout: String::new(),
        stderr: String::from("error: unused variable: `unused`\n"),
    };
}

/// Build a fake layer pair with fresh recorded state.
pub(crate) fn make_layers(
    test_action: TestAction,
    clippy_action: ClippyAction,
) -> FakeLayers {
    return FakeLayers {
        test_action,
        clippy_action,
        bounds: Arc::new(Mutex::new(Vec::new())),
        reached: Arc::new(Mutex::new(Vec::new())),
    };
}

/// Read one named pair fixture case.
pub(crate) fn fixture_case(name: &str) -> Value {
    let fixture: Value = read_fixture_json("pair.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    return cases
        .iter()
        .find(|entry| return entry["name"].as_str() == Some(name))
        .expect("case exists")
        .clone();
}

/// Run the pair and collect printed lines and any refusal sentence.
pub(crate) async fn run_with(
    layers: &FakeLayers,
    options: GateChecksOptions,
) -> (Result<(), String>, Vec<String>) {
    let printed_cell = std::cell::RefCell::new(Vec::<String>::new());
    let mut print = |line: &str| {
        printed_cell.borrow_mut().push(line.to_string());
    };
    let result = match run_gate_checks(layers, options, &mut print).await {
        Ok(()) => Ok(()),
        Err(error) => Err(String::from(error.message())),
    };
    return (result, printed_cell.into_inner());
}

/// Read the expected error message of one case.
pub(crate) fn expected_message(case: &Value) -> String {
    return case["outcome"]["error"]["message"]
        .as_str()
        .expect("error message")
        .to_string();
}

/// Read the expected printed lines of one case.
pub(crate) fn expected_printed(case: &Value) -> Vec<String> {
    return string_list(&case["outcome"]["printed"]);
}

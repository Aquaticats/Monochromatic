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

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
/// Import `Duration` for the delayed Clippy failure's wait.
use std::time::Duration;

use serde_json::Value;
use tokio::sync::Notify;

use crate::gate_checks_fixture_support::{
    read_fixture_json,
    string_list,
};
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
    Outcome(CommandOutcome),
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

impl GateCheckRunLayers for FakeLayers {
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

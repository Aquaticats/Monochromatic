//! What:
//!  Replays the committed campaign cancellation and stopped-container corpus.
//! Why:
//!  The signal notice,
//!  stop call and attached result must match the TypeScript behavior byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of loadFixture('signals.json').cases) assert.deepEqual(await replay(testCase), testCase.expected);
//! ```

use super::campaign_runtime_scripted_adapters::{
    CancellationRunner,
    RecordingDiagnostics,
    ScriptedTerminationSignals,
};
use super::campaign_runtime_value_helpers::{
    assert_value,
    load_fixture,
    object,
    text,
};
/// Import the signal name type and runtime bundle.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_environment::{
    CampaignRuntime,
    InstalledToolPathSource,
    TerminationSignal,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_signals::start_attached_with;
use serde_json::Value;
/// Import shared references for the scripted runner and diagnostics.
use std::sync::{
    Arc,
    Mutex,
};
use tokio::sync::Notify;

/// What:
///  `signal_of` maps one captured signal name to its runtime value.
/// Why:
///  The fixture names `SIGTERM`,
///  `SIGINT` and `SIGHUP`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signal === 'SIGTERM' ? TerminationSignal.Term : ...
/// ```
fn signal_of(name: &str) -> TerminationSignal {
    // What: Match the three handled signal spellings.
    // Why:  The captured cancellation cases use one of these names.
    return match name {
        "SIGTERM" => TerminationSignal::Term,
        "SIGINT" => TerminationSignal::Int,
        "SIGHUP" => TerminationSignal::Hup,
        other => panic!("unexpected signal name {other}"),
    };
}

/// What:
///  `replay_case` replays one cancellation case through the scripted runner and signals.
/// Why:
///  The test observes the start call,
///  the delivered signal,
///  the stop call and the final attached result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await startAttached(containerId);
/// ```
async fn replay_case(case: &Value) {
    // What: Read the case id and inputs.
    // Why:
    //  Each field drives one cancellation scenario.
    let id: &str = text(case, "id");
    let input: &Value = &case["input"];
    let container_id: &str = text(input, "containerId");
    let signal: TerminationSignal = signal_of(text(input, "signal"));
    let environment: &Value = &input["environment"];
    let stop_status: i32 = if environment.get("FAKE_STOP_FAIL").and_then(Value::as_str) == Some("1")
    {
        1
    } else {
        0
    };
    // What: Create the scripted runner and shared start notification.
    // Why:  The listener yields its signal only after the attached start is issued.
    let start_called: Arc<Notify> = Arc::new(Notify::new());
    let start_release: Arc<Notify> = Arc::new(Notify::new());
    let runner: Arc<CancellationRunner> = Arc::new(CancellationRunner {
        calls: Mutex::new(Vec::new()),
        start_called: Arc::clone(&start_called),
        start_release: Arc::clone(&start_release),
        stop_status,
        stop_spawn_failure: None,
        start_spawn_failure: None,
    });
    let signals = ScriptedTerminationSignals {
        start_called: Arc::clone(&start_called),
        signal,
    };
    let diagnostics: Arc<RecordingDiagnostics> = Arc::new(RecordingDiagnostics::default());
    // What: Build the runtime with the scripted adapters.
    // Why:  No host program or process signal is touched.
    let runtime = CampaignRuntime::new(
        runner.clone(),
        Arc::new(signals),
        InstalledToolPathSource::Process,
        diagnostics.clone(),
    );
    // What: Run the attached start with cancellation.
    // Why:  The stop call releases the waiting start future.
    let outcome = start_attached_with(container_id, &runtime).await;
    // What: Shape the operation result as the captured child wrapper did.
    // Why:  The fixture records either a value or an error object.
    let result_value: Value = match outcome {
        Ok(result) => {
            let value = object(vec![
                ("status", Value::from(result.status)),
                ("signal", Value::String(result.signal)),
                ("stdout", Value::String(result.stdout)),
                ("stderr", Value::String(result.stderr)),
            ]);
            object(vec![("ok", Value::Bool(true)), ("value", value)])
        }
        Err(error) => {
            let mut fields: Vec<(&str, Value)> = vec![
                ("name", Value::String(String::from(error.name()))),
                ("message", Value::String(error.message())),
            ];
            if let Some(code) = error.code() {
                fields.push(("code", Value::String(String::from(code))));
            }
            object(vec![("ok", Value::Bool(false)), ("error", object(fields))])
        }
    };
    // What: Read the recorded calls from the shared runner state.
    // Why:  The fixture compares start then stop argument order.
    let calls: Vec<Value> = runner
        .calls
        .lock()
        .expect("runner calls lock")
        .iter()
        .map(|arguments| {
            return Value::Array(
                arguments
                    .iter()
                    .map(|argument| return Value::String(argument.clone()))
                    .collect(),
            );
        })
        .collect();
    // What: Build the complete observed result object.
    // Why:  Result,
    //  stderr and calls compare with the captured expected object.
    let actual = object(vec![
        ("ok", Value::Bool(true)),
        ("result", result_value),
        ("stderr", Value::String(diagnostics.contents())),
        ("calls", Value::Array(calls)),
    ]);
    let root: &std::path::Path = std::path::Path::new("/campaign-runtime-signal-root");
    assert_value(id, &actual, &case["expected"], root);
}

/// What:
///  `replay_signals` replays every case of the committed signals corpus.
/// Why:
///  The nextest test calls one entry point for all cancellation reference cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of loadFixture('signals.json').cases) await replay(testCase);
/// ```
pub async fn replay_signals() {
    // What: Load the signals fixture document.
    // Why:  It holds the three signal cases and the nonzero stop case.
    let fixture: Value = load_fixture("signals.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("signal cases");
    assert!(!cases.is_empty(), "signal corpus has cases");
    for case in cases {
        replay_case(case).await;
    }
    return;
}

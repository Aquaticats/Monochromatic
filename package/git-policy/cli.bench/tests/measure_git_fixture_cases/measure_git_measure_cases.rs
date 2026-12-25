//! What:
//!  Replays the paired measure-loop fixtures with fixed clocks and native stand-ins.
//! Why:
//!  sample alternation,
//!  failures,
//!  trace file names,
//!  preparation order and runtime delivery pin the reference behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of measureFixture.cases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and fixed clocks.
use crate::measure_git_support::{
    JsonValue,
    SequenceClock,
    array_items,
    case_id,
    cases_with_operation,
    expected_value,
    field,
    fixture_directory,
    from_json,
    load_fixture,
    log_lines,
    normalize_list,
    read_text,
    string_value,
};
/// The scenario report types deserialized from the corpus.
use git_policy_cli_bench::latency_scenario_report::{
    ScenarioKind,
    ScenarioMeasurement,
};
/// The fixture repository builder.
use git_policy_cli_bench::measure_git_git::repository;
/// The measure loop and preparation seam under replay.
use git_policy_cli_bench::measure_git_measure::{
    PrepareFuture,
    PrepareSample,
    ScenarioSetting,
    measure,
};
/// File-system paths for disposable fixtures.
use std::path::Path;
/// Shared ownership of settings and event logs.
use std::sync::{
    Arc,
    Mutex,
};

/// The committed measure document.
const MEASURE_FIXTURE: &str = include_str!("../../fixtures/service-measurement/measure.json");

/// A test preparation callback that records each side's directory and sample.
struct LoggingPrepare {
    /// Ordered preparation event lines.
    events: Arc<Mutex<Vec<String>>>,
}

/// What:
///  `impl PrepareSample for LoggingPrepare` records one event line before timing.
/// Why:
///  the captured events show preparation runs before each timed sample on both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async ({ directory, sample }) => { events.push(`prepare|${basename(directory)}|${sample}`); }
/// ```
impl PrepareSample for LoggingPrepare {
    /// What:
    ///  Record the event and return a ready future.
    /// Why:
    ///  the measure loop awaits preparation before it starts the timer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events.push(...); return Promise.resolve();
    /// ```
    fn prepare<'a>(
        &'a self,
        directory: &'a Path,
        sample: i64,
    ) -> PrepareFuture<'a> {
        // What: Read the repository directory's final name for the event.
        // Why:  the captured event names direct-repo or wrapped-repo.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // basename(directory)
        // ```
        let directory_name: String = directory
            .file_name()
            .map(|name| {
                return name.to_string_lossy().into_owned();
            })
            .unwrap_or_default();
        // What: Push the preparation event in call order.
        // Why:  the event log pins the exact ordering.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // events.push(`prepare|${directoryName}|${sample}`);
        // ```
        self.events
            .lock()
            .expect("event log lock")
            .push(format!("prepare|{directory_name}|{sample}"));
        // What: Return a ready future signaling successful preparation.
        // Why:  the measure loop continues to its timer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.resolve();
        // ```
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// Read the fixture durations as a fixed clock input for every timed call.
fn clock_for_case(
    input: &JsonValue,
    samples: i64,
) -> SequenceClock {
    // What: Read the captured duration array.
    // Why:  the clock converts each duration into a start and end reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const durations = input.durations;
    // ```
    let mut durations: Vec<f64> = Vec::new();
    for item in array_items(field(input, "durations")) {
        match item {
            JsonValue::Number(value) => durations.push(*value),
            _ => panic!("duration is a number"),
        }
    }
    // What: Take exactly one duration per timed call.
    // Why:  a round times two sides in alternating order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // durations.slice(0, samples * 2)
    // ```
    let needed: usize = (samples * 2) as usize;
    let selected: Vec<f64> = durations.into_iter().take(needed).collect();
    return SequenceClock::from_durations(selected.as_slice());
}

/// Every captured measure case matches its report,
/// events and trace files.
#[tokio::test]
async fn measure_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(MEASURE_FIXTURE);
    for case in cases_with_operation(&fixture, "measure") {
        // What: Read the name, kind and sample count from the case input.
        // Why:  the setting and fixed clock derive from those values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { name, kind, samples, durations } = input;
        // ```
        let input: &JsonValue = field(case, "input");
        let name: String = string_value(field(input, "name")).to_string();
        let kind_text: String = string_value(field(input, "kind")).to_string();
        let kind: ScenarioKind = if kind_text.as_str() == "commit" {
            ScenarioKind::Commit
        } else {
            ScenarioKind::Forwarded
        };
        let samples: i64 = match field(input, "samples") {
            JsonValue::Number(value) => *value as i64,
            _ => panic!("samples input is a number"),
        };
        // What: Create one disposable root with bin, home, tools and two repositories.
        // Why:  both arms run in separate repositories and the stand-in lives in bin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(caseDir, 'root'); await mkdir(join(root, 'home'), ...);
        // ```
        let temp = fixture_directory("measure-git-measure-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("home")).expect("home dir exists");
        std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
        std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
        crate::measure_git_support::link_helper(root.join("bin").as_path(), "git");
        let direct_repository = repository(root.as_path(), "direct-repo")
            .await
            .expect("direct repo");
        let wrapped_repository = repository(root.as_path(), "wrapped-repo")
            .await
            .expect("wrapped repo");
        // What: Choose the command and stand-in configuration for this captured case.
        // Why:  each case exercises one captured scenario shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (case.id) { ... }
        // ```
        let case_name: &str = case_id(case);
        let command_arguments: Vec<String>;
        let trace_directory: Option<std::path::PathBuf>;
        let runtime: Option<std::path::PathBuf>;
        let cold: bool;
        let prepare_events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let prepare: Option<Arc<dyn PrepareSample>>;
        match case_name {
            "measure-forwarded-alternates-and-pairs" => {
                command_arguments = vec![String::from("rev-parse"), String::from("HEAD")];
                trace_directory = None;
                runtime = None;
                cold = false;
                prepare = None;
            }
            "measure-wrapped-fails-one-round" => {
                std::fs::write(
                    root.join("home").join("git-stand-in-config.json"),
                    "{\"failOnCall\":2,\"failStatus\":7,\"failStderr\":\"wrapped no\\n\"}",
                )
                .expect("fail config exists");
                command_arguments = vec![String::from("status"), String::from("--porcelain")];
                trace_directory = None;
                runtime = None;
                cold = false;
                prepare = None;
            }
            "measure-direct-fails-no-entry" => {
                command_arguments = vec![
                    String::from("rev-parse"),
                    String::from("--verify"),
                    String::from("--quiet"),
                    String::from("refs/heads/missing"),
                ];
                trace_directory = None;
                runtime = None;
                cold = false;
                prepare = None;
            }
            "measure-traced-samples-name-files" => {
                crate::measure_git_support::link_helper(root.join("bin").as_path(), "strace");
                let traces = root.join("traces");
                std::fs::create_dir_all(traces.as_path()).expect("traces dir exists");
                trace_directory = Some(traces);
                command_arguments = vec![String::from("diff"), String::from("--stat")];
                runtime = None;
                cold = false;
                prepare = None;
            }
            "measure-prepare-and-runtime" => {
                runtime = Some(root.join("runtime-directory"));
                command_arguments = vec![String::from("status"), String::from("--porcelain")];
                trace_directory = None;
                cold = false;
                prepare = Some(Arc::new(LoggingPrepare {
                    events: Arc::clone(&prepare_events),
                }));
            }
            "measure-cold-evicts-both-sides" => {
                command_arguments = vec![String::from("rev-parse"), String::from("HEAD")];
                trace_directory = None;
                runtime = None;
                cold = true;
                prepare = None;
            }
            other => panic!("unknown measure case {other}"),
        }
        let shared_arguments: Vec<String> = command_arguments.clone();
        let setting = ScenarioSetting {
            name: name.clone(),
            prepare,
            command: Arc::new(move |_sample: i64| {
                return shared_arguments.clone();
            }),
            kind,
            samples,
            root: root.clone(),
            direct_repository: direct_repository.clone(),
            wrapped_repository: wrapped_repository.clone(),
            runtime,
            trace_directory,
            cold,
            pause_milliseconds: None,
        };
        let clock = clock_for_case(input, samples);
        let measured = measure(&setting, &clock).await.expect("measure completes");
        let expected = expected_value(case);
        let expected_measurement: ScenarioMeasurement = from_json(field(expected, "measurement"));
        assert_eq!(measured, expected_measurement, "{}", case_name);
        // What: Combine preparation events with stand-in git events in order.
        // Why:  preparation runs before each git invocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const events = [...prepareEvents, ...(await readLog())];
        // ```
        let mut events: Vec<String> = prepare_events.lock().expect("event log lock").clone();
        let git_log = root.join("home").join("git-stand-in.log");
        events.extend(log_lines(git_log.as_path()));
        let expected_events: Vec<String> = from_json(field(expected, "events"));
        assert_eq!(events, expected_events, "{}", case_name);
        if let Some(traces) = setting.trace_directory.as_ref() {
            // What: List the trace files written for the direct and wrapped sides.
            // Why:  the captured names pin the scenario, round and side suffix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const traceNames = (await readdir(traceDirectory)).sort();
            // ```
            let mut trace_names: Vec<String> = Vec::new();
            for trace_entry in std::fs::read_dir(traces).expect("trace directory lists") {
                // `trace_entry` borrows one trace file; its file name is compared sorted.
                let found_entry = trace_entry.expect("trace entry reads");
                trace_names.push(found_entry.file_name().to_string_lossy().into_owned());
            }
            trace_names.sort();
            let expected_names: Vec<String> = from_json(field(expected, "traceNames"));
            assert_eq!(trace_names, expected_names, "{}", case_name);
            // What: Parse and normalize the wrapped trace's argument list.
            // Why:  the wrapped side uses the native strace stand-in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // JSON.parse(normalize(await readFile(join(traces, 'diff-stat-0-wrapped.strace'), 'utf8')));
            // ```
            let wrapped_trace = traces.join("diff-stat-0-wrapped.strace");
            let recorded: Vec<String> =
                serde_json::from_str(read_text(wrapped_trace.as_path()).as_str())
                    .expect("wrapped trace is JSON");
            let root_text: String = root.to_string_lossy().into_owned();
            let traces_text: String = traces.to_string_lossy().into_owned();
            let normalized = normalize_list(
                recorded.as_slice(),
                &[
                    (root_text.as_str(), "<root>"),
                    (traces_text.as_str(), "<trace-directory>"),
                ],
            );
            let expected_trace: Vec<String> = from_json(field(expected, "wrappedTraceContent"));
            assert_eq!(normalized, expected_trace, "{}", case_name);
        }
    }
}

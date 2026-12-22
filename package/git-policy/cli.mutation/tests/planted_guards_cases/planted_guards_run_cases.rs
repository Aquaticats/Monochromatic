//! Replay the captured single-control and serial planted-control runs through the Rust runner.
//!
//! What:
//!  Materializes each case,
//!  drives the runner with a recorded inert host,
//!  and compares calls,
//!  console lines,
//!  files,
//!  results and errors.
//! Why:
//!  The recorded TypeScript run is the oracle before any campaign can trust a removal.

/// Import the recorded inert host.
///
/// What:
///     `RecordedStandInHost` answers Podman and file effects from the case scenario.
///     Its sibling the production host would start real Podman.
/// Why:
///     fixture replay runs only recorded stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new RecordedStandInHost(input.standIn);
/// ```
use crate::planted_guards_stand_in_host::RecordedStandInHost;
/// Import fixture readers,
/// materializers and value builders.
///
/// What:
///     The shared support loads cases,
///     creates disposable roots and converts results and errors.
///     Its sibling inline handling would repeat artifact snapshots.
/// Why:
///     every run case uses the same captured JSON shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { load_fixture, error_value, result_value, tree_snapshot } from './planted_guards_test_support.ts';
/// ```
use crate::planted_guards_test_support::{
    control_of_value,
    error_value,
    fixture_cases,
    load_fixture,
    materialize,
    result_value,
    scratch,
    string_field,
    string_list,
    tree_snapshot,
};
/// Import the complete serial runner and one-control runner.
///
/// What:
///     `run_planted_control` runs one row and `run_planted_controls` runs the full table.
///     Its sibling the stale checker would not exercise container calls or artifacts.
/// Why:
///     the fixture cases replay both captured entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPlantedControl, runPlantedControls } from './native-planted-controls.ts';
/// ```
use git_policy_cli_mutation::planted_guards_run_control::run_planted_control;
use git_policy_cli_mutation::planted_guards_run_controls::run_planted_controls;
/// Import the shared setting record.
///
/// What:
///     `PlantedControlSetting` owns base image,
///     limits,
///     context and evidence text.
///     Its sibling separate strings would hide the setting fields.
/// Why:
///     each fixture input builds the setting the runner receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlSetting = { base: string; limits: readonly string[]; context: string; evidence: string };
/// ```
use git_policy_cli_mutation::planted_evidence_ensure::PlantedControlSetting;
/// Import parsed JSON values for fixture inputs and outputs.
///
/// What:
///     `Value` holds cases,
///     settings,
///     scenarios and expected artifacts.
///     Its sibling Rust structs would mirror the captured JSON shape twice.
/// Why:
///     the fixture is compared as JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unknown
/// ```
use serde_json::Value;

/// Replay one fixture case through the Rust runner and compare every observed field.
///
/// What:
///     Materializes the case,
///     runs the named operation with a recorded host,
///     and compares result,
///     error,
///     console,
///     context,
///     evidence and calls against the captured expected values.
///     Its sibling checking only the return value would miss file and call order differences.
/// Why:
///     the corpus fixes all observable runner behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = operation === 'run-planted-control' ? await runPlantedControl(...) : await runPlantedControls(setting);
/// ```
fn replay_run_case(case: &Value) {
    // What: Read the case name and operation.
    // Why:  The operation selects one of the two public runners and names failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = case.name; const operation = case.operation;
    // ```
    let name: String = string_field(case, "name");
    let operation: String = string_field(case, "operation");
    // What: Read the input and expected records.
    // Why:  The input shapes the call and the expected is the oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = case.input; const expected = case.expected;
    // ```
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    // What: Create one disposable root for this case's input and output files.
    // Why:  File writes and error paths are isolated per case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch('run-');
    // ```
    let root = scratch("run-");
    // What: Materialize the case's listed directories and files.
    // Why:  Context and evidence folders and prebuilt directories must exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // materialize(root.path, input);
    // ```
    materialize(root.path(), input);
    // What: Build the setting with absolute context and evidence paths under the root.
    // Why:  Captured calls and messages normalize this root to `<root>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const setting = { ...input.setting, context: join(root.path, input.setting.context), evidence: join(root.path, input.setting.evidence) };
    // ```
    let setting_input: &Value = &input["setting"];
    let context_relative: String = string_field(setting_input, "context");
    let evidence_relative: String = string_field(setting_input, "evidence");
    let setting: PlantedControlSetting = PlantedControlSetting {
        base: string_field(setting_input, "base"),
        limits: string_list(&setting_input["limits"]),
        context: root
            .path()
            .join(context_relative.as_str())
            .to_string_lossy()
            .into_owned(),
        evidence: root
            .path()
            .join(evidence_relative.as_str())
            .to_string_lossy()
            .into_owned(),
    };
    // What: Build the inert host from the case's recorded stand-in scenario.
    // Why:  No real Podman or container runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = new RecordedStandInHost(input.standIn);
    // ```
    let mut host: RecordedStandInHost =
        RecordedStandInHost::from_scenario(&input["standIn"]);
    // What: `result_json` stays null unless the operation returns a result.
    // Why:  Serial runs return void and failed single runs return no result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = null;
    // ```
    let mut result_json: Value = Value::Null;
    // What: `error_json` stays null unless the runner refuses.
    // Why:  Fixture cases capture one thrown error or none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let error = null;
    // ```
    let mut error_json: Value = Value::Null;
    // What: Dispatch the fixture's operation to the matching public runner.
    // Why:  Each operation checks its own entry point behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (operation === 'run-planted-control') { ... } else { ... }
    // ```
    if operation == "run-planted-control" {
        // What: Parse the case's one control record.
        // Why:  The single-control runner takes a caller-supplied control.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const control = input.control;
        // ```
        let control = control_of_value(&input["control"]);
        // What: Read the control index for context and evidence file names.
        // Why:  Podman argument arrays record the indexed paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = input.index;
        // ```
        let index: usize = usize::try_from(
            input["index"].as_u64().expect("index is a whole number"),
        )
        .expect("index fits usize");
        // What: Run the single control and capture its result or error.
        // Why:  Both outcomes are compared with the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { result = await runPlantedControl({ ...setting, control, index }); } catch (caught) { error = caught; }
        // ```
        match run_planted_control(&mut host, &setting, &control, index) {
            Ok(result) => {
                result_json = result_value(&result);
            }
            Err(error) => {
                error_json = error_value(root.path(), &error);
            }
        }
    } else if operation == "run-planted-controls" {
        // What: Run the complete planted controls table serially.
        // Why:  The corpus fixes serial calls, results file timing and failures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await runPlantedControls(setting); } catch (caught) { error = caught; }
        // ```
        match run_planted_controls(&mut host, &setting) {
            Ok(()) => {}
            Err(error) => {
                error_json = error_value(root.path(), &error);
            }
        }
    } else {
        // What: Refuse a fixture operation this replay does not implement.
        // Why:  An unknown operation must not pass silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown operation ${operation}`);
        // ```
        panic!("run fixture operation {operation} is not known");
    }
    // What: Convert recorded console lines into a JSON string array.
    // Why:  Console order and exact wording are part of the capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const consoleLines = host.logs;
    // ```
    let console_value: Value = Value::Array(
        host.logs()
            .iter()
            .cloned()
            .map(Value::String)
            .collect::<Vec<Value>>(),
    );
    // What: Snapshot the context and evidence directories.
    // Why:  Copied sources, planted text, logs and results file are compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = treeArtifact(join(root.path, context));
    // const evidence = treeArtifact(join(root.path, evidence));
    // ```
    let context_value: Value =
        tree_snapshot(root.path().join(context_relative.as_str()).as_path());
    let evidence_value: Value =
        tree_snapshot(root.path().join(evidence_relative.as_str()).as_path());
    // What: Convert recorded calls with the disposable root normalized.
    // Why:  Exact argument arrays and call order are compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = host.callsValue(root.path);
    // ```
    let calls_value: Value = host.calls_value(root.path());
    // What: Compare every observed field with its captured expected value.
    // Why:  Any difference is a correctness finding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual).toEqual(expected);
    // ```
    assert_eq!(
        result_json, expected["result"],
        "case {name}: result differs"
    );
    assert_eq!(error_json, expected["error"], "case {name}: error differs");
    assert_eq!(
        console_value, expected["console"],
        "case {name}: console lines differ"
    );
    assert_eq!(
        context_value, expected["context"],
        "case {name}: context files differ"
    );
    assert_eq!(
        evidence_value, expected["evidence"],
        "case {name}: evidence files differ"
    );
    assert_eq!(calls_value, expected["calls"], "case {name}: calls differ");
}

/// Replay every single-control fixture case.
///
/// What:
///     Runs all `run-planted-control` cases in recorded order.
///     Its sibling a single case would leave rejection paths unchecked.
/// Why:
///     the single-control corpus covers noticed,
///     unnoticed,
///     build-failed,
///     signaled and refused runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases.filter((entry) => entry.operation === 'run-planted-control')) replay(testCase);
/// ```
#[test]
fn run_fixture_matches_single_control_cases() {
    // What: Load the captured run fixture.
    // Why:  It holds single and serial cases and their expected artifacts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('run');
    // ```
    let fixture: Value = load_fixture("run");
    // What: Borrow the case array.
    // Why:  Cases are visited in file order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = fixture.cases;
    // ```
    let cases: &Vec<Value> = fixture_cases(&fixture);
    // What: Count cases matching this operation.
    // Why:  Require the corpus actually covers the single-control runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0;
    // ```
    let mut seen: usize = 0;
    // What: Replay every single-control case.
    // Why:  Each case compares its complete observed behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) if (testCase.operation === 'run-planted-control') { seen += 1; replay(testCase); }
    // ```
    for case in cases.iter() {
        if string_field(case, "operation") == "run-planted-control" {
            seen += 1;
            replay_run_case(case);
        }
    }
    // What: Require at least one single-control case.
    // Why:  An empty selection would pass without testing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(seen).toBeGreaterThan(0);
    // ```
    assert!(seen > 0, "run fixture holds single-control cases");
}

/// Replay every serial-controls fixture case.
///
/// What:
///     Runs all `run-planted-controls` cases including results-file-before-failure paths.
///     Its sibling single-case replay would not prove serial order or failure precedence.
/// Why:
///     the corpus fixes all forty-five controls and both failure reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases.filter((entry) => entry.operation === 'run-planted-controls')) replay(testCase);
/// ```
#[test]
fn run_fixture_matches_serial_controls_cases() {
    // What: Load the captured run fixture.
    // Why:  It holds the serial cases and their expected calls and evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('run');
    // ```
    let fixture: Value = load_fixture("run");
    // What: Borrow the case array.
    // Why:  Cases are visited in file order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = fixture.cases;
    // ```
    let cases: &Vec<Value> = fixture_cases(&fixture);
    // What: Count cases matching the serial runner.
    // Why:  Require the corpus actually covers the serial runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0;
    // ```
    let mut seen: usize = 0;
    // What: Replay every serial-controls case.
    // Why:  Each case compares every call and artifact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) if (testCase.operation === 'run-planted-controls') { seen += 1; replay(testCase); }
    // ```
    for case in cases.iter() {
        if string_field(case, "operation") == "run-planted-controls" {
            seen += 1;
            replay_run_case(case);
        }
    }
    // What: Require at least one serial-controls case.
    // Why:  An empty selection would pass without testing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(seen).toBeGreaterThan(0);
    // ```
    assert!(seen > 0, "run fixture holds serial-controls cases");
}

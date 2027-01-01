//! What:
//!  Replays the captured parallel launcher CLI outcomes through the real Rust binary.
//! Why:
//!  Exit status,
//!  output,
//!  created directories,
//!  recorded stand-in calls and the fake registry must match TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run bin/mutation-parallel.ts with inert podman and systemd-run stand-ins
//! ```

use monochromatic_empty_home as _;

#[path = "mutation_launcher_support/fixture_process.rs"]
mod fixture_process;
#[path = "mutation_launcher_support/fixture_values.rs"]
mod fixture_values;
#[path = "mutation_launcher_support/launcher_process.rs"]
mod launcher_process;

use fixture_values::{
    load_launcher_fixture,
    string_map,
    text_field,
};
use launcher_process::{
    Observed,
    run_fixture_case,
};
use serde_json::Value;

/// What:
///  Compare one observed launcher run with its captured expected object.
/// Why:
///  Each fixture row names every field that decides compatibility.
fn assert_row(
    id: &str,
    expected: &Value,
    observed: &Observed,
) {
    // What: Compare the exit code or its absence when a signal ended the launcher.
    // Why: A normal exit is a number while an interrupted launcher has no exit code.
    match expected["exitCode"].as_i64() {
        Some(code) => assert_eq!(
            observed.exit_code,
            Some(i32::try_from(code).expect("exit code fits i32")),
            "{id}: exit code differs"
        ),
        None => assert!(observed.exit_code.is_none(), "{id}: expected no exit code"),
    }
    // What: Compare the ending signal name or its absence.
    // Why: The interrupted launcher row ends by SIGTERM.
    match expected["signal"].as_str() {
        Some(name) => assert_eq!(
            observed.signal.as_deref(),
            Some(name),
            "{id}: signal differs"
        ),
        None => assert!(observed.signal.is_none(), "{id}: expected no signal"),
    }
    // What: Compare standard output text byte for byte.
    // Why: Image and unit lines include plan order and exact diagnostics.
    assert_eq!(
        observed.stdout,
        text_field(expected, "stdout"),
        "{id}: stdout differs"
    );
    // What: Compare standard error according to its captured class.
    // Why: Tooling refusals are exact while unexpected errors compare their first line.
    match text_field(expected, "stderrClass") {
        "exact" => assert_eq!(
            observed.stderr,
            text_field(expected, "stderr"),
            "{id}: stderr differs"
        ),
        "unexpected" => {
            let first_line: &str = text_field(expected, "stderrFirstLine");
            let expected_stderr: String = format!("{first_line}\n");
            assert_eq!(
                observed.stderr, expected_stderr,
                "{id}: unexpected stderr differs"
            );
        }
        other => panic!("{id}: unknown stderr class {other}"),
    }
    // What: Compare the kind of every inspected path.
    // Why: The launcher creates log and temporary directories only after image checks succeed.
    let expected_paths = string_map(&expected["paths"]);
    assert_eq!(observed.paths, expected_paths, "{id}: path kinds differ");
    // What: Compare Podman stand-in calls in order.
    // Why: Image inspection and tag arguments and replacement environments are part of the contract.
    let expected_podman = expected["podmanCalls"]
        .as_array()
        .expect("expected podman calls array");
    assert_eq!(
        &observed.podman_calls, expected_podman,
        "{id}: podman calls differ"
    );
    // What: Compare systemd-run stand-in calls sorted by unit name.
    // Why: Unit arguments and inherited environments are part of the contract.
    let expected_systemd = expected["systemdRunCalls"]
        .as_array()
        .expect("expected systemd-run calls array");
    assert_eq!(
        &observed.systemd_run_calls, expected_systemd,
        "{id}: systemd-run calls differ"
    );
    // What: Compare the fake registry after the run.
    // Why: `--from-tag` tagging must leave exactly the captured tag mappings.
    assert_eq!(
        observed.registry_after, expected["registryAfter"],
        "{id}: registry differs"
    );
    // What: Compare the surviving stand-in child observation when the row records one.
    // Why: The launcher interruption row checks that the unit stand-in kept running briefly.
    match expected["childSurvived"].as_bool() {
        Some(value) => assert_eq!(
            observed.child_survived,
            Some(value),
            "{id}: child survival differs"
        ),
        None => assert!(
            observed.child_survived.is_none(),
            "{id}: expected no child survival observation"
        ),
    }
}

/// What:
///  Every captured launch row matches the Rust binary and its native stand-ins.
/// Why:
///  This is the durable oracle replay for the executable entry point.
#[test]
fn captured_launcher_cli_cases_match_the_fixture() {
    // What: Load the committed launcher CLI corpus.
    // Why: Every row pins one executable outcome and its artifacts.
    let root: Value = load_launcher_fixture("launcher-cli.json");
    assert_eq!(
        text_field(&root, "sourceCommit"),
        "879c2d54de180254dbb6ec76b9501a296f7b9bf3"
    );
    // What: Read every captured case row.
    // Why: Each row runs in its own disposable root with the native stand-ins.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("launcher CLI fixture cases");
    for row in cases {
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("launcher CLI row input");
        let expected: &Value = row.get("expected").expect("launcher CLI row expected");
        // What: Run the real executable and read back its artifacts.
        // Why: No real unit, container or Podman runs; only the copied native stand-ins answer.
        let observed: Observed = run_fixture_case(id, input);
        // What: Compare every captured compatibility field.
        // Why: A single differing field is a finding about the port.
        assert_row(id, expected, &observed);
    }
}

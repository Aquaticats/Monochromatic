//! What:
//!  Replays every captured parallel launcher CLI refusal through the real Rust binary.
//! Why:
//!  All rejected option rows,
//!  the duplicate unit name plan refusal and the tag template refusal must exit nonzero
//!  without creating directories or calling stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run bin/mutation-parallel.ts with rejected arguments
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
use std::collections::BTreeSet;

/// What:
///  Add the log and temporary path inspection to a refusal input.
/// Why:
///  Every refusal row must leave both directories absent.
fn with_path_inspection(input: &Value) -> Value {
    // What: Clone the fixture input so the corpus value stays unchanged.
    // Why: The replay adds two inspected paths to the disposable run.
    let mut prepared: Value = input.clone();
    // What: Insert the inspected path list into the input object.
    // Why: The shared runner reads it to classify logs and tmp after the process exits.
    if let Some(object) = prepared.as_object_mut() {
        let inspected: Value = Value::Array(vec![
            Value::String(String::from("logs")),
            Value::String(String::from("tmp")),
        ]);
        object.insert(String::from("inspectPaths"), inspected);
    }
    return prepared;
}

/// What:
///  Check one refusal row against the observed binary outcome.
/// Why:
///  Tooling refusals compare their exact message while parser refusals compare the TypeError class.
fn check_refusal(
    id: &str,
    kind: &str,
    expected: &Value,
    observed: &Observed,
) {
    // What: Compare the rejection exit status.
    // Why: Every refusal exits one without a signal.
    let status: i64 = expected["status"]
        .as_i64()
        .expect("refusal status is a number");
    assert_eq!(
        observed.exit_code,
        Some(i32::try_from(status).expect("status fits i32")),
        "{id}: refusal status differs"
    );
    assert!(observed.signal.is_none(), "{id}: refusal ended by signal");
    // What: Compare standard output.
    // Why: A refused launch prints no output.
    assert_eq!(
        observed.stdout,
        text_field(expected, "stdout"),
        "{id}: refusal stdout differs"
    );
    // What: Compare standard error according to the refusal kind.
    // Why: Tooling refusals print only their message while parser refusals start with TypeError.
    if kind == "tooling_error" {
        assert_eq!(
            observed.stderr,
            text_field(expected, "stderr"),
            "{id}: tooling refusal stderr differs"
        );
    } else {
        assert!(
            observed.stderr.starts_with("TypeError: "),
            "{id}: parser refusal does not start with TypeError, got {:?}",
            observed.stderr
        );
        assert!(
            observed.stderr.len() > "TypeError: ".len(),
            "{id}: parser refusal message is empty"
        );
    }
    // What: Compare inspected directory kinds.
    // Why: A refused launch creates neither the log nor the temporary directory.
    let expected_paths = string_map(&expected["paths"]);
    assert_eq!(
        observed.paths, expected_paths,
        "{id}: refusal path kinds differ"
    );
    // What: Check both stand-in call lists are empty.
    // Why: A refused launch starts no Podman inspection and no unit.
    assert!(
        observed.podman_calls.is_empty(),
        "{id}: refusal recorded Podman calls"
    );
    assert!(
        observed.systemd_run_calls.is_empty(),
        "{id}: refusal recorded systemd-run calls"
    );
    // What: Check the fake registry stayed an empty object and no child observation exists.
    // Why: A refusal writes no images and interrupts no launcher.
    assert_eq!(
        observed.registry_after,
        Value::Object(serde_json::Map::new()),
        "{id}: refusal changed the image registry"
    );
    assert!(
        observed.child_survived.is_none(),
        "{id}: refusal observed a child"
    );
}

/// What:
///  Every captured refusal row matches the Rust binary.
/// Why:
///  The refused inputs are the captured negative paths of the launcher CLI.
#[test]
fn captured_launcher_refusals_match_the_fixture() {
    // What: Load the committed refusal corpus.
    // Why: Every row pins one rejected command line or plan failure.
    let root: Value = load_launcher_fixture("launcher-refusals.json");
    assert_eq!(
        text_field(&root, "sourceCommit"),
        "879c2d54de180254dbb6ec76b9501a296f7b9bf3"
    );
    // What: Read every refusal row.
    // Why: Each row runs in its own disposable fixture root.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("launcher refusal fixture cases");
    for row in cases {
        let id: &str = text_field(row, "id");
        let kind: &str = text_field(row, "kind");
        let input: &Value = row.get("input").expect("refusal row input");
        let expected: &Value = row.get("expected").expect("refusal row expected");
        // What: Prepare input with log and temporary path inspection.
        // Why: Refusals must leave both directories missing.
        let prepared: Value = with_path_inspection(input);
        // What: Run the real executable with the rejected command line.
        // Why: Only the native stand-ins exist on PATH and no real program runs.
        let observed: Observed = run_fixture_case(id, &prepared);
        // What: Compare the refusal outcome.
        // Why: Exact tooling messages and parser class checks stay pinned to the corpus.
        check_refusal(id, kind, expected, &observed);
    }
}

/// What:
///  Every rejected option row of the captured options corpus has a CLI refusal row.
/// Why:
///  The launcher executable must reject the same inputs the option parser captures.
#[test]
fn every_rejected_option_case_has_a_cli_refusal_row() {
    // What: Parse the committed option fixture directly.
    // Why: Its rejected rows are the complete set of validated option refusals.
    let options_root: Value =
        serde_json::from_str(include_str!("../fixtures/mutation-arguments/options.json"))
            .expect("options fixture is JSON");
    let option_cases = options_root
        .get("cases")
        .and_then(Value::as_array)
        .expect("option fixture cases");
    // What: Collect the refusal identifiers present in the launcher refusal corpus.
    // Why: Each rejected option row must appear as an executable refusal row.
    let refusal_root: Value = load_launcher_fixture("launcher-refusals.json");
    let refusal_cases = refusal_root
        .get("cases")
        .and_then(Value::as_array)
        .expect("refusal fixture cases");
    let mut present: BTreeSet<String> = BTreeSet::<String>::new();
    for row in refusal_cases {
        present.insert(String::from(text_field(row, "id")));
    }
    // What: Check every rejected option identifier has a matching executable row.
    // Why: A missing row would leave that refusal untested through the binary.
    for row in option_cases {
        let rejected: bool = row["expected"]["ok"].as_bool() == Some(false);
        if !rejected {
            continue;
        }
        let id: String = format!("options:{}", text_field(row, "id"));
        assert!(
            present.contains(id.as_str()),
            "{id}: no executable refusal row"
        );
    }
}

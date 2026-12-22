//! What:
//!  Replays `fixtures/fuzz-plan-inputs/options.json` against the clap option parser.
//! Why:
//!  Every accepted numeric spelling,
//!  repeated option and rejected argument from the TypeScript parser must keep its result and sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(parseOptions(testCase.input.options), testCase.outcome);
//! ```

/// What:
///  `fuzz_options` is the option parser under replay.
/// Why:
///  The test calls its typed API on each captured command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseOptions } from './fuzz-options.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options::parse_options;
/// What:
///  The target tuple type is the registered row shape compared with the fixture.
/// Why:
///  The expected selected targets carry name and dictionary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FuzzTarget } from './fuzz-options.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_targets::{
    FuzzTarget,
    TARGETS,
};
/// What:
///  `Value` is the parsed JSON fixture document.
/// Why:
///  Captured cases are read through the shared fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;

/// What:
///  Bring the shared fixture helpers into this test module.
/// Why:
///  `fuzz_options_fixture_support` reads JSON fields and converts option lists for every replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, boolean, field, integer, load_fixture, string, strings } from './support';
/// ```
use crate::fuzz_options_support::{
    array,
    boolean,
    field,
    integer,
    load_fixture,
    string,
    strings,
};

/// What:
///  The committed option fixture document.
/// Why:
///  It holds the target table and every captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/fuzz-plan-inputs/options.json'));
/// ```
const OPTIONS_FIXTURE: &str = include_str!("../../fixtures/fuzz-plan-inputs/options.json");

/// What:
///  `target_rows` turns a JSON target array into name and dictionary pairs.
/// Why:
///  Both the registration table and captured selected targets use this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetRows(value: Value): [string, string][] {
///   return value.map((row) => [row.name, row.dictionary]);
/// }
/// ```
fn target_rows(value: &Value) -> Vec<(String, String)> {
    // What: `rows` collects each target's name and dictionary in array order.
    // Why:  The comparison checks both order and values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: [string, string][] = [];
    // ```
    let mut rows: Vec<(String, String)> = Vec::<(String, String)>::new();
    for item in array(value) {
        rows.push((
            String::from(string(field(item, "name"))),
            String::from(string(field(item, "dictionary"))),
        ));
    }
    return rows;
}

/// What:
///  `registered_target_rows` converts the Rust constant table to the same rows.
/// Why:
///  The fixture's target order and dictionary names are checked against the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registeredTargetRows(): [string, string][] {
///   return TARGETS.map((target) => [target.name, target.dictionary]);
/// }
/// ```
fn registered_target_rows() -> Vec<(String, String)> {
    // What: `rows` collects the static registration table as pair text.
    // Why:  It compares directly with the JSON target rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: [string, string][] = [];
    // ```
    let mut rows: Vec<(String, String)> = Vec::<(String, String)>::new();
    for target in TARGETS {
        // What: `FuzzTarget` is copied out of the shared slice before building its row.
        // Why:  The closure body reads the borrowed static record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const target of TARGETS) rows.push([target.name, target.dictionary]);
        // ```
        let borrowed: &FuzzTarget = target;
        rows.push((
            String::from(borrowed.name),
            String::from(borrowed.dictionary),
        ));
    }
    return rows;
}

/// What:
///  `registered_targets_match_captured_table` checks every registered target row.
/// Why:
///  The option parser and frontend run this exact order and dictionary mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(targets).toEqual(fixture.targets);
/// ```
#[test]
fn registered_targets_match_captured_table() {
    let fixture: Value = load_fixture(OPTIONS_FIXTURE);
    assert_eq!(
        registered_target_rows(),
        target_rows(field(&fixture, "targets"))
    );
}

/// What:
///  `parse_options_matches_captured_cases` replays every accepted and rejected command line.
/// Why:
///  The fixture pins the typed result,
///  error name and exact rejection sentence for every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) { ... }
/// ```
#[test]
fn parse_options_matches_captured_cases() {
    let fixture: Value = load_fixture(OPTIONS_FIXTURE);
    let cases: &[Value] = array(field(&fixture, "cases"));
    assert!(!cases.is_empty(), "fixture holds option cases");
    for case in cases {
        // What: `case_id` names the fixture case in an assertion failure.
        // Why:  A failing spelling must identify its row immediately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const caseId = testCase.id;
        // ```
        let case_id: &str = string(field(case, "id"));
        // What: `arguments` is the captured list after the script path.
        // Why:  It is the parser's input slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const arguments = testCase.input.options;
        // ```
        let arguments: Vec<String> = strings(field(field(case, "input"), "options"));
        let result = parse_options(arguments.as_slice());
        // What: `outcome` holds the captured success or rejection record.
        // Why:  Its `ok` flag chooses which half to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = testCase.outcome;
        // ```
        let outcome: &Value = field(case, "outcome");
        let accepted: bool = boolean(field(outcome, "ok"));
        if accepted {
            // What: `parsed` is the accepted typed option value.
            // Why:  The test compares build-only,
            //  seconds and selected targets.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parsed = parseOptions(arguments);
            // ```
            let parsed = match result {
                Ok(parsed) => parsed,
                Err(error) => panic!("{case_id} should be accepted, got {error}"),
            };
            let expected: &Value = field(outcome, "value");
            assert_eq!(
                parsed.build_only,
                boolean(field(expected, "buildOnly")),
                "{case_id}"
            );
            assert_eq!(
                u64::from(parsed.seconds_per_target),
                integer(field(expected, "secondsPerTarget")),
                "{case_id}"
            );
            let selected_rows: Vec<(String, String)> = parsed
                .selected_targets
                .iter()
                .map(|target| {
                    return (
                        String::from(target.name),
                        String::from(target.dictionary),
                    );
                })
                .collect();
            assert_eq!(
                selected_rows,
                target_rows(field(expected, "selectedTargets")),
                "{case_id}"
            );
        } else {
            // What: `error` is the typed option refusal.
            // Why:  Rejected options must keep the TypeScript name and message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let error: FuzzOptionsError;
            // try { parseOptions(arguments); } catch (caught) { error = caught; }
            // ```
            let error = match result {
                Ok(_) => panic!("{case_id} should be rejected"),
                Err(error) => error,
            };
            let expected_error: &Value = field(outcome, "error");
            assert_eq!(
                error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            assert_eq!(
                error.to_string(),
                string(field(expected_error, "message")),
                "{case_id}"
            );
        }
    }
}

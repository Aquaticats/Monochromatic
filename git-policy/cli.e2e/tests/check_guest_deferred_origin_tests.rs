//! What:
//!  Fixture comparisons for the deferred-origin guest driver's captured TypeScript behavior.
//! Why:
//!  The committed corpus is the durable oracle for command validation,
//!  recipe order,
//!  guest scripts,
//!  marker refusals,
//!  multi-failure output and logs.
//!  Each case runs only through inert local stand-ins in a fixed PATH.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of cases) expect(runCase(testCase)).toEqual(testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Import the shared support module.
/// What:
///     It creates one disposable case and builds the actual JSON record
///     (sibling test files cover CLI grammar rejection separately).
/// Why:
///     The two embedded fixture documents share one case runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCase } from './support.ts';
/// ```
mod check_guest_deferred_origin_support;

/// Import the case runner and mode switch.
/// What:
///     `run_case` builds the actual record;
/// `CaseRunMode` chooses library or binary execution (sibling fixture helpers read the documents).
/// Why:
///     Run cases use a tiny snapshot tree through the library entry;
/// cli cases also exercise the compiled executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(testCase, 'library');
/// ```
use check_guest_deferred_origin_support::check_guest_deferred_origin_case::{
    cases_of,
    run_case,
};

/// The committed command-line cases document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/guest-deferred-origin/cli-cases.json', 'utf8');
/// ```
const CLI_CASES_TEXT: &str = include_str!("../fixtures/guest-deferred-origin/cli-cases.json");

/// The committed run and multi-failure cases document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/guest-deferred-origin/run-cases.json', 'utf8');
/// ```
const RUN_CASES_TEXT: &str = include_str!("../fixtures/guest-deferred-origin/run-cases.json");

/// Compare every command-line case through the reusable library entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cliCases) expect(runCase(testCase)).toEqual(testCase.expected);
/// ```
#[test]
fn cli_library_cases_match_captured_records() {
    // What: Walk every captured command-line case in document order.
    // Why:  Every case's actual record must equal its captured expected value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) expect(runCase(testCase, 'library')).toEqual(testCase.expected);
    // ```
    let cases = cases_of(CLI_CASES_TEXT);
    assert!(!cases.is_empty(), "the cli fixture holds cases");
    for case in &cases {
        // What: Read this case's name for a failing assertion message.
        // Why:  A difference names the case that disagreed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = testCase.name;
        // ```
        let name: &str = case["name"].as_str().expect("case name is text");
        // What: Run the case through the library entry and compare.
        // Why:  Default log folder handling is exercised with scratch default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(runCase(testCase, 'library')).toEqual(testCase.expected);
        // ```
        let actual = run_case(case, false);
        assert_eq!(actual, case["expected"], "cli case {name}");
    }
}

/// Compare every run and multi-failure case through the reusable library entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of runCases) expect(runCase(testCase)).toEqual(testCase.expected);
/// ```
#[test]
fn run_library_cases_match_captured_records() {
    // What: Walk every captured run case in document order.
    // Why:  Calls, guest scripts, markers, logs and multiple failures all
    //       compare with the TypeScript oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of cases) expect(runCase(testCase, 'library')).toEqual(testCase.expected);
    // ```
    let cases = cases_of(RUN_CASES_TEXT);
    assert!(!cases.is_empty(), "the run fixture holds cases");
    for case in &cases {
        // What: Read this case's name for a failing assertion message.
        // Why:  A difference names the case that disagreed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = testCase.name;
        // ```
        let name: &str = case["name"].as_str().expect("case name is text");
        // What: Run the case through the library entry with a tiny snapshot
        // tree and compare.
        // Why:  The real snapshot copy and guest scripts execute without a
        //       guest or a large repository copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(runCase(testCase, 'library')).toEqual(testCase.expected);
        // ```
        let actual = run_case(case, false);
        assert_eq!(actual, case["expected"], "run case {name}");
    }
}

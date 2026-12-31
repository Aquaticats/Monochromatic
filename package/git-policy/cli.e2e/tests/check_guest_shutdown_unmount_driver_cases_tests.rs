//! What:
//!  Controls replaying every captured shutdown-unmount driver case through the reusable Rust driver body.
//! Why:
//!  The committed reference corpus is the durable oracle for options,
//!  command order,
//!  paths,
//!  logs,
//!  modes,
//!  errors and stores.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of cases) expect(actual).toEqual(testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Include the disposable case workspace helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workspaceFromCase } from './case_workspace.ts';
/// ```
#[path = "check_guest_shutdown_unmount_support/case_workspace.rs"]
mod case_workspace;

/// Include the captured comparison helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertCaseMatches } from './case_comparison.ts';
/// ```
#[path = "check_guest_shutdown_unmount_support/case_comparison.rs"]
mod case_comparison;

/// Import the JSON value type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  Replay all captured driver cases through the reusable driver entry.
/// Why:
///  This covers create,
///  prepare,
///  run,
///  destroy and all,
///  every captured refusal and every recorded invocation,
///  log and store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of driverCases) runLibrary(testCase);
/// ```
#[test]
fn captured_driver_cases_match_through_the_reusable_driver() {
    let document: Value = serde_json::from_str(include_str!(
        "../fixtures/guest-shutdown-unmount/driver_cases.json"
    ))
    .expect("the driver reference corpus is JSON");
    let cases: &Vec<Value> = document
        .get("cases")
        .and_then(Value::as_array)
        .expect("the driver fixture has cases");
    let mut checked: usize = 0;
    for case in cases {
        let workspace = case_workspace::workspace_from_case(case);
        let (result, reporter) = case_workspace::run_library(&workspace);
        let console_text: String = reporter.stderr_lines.join("\n");
        let actual = case_comparison::actual_from_library(
            result,
            reporter.stdout.as_str(),
            console_text.as_str(),
            &workspace,
        );
        let expected: &Value = case.get("expected").expect("the case has expected fields");
        case_comparison::assert_case_matches(case, expected, &actual);
        checked += 1;
    }
    assert!(checked > 0, "the driver fixture ran no cases");
    assert_eq!(checked, cases.len(), "every captured case ran once");
}

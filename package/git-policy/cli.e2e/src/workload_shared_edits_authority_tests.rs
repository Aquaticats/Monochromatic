//! What:
//!  Captured rejected-input controls for the adjacent-edit content helper.
//! Why:
//!  The corpus pins the exact RangeError class name and message for rejected positive and negative indexes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-subsumption-fixture.ts rejected adjacentEditContent indexes
//! ```

/// Import the adjacent content builder and placement.
/// What:
///     `adjacent_edit_content` and `AdjacentPlacement` are the operation and mode under test.
/// Why:
///     The rejected index paths come from the same builder the workload calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentEditContent } from './subsumption-adjacent-edits-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    AdjacentPlacement,
    adjacent_edit_content,
};
/// Import the reference corpus reader.
/// What:
///     `reference_document` parses the committed authority rows.
/// Why:
///     Rejected cases are compared with the captured TypeScript errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/workload-shared-edits/workload_shared_edits_cases.json', 'utf8'))
/// ```
use crate::workload_shared_edits_reference_fixtures::reference_document;
/// Import the fixed unit-test base lines.
/// What:
///     `base_lines` builds the sixty plain lines the adjacent helper edits.
/// Why:
///     The rejected index still measures the line count from this base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit-test fixtures
/// ```
use crate::workload_shared_edits_test_support::base_lines;

/// What:
///  Check rejected adjacent line indexes against the captured error name and message.
/// Why:
///  The rejected helper paths pin the JavaScript RangeError text for positive and negative indexes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => adjacentEditContent({ baseLines, at: 60, placement: 'after' })).toThrow('Invalid index : 60');
/// ```
#[test]
fn adjacent_edit_rejections_match_captured_errors() {
    // What: Parse the corpus and build the fixed base lines.
    // Why: The rejection inputs are the captured indexes and the unit-test base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // const lines = baseLines();
    // ```
    let document = reference_document();
    let lines = base_lines();
    assert!(
        !document.authority.scenario_errors.is_empty(),
        "the corpus captures rejection rows"
    );
    for captured in &document.authority.scenario_errors {
        // What: Check the captured operation name and derive its line index from the case name.
        // Why: The case name encodes the exact rejected index without duplicating it in the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const suffix = captured.name.replace('adjacent-first-line-index-', '');
        // ```
        assert_eq!(captured.operation, "adjacentEditContent");
        let suffix: &str = captured
            .name
            .strip_prefix("adjacent-first-line-index-")
            .unwrap_or_else(|| panic!("unexpected error case name {}", captured.name));
        let at: i64 = suffix
            .parse()
            .unwrap_or_else(|error| panic!("invalid index text {suffix}: {error}"));
        // What: Call the adjacent content builder with the rejected index.
        // Why: Its error value must match the capture's class name and message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = catchError(() => adjacentEditContent({ baseLines, at, placement: 'after' }));
        // ```
        let result = adjacent_edit_content(lines.as_slice(), at, AdjacentPlacement::After);
        let error = match result {
            Ok(_unexpected) => panic!("{} must be rejected", captured.name),
            Err(found) => found,
        };
        assert_eq!(error.name(), captured.error_name, "{} name", captured.name);
        assert_eq!(
            error.message(),
            captured.message,
            "{} message",
            captured.name
        );
    }
}

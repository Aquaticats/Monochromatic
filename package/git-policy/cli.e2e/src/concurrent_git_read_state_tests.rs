//! What:
//!  Captured-fixture controls for the tree bytes to content state helper.
//! Why:
//!  Absent content and present bytes of several shapes must map to the captured content state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stateOf cases from git-read-cases.json
//! ```

/// Import the content state helper under test.
/// What:
///     `state_of` turns optional tree bytes into absent content or a present SHA-256 digest.
/// Why:
///     Observation compares landed bytes through this shared content state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateOf } from './git-read-fixture.ts';
/// ```
use crate::concurrent_git_read_history::state_of;

/// Import the shared captured fixture readers.
/// What:
///     `git_read_fixture` reads the oracle document and `bytes_field` decodes byte arrays.
/// Why:
///     The state cases share the committed fixture without duplicating its parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('git-read-cases.json', 'utf8'))
/// ```
use crate::concurrent_git_read_test_repository::{
    bytes_field,
    git_read_fixture,
};

/// Import the captured bytes newtype.
/// What:
///     `CapturedBytes` owns the exact bytes stateOf reduces.
/// Why:
///     The content state helper takes the same bytes type tree reads return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(data)
/// ```
use crate::concurrent_report_ledger_model::CapturedBytes;

/// Import the JSON value type used for fixture comparisons.
/// What:
///     `Value` compares the serialized actual content state with the captured expected value.
/// Why:
///     Content states serialize in the same tagged JSON shape the fixture stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(stateOf(bytes))
/// ```
use serde_json::Value;

/// What:
///  Check `stateOf` against every captured content state.
/// Why:
///  Absent content and present bytes of several shapes must map to the captured model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stateOf(bytes)).toEqual(expected)
/// ```
#[test]
fn state_of_cases_match_captured_fixture() {
    let root: Value = git_read_fixture();
    let cases: &Vec<Value> = root["cases"]["stateOf"]
        .as_array()
        .expect("stateOf cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let present: bool = test_case["input"]["present"]
            .as_bool()
            .expect("stateOf input names present");
        let actual = if present {
            let bytes: CapturedBytes = CapturedBytes(bytes_field(&test_case["input"]["bytes"]));
            state_of(Some(&bytes))
        } else {
            state_of(None)
        };
        let actual_value: Value = serde_json::to_value(actual).expect("content state serializes");
        assert_eq!(actual_value, test_case["expected"], "{name}");
    }
}

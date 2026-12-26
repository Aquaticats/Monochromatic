//! What:
//!     Unit controls for the JSON shape of a printed passage record.
//! Why:
//!     The command tests inspect the full process boundary,
//!     and this control keeps the record field names fixed beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // listing.test.ts
//! ```

/// Import the record type from the parent module.
/// What:
///     `super::*` brings `PassageRecord` into the test module.
/// Why:
///     The test serializes the same struct the scan prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PassageRecord } from './listing.ts';
/// ```
use super::*;

/// What:
///     Checks that a record serializes with `path`,
///     `startLine`,
///     `endLine` and `text` in camel case.
/// Why:
///     The printed JSON contract names these four fields exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a passage record serializes with the contract field names', () => { ... });
/// ```
#[test]
fn a_passage_record_serializes_with_the_contract_field_names() {
    let record: PassageRecord<'_> = PassageRecord {
        path: "notes.md",
        start_line: 3,
        end_line: 5,
        text: "a passage of enough words",
    };
    let line: String = serde_json::to_string(&record).expect("a plain record serializes");
    let value: serde_json::Value = serde_json::from_str(line.as_str()).expect("line is JSON");
    assert_eq!(value["path"], "notes.md");
    assert_eq!(value["startLine"], 3);
    assert_eq!(value["endLine"], 5);
    assert_eq!(value["text"], "a passage of enough words");
    assert!(value.get("start_line").is_none());
}

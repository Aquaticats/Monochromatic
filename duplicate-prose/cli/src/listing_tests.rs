//! What:
//!     Unit controls for the JSON shape of a printed place record.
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
///     `super::*` brings `PlaceRecord` into the test module.
/// Why:
///     The test serializes the same struct the scan prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceRecord } from './listing.ts';
/// ```
use super::*;

/// What:
///     Checks that a record serializes with `path`,
///     `headingLine`,
///     `titles`,
///     `number`,
///     `words`,
///     `paragraphFirstLines` and `text` in camel case.
/// Why:
///     The printed JSON contract names these fields exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a place record serializes with the contract field names', () => { ... });
/// ```
#[test]
fn a_place_record_serializes_with_the_contract_field_names() {
    let paragraph_lines: Vec<usize> = vec![3, 5];
    let record: PlaceRecord<'_> = PlaceRecord {
        path: "notes.md",
        heading_line: 1,
        titles: "Section > Inner",
        number: 0,
        words: 44,
        paragraph_first_lines: paragraph_lines.as_slice(),
        text: "a place of enough words",
    };
    let line: String = serde_json::to_string(&record).expect("a plain record serializes");
    let value: serde_json::Value = serde_json::from_str(line.as_str()).expect("line is JSON");
    assert_eq!(value["path"], "notes.md");
    assert_eq!(value["headingLine"], 1);
    assert_eq!(value["titles"], "Section > Inner");
    assert_eq!(value["number"], 0);
    assert_eq!(value["words"], 44);
    let expected_lines: serde_json::Value =
        serde_json::from_str("[3, 5]").expect("the expected line list is JSON");
    assert_eq!(value["paragraphFirstLines"], expected_lines);
    assert_eq!(value["text"], "a place of enough words");
    assert!(value.get("heading_line").is_none());
    assert!(value.get("paragraph_first_lines").is_none());
}

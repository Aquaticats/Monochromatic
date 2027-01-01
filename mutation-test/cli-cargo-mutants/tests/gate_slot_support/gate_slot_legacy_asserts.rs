//! What:
//!  Fixture comparison helpers for the legacy lock tests.
//! Why:
//!  Each replayed row checks a standing,
//!  a boolean file state or a normalized tooling message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await probeLegacyLock(...)).toBe(expected.standing);
//! ```

use crate::gate_slot_fixture_load;
use crate::gate_slot_normalize;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_common::LegacyStanding;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Checks a rejected tooling outcome against the fixture row's expected object.
pub fn assert_error_matches(
    id: &str,
    actual: &GateSlotError,
    expected: &Value,
    root: &str,
) {
    assert_eq!(
        expected["ok"].as_bool(),
        Some(false),
        "{id}: expected refusal"
    );
    assert_eq!(
        actual.name(),
        gate_slot_fixture_load::text(expected, "name"),
        "{id}: name"
    );
    let normalized: Value =
        gate_slot_normalize::normalize(&Value::String(String::from(actual.message())), root, "");
    assert_eq!(
        normalized.as_str().expect("normalized message"),
        gate_slot_fixture_load::text(expected, "message"),
        "{id}: message"
    );
}

/// Checks an expected standing string against the actual standing.
pub fn assert_standing(
    id: &str,
    standing: LegacyStanding,
    expected: &Value,
) {
    assert_eq!(
        standing.as_str(),
        gate_slot_fixture_load::text(expected, "standing"),
        "{id}: standing"
    );
}

/// Reads a boolean field from the fixture value object.
pub fn expected_bool(
    value: &Value,
    key: &str,
) -> bool {
    return value
        .get(key)
        .and_then(Value::as_bool)
        .expect("expected boolean field");
}

/// Checks whether a path exists as a plain file.
pub fn file_exists(path: &Path) -> bool {
    return fs::symlink_metadata(path)
        .map(|metadata| return metadata.is_file())
        .unwrap_or(false);
}

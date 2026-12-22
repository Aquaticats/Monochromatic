//! What:
//!  Checking a typed mutation-units failure against a captured rejection object.
//! Why:
//!  Tooling and unexpected branches both carry a class name and exact message bytes.

/// Import the fixture text field reader.
use crate::fixture_basics::text_field;
/// Import the shared mutation failure carrier.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
/// Import JSON values for fixture comparison.
use serde_json::Value;

/// What:
///  Compare a typed failure with the captured error object.
/// Why:
///  Both class name and whole message are pinned by the corpus.
pub fn assert_mutation_error(
    actual: &MutationUnitsError,
    expected: &Value,
    id: &str,
) {
    let error = expected
        .get("error")
        .expect("rejected outcome has an error object");
    assert_eq!(
        actual.name(),
        text_field(error, "name"),
        "{id}: error name differs"
    );
    assert_eq!(
        actual.message(),
        text_field(error, "message"),
        "{id}: error message differs"
    );
}

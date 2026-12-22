//! What:
//!  Checking a pure parser's shared tooling error against a captured row.
//! Why:
//!  Shard and regex rejections compare the shared error class name and exact message.

/// Import the fixture text field reader.
use crate::fixture_basics::text_field;
/// Import the shared tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import JSON values for fixture comparison.
use serde_json::Value;

/// What:
///  Compare a tooling rejection with the captured error object.
/// Why:
///  A changed sentence or class name is a behavior difference.
pub fn assert_tooling(
    actual: &CargoMutantsToolingError,
    expected: &Value,
    id: &str,
) {
    let error = expected
        .get("error")
        .expect("rejected outcome has an error object");
    assert_eq!(actual.name(), text_field(error, "name"), "{id}: error name");
    assert_eq!(
        actual.message(),
        text_field(error, "message"),
        "{id}: error message"
    );
}

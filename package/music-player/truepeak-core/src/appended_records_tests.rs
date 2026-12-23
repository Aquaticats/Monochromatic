//! Unit tests for the appended-record file module.

use super::*;

// The exact final name is built from the kind and the two numbers.
#[test]
fn file_name_spells_kind_and_both_numbers_in_fixed_lowercase_hex() {
    assert_eq!(
        file_name(FileKind::Facts, 2, 5),
        "facts-0000000000000002-0000000000000005"
    );
}

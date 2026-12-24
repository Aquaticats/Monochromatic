//! The key's name must be one key of this app and never the list of all apps.

/// Imports what is tested.
use super::key_path;

#[test]
fn an_empty_id_or_one_with_a_backslash_names_no_key() {
    assert!(key_path("").is_err());
    assert!(key_path("Company\\Product").is_err());
    assert!(key_path("Company.Product").is_ok());
}

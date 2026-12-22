//! What:
//!  Direct vectors for manifest names,
//!  quotes and table headers.
//! Why:
//!  Every branch of the name,
//!  inline-field and table grammar is compared with its TypeScript answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // nameLengthOf, namesOfPath, isQuoted, unquoted, fieldsOfValue, sectionOf, dependencyTableOf
//! ```

use crate::support;

/// Captured `nameLengthOf` vectors.
#[test]
fn name_length_vectors_match_capture() {
    support::check_all_name_lengths();
}

/// Captured `namesOfPath` vectors.
#[test]
fn names_of_path_vectors_match_capture() {
    support::check_all_names_of_path();
}

/// Captured `isQuoted` and `unquoted` vectors.
#[test]
fn quote_helpers_vectors_match_capture() {
    support::check_all_quote_helpers();
}

/// Captured `fieldsOfValue` vectors.
#[test]
fn fields_of_value_vectors_match_capture() {
    support::check_all_fields_of_value();
}

/// Captured `sectionOf` vectors.
#[test]
fn section_vectors_match_capture() {
    support::check_all_sections();
}

/// Captured `dependencyTableOf` vectors.
#[test]
fn dependency_table_vectors_match_capture() {
    support::check_all_dependency_tables();
}

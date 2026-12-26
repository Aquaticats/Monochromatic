//! What:
//!     The controls of `equal_names.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('tellApart', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './equal_names.ts';
/// ```
use super::*;

/// Only names that are there more than once change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal names get numbers', () => ...);
/// ```
#[test]
fn equal_names_get_numbers_and_others_stay() {
    let names: Vec<String> = ["Memory", "Wi-Fi", "Memory"].map(str::to_string).to_vec();
    assert_eq!(tell_apart(&names), ["Memory 1", "Wi-Fi", "Memory 2"]);
    assert!(tell_apart(&[]).is_empty());
}

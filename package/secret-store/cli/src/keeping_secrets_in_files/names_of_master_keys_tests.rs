//! What:
//! Which names a master key can have.
//! Why:
//! A name is a part of a file name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('names of master keys', () => {});
//! ```

/// What:
/// The parts under test.
/// Why:
/// The two names that every installation has must be good ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName, THIS_COMPUTER, WITH_A_COPY } from './names_of_master_keys.ts';
/// ```
use super::{
    MasterKeyName,
    THIS_COMPUTER,
    WITH_A_COPY,
};

/// Only names that are safe in a file name are taken.
#[test]
fn names_are_safe_in_file_names() {
    for text in [THIS_COMPUTER, WITH_A_COPY, "throwaway", "a", "2-x"] {
        let name = MasterKeyName::from_text(text).expect("is a name");
        assert_eq!((name.as_text(), name.to_string().as_str()), (text, text));
    }
    for text in ["", "-a", "A", "a.b", "../a", "a/b", "a b", "ä", "a_b"] {
        MasterKeyName::from_text(text).expect_err(text);
    }
    assert_eq!(MasterKeyName::this_computer().as_text(), THIS_COMPUTER);
    assert_eq!(MasterKeyName::with_a_copy().as_text(), WITH_A_COPY);
}

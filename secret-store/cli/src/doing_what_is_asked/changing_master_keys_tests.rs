//! What:
//! What of a master key is shown.
//! Why:
//! A person copies it by hand,
//! so it has to be short and still be everything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('changing master keys', () => {});
//! ```

/// What:
/// The part under test.
/// Why:
/// It leaves the long public half out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withoutThePublicHalf } from './changing_master_keys.ts';
/// ```
use super::without_the_public_half;

/// What:
/// A master key.
/// Why:
/// The test makes one and reads it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// One line is enough to have the same key again.
/// It opens what was locked before,
/// so its two halves are the same as well.
#[test]
fn one_line_is_the_whole_key() {
    let key = TheKey::new_random();
    let whole = key.to_text();
    let line = without_the_public_half(&whole);
    assert!(!line.contains('#') && !line.contains('\n') && !line.is_empty());
    let again = TheKey::from_text(line).expect("is a key");
    assert_eq!(*again.to_text(), *whole);
}

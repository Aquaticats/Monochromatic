//! What:
//! Reading the person outside a user namespace from its map.
//! Why:
//! A rootless namespace and a real root have different maps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the person outside a user namespace', () => {});
//! ```

/// What:
/// The pure function under test.
/// Why:
/// It is given maps of the shapes Linux writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outsideNumber } from './the_person_outside_a_user_namespace.ts';
/// ```
use super::outside_number;

/// A root inside a rootless namespace is the person outside.
#[test]
fn root_in_a_rootless_namespace_is_the_person_outside() {
    assert_eq!(
        outside_number("         0       1000          1\n", 0),
        Ok(1000)
    );
}

/// A real root maps root to root.
#[test]
fn a_real_root_stays_zero() {
    assert_eq!(
        outside_number("         0          0 4294967295\n", 0),
        Ok(0)
    );
}

/// A person outside a namespace maps to the same number.
#[test]
fn a_person_with_a_namespace_of_own_stays_the_same() {
    assert_eq!(
        outside_number("      1000       1000          1\n", 1000),
        Ok(1000)
    );
}

/// A map that does not cover the person or has another shape is refused.
#[test]
fn a_map_without_the_person_is_refused() {
    assert!(outside_number("         0       1000          1\n", 1001).is_err());
    assert!(outside_number("", 0).is_err());
    assert!(outside_number("0 1000\n", 0).is_err());
    assert!(outside_number("zero 1000 1\n", 0).is_err());
}

//! What:
//!     Unit controls for taking mail addresses out of a passage.
//! Why:
//!     A missed address goes to Voyage,
//!     and a look-alike taken out would hide a version or a unit name from the comparison.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // addresses.test.ts
//! ```

/// Import the function under test and its stand-in.
/// What:
///     `super::*` brings `without_addresses` and `ADDRESS_STAND_IN` into the test module.
/// Why:
///     The expected texts are built from the same stand-in the function writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ADDRESS_STAND_IN, withoutAddresses } from './addresses.ts';
/// ```
use super::*;

/// What:
///     Checks addresses at the start,
///     inside punctuation,
///     beside a letter of two bytes and at the end of a sentence.
/// Why:
///     The text around an address must stay as it was,
///     and cutting beside `é` must not cut that letter.
#[test]
fn addresses_are_replaced_and_the_text_around_them_stays() {
    assert_eq!(
        without_addresses(
            "first.last+tag@mail.example.org wrote to (someone@example.com), éa_b@example.net é and x@example.com."
        ),
        format!(
            "{ADDRESS_STAND_IN} wrote to ({ADDRESS_STAND_IN}), é{ADDRESS_STAND_IN} é and {ADDRESS_STAND_IN}."
        )
    );
}

/// What:
///     Checks texts with an `@` that is no address.
/// Why:
///     Versions,
///     unit names,
///     scopes and handles say what a sentence is about.
#[test]
fn versions_unit_names_and_scopes_stay() {
    for text in [
        "typescript@7.0.2 and pkg@1.0.0-beta",
        "user@1000.service and getty@tty1.service",
        "@monochromatic-dev/logger-core",
        "a lone @ and a trailing name@",
        "actions/checkout@main",
        "nobody@.com",
        "",
    ] {
        assert_eq!(without_addresses(text), text);
    }
}

/// What:
///     Checks two addresses that touch and one that follows a look-alike.
/// Why:
///     The search goes on after each `@`,
///     whichever way the one before it was decided.
#[test]
fn every_at_sign_is_looked_at() {
    assert_eq!(
        without_addresses("a@example.com,b@example.com pkg@1.2.3 c@example.com"),
        format!("{ADDRESS_STAND_IN},{ADDRESS_STAND_IN} pkg@1.2.3 {ADDRESS_STAND_IN}")
    );
}

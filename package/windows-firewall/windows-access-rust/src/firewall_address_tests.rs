//! Controls for canonical Windows Firewall remote address text.

/// What:
///     `use super::*;` pulls every name of `firewall_address.rs` into this test module,
///     including the function `canonical_address` and any private helper.
/// Why:
///     The controls below feed the measured Windows address forms to that one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as firewallAddress from './firewall_address.ts';
/// ```
use super::*;

/// The measured Windows address forms all read back as the canonical form written.
#[test]
fn measured_windows_address_forms_are_canonical() {
    // What:     `assert_eq!(a, b)` is a macro that panics and prints both values when they differ;
    //           each `"..."` literal is a borrowed `&str` passed to `canonical_address`.
    // Why:      Every address spelling Windows was measured to write must read back as the one form it writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(canonicalAddress('1.2.3.4'), '1.2.3.4');
    // ```
    assert_eq!(canonical_address("1.2.3.4"), "1.2.3.4");
    assert_eq!(canonical_address("1.2.3.4/255.255.255.255"), "1.2.3.4");
    assert_eq!(canonical_address("10.0.0.0/8"), "10.0.0.0/8");
    assert_eq!(canonical_address("10.0.0.0/255.0.0.0"), "10.0.0.0/8");
    assert_eq!(canonical_address("2001:db8::1"), "2001:db8::1");
    assert_eq!(canonical_address("2001:db8::1-2001:db8::1"), "2001:db8::1");
    assert_eq!(canonical_address("2001:DB8:0:0:0:0:0:2"), "2001:db8::2");
    assert_eq!(canonical_address("2001:db8::2-2001:db8::2"), "2001:db8::2");
    assert_eq!(canonical_address("LocalSubnet"), "LocalSubnet");
    assert_eq!(canonical_address("localsubnet"), "LocalSubnet");
    assert_eq!(canonical_address("1.2.3.4-1.2.3.9"), "1.2.3.4-1.2.3.9");
}

/// An unrecognised address token stays trimmed text.
#[test]
fn unknown_tokens_stay_trimmed() {
    // `.trim()` inside `canonical_address` drops the outer spaces;
    // the empty token becomes `*`, Windows' spelling for no address limit.
    assert_eq!(canonical_address("  example  "), "example");
    assert_eq!(canonical_address("*"), "*");
    assert_eq!(canonical_address(""), "*");
}

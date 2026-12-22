//! Controls for canonical Windows Firewall remote address text.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// The measured Windows address forms all read back as the canonical form written.
#[test]
fn measured_windows_address_forms_are_canonical() {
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
    assert_eq!(canonical_address("  example  "), "example");
    assert_eq!(canonical_address("*"), "*");
    assert_eq!(canonical_address(""), "*");
}

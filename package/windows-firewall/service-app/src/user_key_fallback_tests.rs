//! Controls for unique fallback user keys.

/// Everything in the file under test.
use super::*;

/// Two unidentified connections get different keys that look nothing like a user SID.
#[test]
fn unknown_user_keys_are_unique() {
    let first: String = unknown_user_key(1);
    let second: String = unknown_user_key(2);
    assert_ne!(first, second);
    assert!(first.starts_with("anonymous-"));
    assert_ne!(first, "unknown");
}

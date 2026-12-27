//! Unit tests for the AT Driver random identifiers.

/// The production helpers under test.
use super::*;

/// Secrets are long hexadecimal strings and sessions are UUID v4 strings.
#[test]
fn secrets_and_sessions_have_the_expected_shape() {
    let secret = random_secret().expect("generate a secret");
    assert_eq!(secret.len(), 32);
    assert!(secret.bytes().all(|byte| return byte.is_ascii_hexdigit()));
    let first = random_session_id().expect("generate a session id");
    let second = random_session_id().expect("generate a second session id");
    assert_ne!(first, second);
    assert_eq!(first.len(), 36);
    assert_eq!(first.as_bytes()[14], b'4');
    assert!(matches!(first.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
    assert!(
        first
            .bytes()
            .all(|byte| return byte.is_ascii_hexdigit() || byte == b'-')
    );
}

/// Constant-time comparison accepts only equal secrets.
#[test]
fn constant_time_comparison_matches_equality() {
    assert!(constant_time_equal("abc", "abc"));
    assert!(!constant_time_equal("abc", "abd"));
    assert!(!constant_time_equal("abc", "ab"));
}

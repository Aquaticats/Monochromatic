//! Tests of `bus_errors.rs`.
//! The errors a private bus produces are asserted in `poster_tests.rs`.

use super::*;

#[test]
fn a_denied_call_is_a_refusal_and_a_missing_socket_is_no_service() {
    let denied = zbus::Error::FDO(Box::new(fdo::Error::AccessDenied("denied".to_string())));
    assert!(matches!(explain(denied), NotificationError::Refused(_)));
    let gone = zbus::Error::from(std::io::Error::new(ErrorKind::NotFound, "no socket"));
    assert!(matches!(explain(gone), NotificationError::NoService(_)));
}

#[test]
fn anything_else_keeps_the_words() {
    let other = explain(zbus::Error::Failure("boom".to_string()));
    assert_eq!(other, NotificationError::Other("boom".to_string()));
}

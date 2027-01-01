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

/// The error is the one a real connect to a socket that is not there gives,
/// which zbus names apart from an I/O error of a connection already open.
#[test]
fn a_bus_that_cannot_be_reached_is_no_service() {
    let failed = crate::linux::dbus_step_bound::connect(
        zbus::connection::Builder::address("unix:path=/nonexistent/notification-test-bus"),
        crate::linux::dbus_step_bound::DBUS_STEP_BOUND,
    )
    .expect_err("nobody listens there");
    assert!(matches!(explain(failed), NotificationError::NoService(_)));
}

#[test]
fn anything_else_keeps_the_words() {
    let other = explain(zbus::Error::Failure("boom".to_string()));
    assert_eq!(other, NotificationError::Other("boom".to_string()));
}

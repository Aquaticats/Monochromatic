//! Controls for the one error value this crate returns on failure.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// What:
///     `std::io::Error::from_raw_os_error` builds the operating-system error value the test hands in.
/// Why:
///     The test compares the message kept by `AccessError::io` with the message the system gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new Error("...")` with a message of the test's choice.
/// ```
use std::io::Error;

/// An error built by this crate shows its operation and message.
#[test]
fn new_error_shows_operation_and_message() {
    let error: AccessError = AccessError::new("INetFwRules::Add", "Access is denied.".to_string());
    assert_eq!(error.operation(), "INetFwRules::Add");
    assert_eq!(error.message(), "Access is denied.");
    assert_eq!(error.code(), None);
    assert_eq!(error.to_string(), "INetFwRules::Add: Access is denied.");
}

/// An error with a numeric code keeps it and prints it in hexadecimal.
#[test]
fn coded_error_keeps_and_prints_the_code() {
    let code: i32 = -2147024891;
    let error: AccessError =
        AccessError::with_code("CoCreateInstance", code, "Access is denied.".to_string());
    assert_eq!(error.code(), Some(code));
    assert_eq!(error.message(), "Access is denied.");
    assert_eq!(
        error.to_string(),
        "CoCreateInstance: Access is denied. (code 0x80070005)"
    );
}

/// An I/O error keeps the message the operating system gave Rust.
#[test]
fn io_error_keeps_the_system_message() {
    let source: Error = Error::from_raw_os_error(2);
    let expected: String = source.to_string();
    let error: AccessError = AccessError::io("reading a folder", &source);
    assert_eq!(error.operation(), "reading a folder");
    assert_eq!(error.message(), expected);
    assert!(error.to_string().contains(&expected));
}

//! Controls for the one error value this crate returns on failure.

/// What:
///     `use super::*;` pulls `AccessError` and its constructors out of `error.rs` into this test module,
///     its private helpers included.
/// Why:
///     The controls below build each error kind this crate offers and print it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as error from './error.ts';
/// ```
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
    // What:     `.to_string()` copies the borrowed literal into an owned `String`,
    //           because `AccessError::new` keeps its message after the call returns.
    // Why:      The literal's content is the message Windows wrote in the real failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = new AccessError('INetFwRules::Add', 'Access is denied.');
    // ```
    let error: AccessError = AccessError::new("INetFwRules::Add", "Access is denied.".to_string());
    assert_eq!(error.operation(), "INetFwRules::Add");
    assert_eq!(error.message(), "Access is denied.");
    // `None` is the absent `Option` variant; this error has no numeric code.
    assert_eq!(error.code(), None);
    assert_eq!(error.to_string(), "INetFwRules::Add: Access is denied.");
}

/// An error with a numeric code keeps it and prints it in hexadecimal.
#[test]
fn coded_error_keeps_and_prints_the_code() {
    // `-2147024891` is `0x80070005` as a signed 32-bit number, the HRESULT for "access denied".
    let code: i32 = -2147024891;
    let error: AccessError =
        AccessError::with_code("CoCreateInstance", code, "Access is denied.".to_string());
    // `Some(code)` wraps the present value in `Option`, matching the `Option<i32>` accessor.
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
    // `Error::from_raw_os_error(2)` builds the operating system's "file not found" error.
    let source: Error = Error::from_raw_os_error(2);
    // `.to_string()` renders the system's own message as owned text.
    let expected: String = source.to_string();
    // `&source` lends the error to `AccessError::io` without giving it up for the asserts below.
    let error: AccessError = AccessError::io("reading a folder", &source);
    assert_eq!(error.operation(), "reading a folder");
    assert_eq!(error.message(), expected);
    // `.contains(&expected)` checks the printed error holds the system message,
    // with `&expected` lending it as a string slice.
    assert!(error.to_string().contains(&expected));
}

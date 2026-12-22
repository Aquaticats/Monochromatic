//! What:
//!  Unit controls for the typed claim identity errors.
//! Why:
//!  Error names,
//!  codes and messages are compared against captured TypeScript outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(error.name).toBe('CargoMutantsToolingError');
//! ```

/// Import the error types and helpers under test.
use super::{
    CargoMutantsToolingError,
    ClaimIdentityError,
    SystemError,
    io_error_code,
};
/// Import formatting support for io errors.
use std::io;

/// Tooling failures keep the TypeScript class name and exact sentence.
#[test]
fn tooling_error_renders_name_and_sentences() {
    let missing: ClaimIdentityError =
        ClaimIdentityError::tooling(CargoMutantsToolingError::MissingClosingParenthesis);
    assert_eq!(missing.name(), "CargoMutantsToolingError");
    assert_eq!(missing.code(), "");
    assert_eq!(
        missing.to_string(),
        "A Linux process record has no closing parenthesis after the command name, so its start time cannot be read."
    );
    assert_eq!(
        missing.js_string(),
        "CargoMutantsToolingError: A Linux process record has no closing parenthesis after the command name, so its start time cannot be read."
    );
    let wrapped: ClaimIdentityError =
        ClaimIdentityError::tooling(CargoMutantsToolingError::ProcessStatUnreadable {
            pid: 123,
            path: String::from("/fake/stat"),
            cause: String::from("Error: denied"),
        });
    assert_eq!(
        wrapped.to_string(),
        "Whether process 123 runs cannot be decided: /fake/stat cannot be read (Error: denied)."
    );
}

/// System failures carry names and codes and map Linux errors.
#[test]
fn system_error_reads_codes_and_renders_javascript_string() {
    let denied: SystemError = SystemError::new("EACCES", "denied");
    let error: ClaimIdentityError = ClaimIdentityError::system(denied.clone());
    assert_eq!(error.name(), "Error");
    assert_eq!(error.code(), "EACCES");
    assert!(error.is_missing() == false);
    assert!(error.is_process_gone() == false);
    assert_eq!(error.js_string(), "Error: denied");
    assert_eq!(error.to_string(), "denied");
    let missing: ClaimIdentityError =
        ClaimIdentityError::system(SystemError::new("ENOENT", "missing"));
    assert!(missing.is_missing());
    assert!(missing.is_process_gone());
    let gone: ClaimIdentityError = ClaimIdentityError::system(SystemError::new("ESRCH", "gone"));
    assert!(gone.is_missing() == false);
    assert!(gone.is_process_gone());
    let io_missing: io::Error = io::Error::from_raw_os_error(2);
    assert_eq!(io_error_code(&io_missing), "ENOENT");
    let converted: SystemError = SystemError::from_io(&io_missing);
    assert_eq!(converted.code, "ENOENT");
    let unknown: io::Error = io::Error::from_raw_os_error(95);
    assert_eq!(io_error_code(&unknown), "");
}

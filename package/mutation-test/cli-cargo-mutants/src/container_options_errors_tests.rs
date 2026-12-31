//! What:
//!  Unit controls for the typed tooling error variants.
//! Why:
//!  Every diagnostic sentence and the class name are part of the captured contract.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(error.name).toBe('CargoMutantsToolingError');
//! ```

/// Import the parent error enum.
use super::CargoMutantsToolingError;

/// Every variant renders its exact TypeScript sentence and class name.
#[test]
fn renders_exact_messages_for_every_variant() {
    let cases: [(CargoMutantsToolingError, &str); 5] = [
        (
            CargoMutantsToolingError::NotMemorySize {
                size: "x".to_string(),
            },
            "x is not a memory size: a whole number of bytes with an optional unit b, k, m or g.",
        ),
        (
            CargoMutantsToolingError::MemoryOption {
                got: "0".to_string(),
            },
            "--memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got 0.",
        ),
        (
            CargoMutantsToolingError::CpusOption {
                got: "0".to_string(),
            },
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got 0.",
        ),
        (
            CargoMutantsToolingError::PidsLimitOption {
                got: "0".to_string(),
            },
            "--pids-limit must be a whole number of processes from 1 (for example 128), got 0.",
        ),
        (
            CargoMutantsToolingError::PidsLimitNotAccepted,
            "--pids-limit is not accepted by this task: its container has no process cap.",
        ),
    ];
    for (error, expected_message) in cases {
        assert_eq!(error.name(), "CargoMutantsToolingError");
        assert_eq!(error.message(), expected_message);
        assert_eq!(error.to_string(), expected_message);
        let std_error: &dyn std::error::Error = &error;
        assert_eq!(std_error.to_string(), expected_message);
    }
}

//! What:
//!  Refusal types the gate argument helpers return.
//! Why:
//!  `native-gate-error.ts` names the gate capsule refusals,
//!  while the test filter and Clippy helper throw `NativeVerificationError`;
//!  callers compare the class name and the sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeGateError } from './native-gate-error.ts';
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! ```

/// Re-export the shared gate refusal type already captured for the verdict command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeGateError extends Error {}
/// ```
pub use crate::gate_verdict_error::NativeGateError;

crate::message_only_error!(
    /// A refusal a person can act on from the gate test filter or Clippy helpers.
    ///
    /// Why:
    ///  The gate test filter and Clippy helpers report their refusals with this class,
    ///  and fixtures compare the class name and sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class NativeVerificationError extends Error {
    ///   override name = 'NativeVerificationError';
    /// }
    /// ```
    NativeVerificationError,
    "NativeVerificationError"
);

/// Sidecar unit controls for the gate refusal types.
#[cfg(test)]
#[path = "gate_arguments_error_tests.rs"]
mod tests;

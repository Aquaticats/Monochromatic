//! What:
//!  The verification refusal type shared by the ported gate checks modules.
//! Why:
//!  `runGateChecks`,
//!  the test base helpers and the download control throw one `NativeVerificationError` class in the TypeScript;
//!  the existing base-image naming module owns a differently shaped enum with the same name,
//!  so this module gives the message-carrying refusal its own type beside the port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! ```

crate::message_only_error!(
    /// A refusal a person can read that is not a gate command refusal.
    ///
    /// What:
    ///  `NativeVerificationError` owns one message string;
    ///  its sibling `NativeGateError` is the separate refusal class gate commands catch.
    /// Why:
    ///  the pair runner and test base catch and print only this message,
    ///  while a gate command refuses with `NativeGateError`.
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

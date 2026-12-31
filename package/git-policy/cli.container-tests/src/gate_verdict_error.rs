//! The one refusal type the gate verdict readers and command answer with.
//!
//! A refusal names the input that was refused and what a person does next.
//! It prints as its own sentence,
//! with no stack trace,
//! because every way these readers refuse is a sentence about the gate rather than a defect in this package.

crate::message_only_error!(
    /// A refusal a person can read and act on,
    /// named as the TypeScript class is.
    ///
    /// What:
    ///     `NativeGateError` holds one message string and implements `Display`.
    ///     Its siblings are the raw I/O and JSON errors this crate does not export;
    ///     this type is the boundary a gate command catches and reports.
    /// Why:
    ///     only this type is printed as a refusal with exit status one,
    ///     so an unexpected defect still reaches the caller instead of reading as a refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class NativeGateError extends Error {
    ///   override name = 'NativeGateError';
    /// }
    /// ```
    NativeGateError,
    "NativeGateError"
);

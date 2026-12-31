//! What:
//!  The one refusal type the service-manager proof commands throw.
//! Why:
//!  The TypeScript proofs throw `NativeVerificationError`,
//!  and their callers and captured reference outcomes name that class and its exact sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! ```

crate::message_only_error!(
    /// What:
    ///  The one refusal type the service-manager proof commands throw,
    ///  under the TypeScript class name `NativeVerificationError`.
    /// Why:
    ///  Every machine command,
    ///  option reader and proof verdict reports failure through this one typed error,
    ///  and callers and captured reference outcomes name that class and its exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class NativeVerificationError extends Error {}
    /// ```
    ServiceManagerProofError,
    "NativeVerificationError"
);

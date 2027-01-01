//! What:
//!  The refusal type the image and context helpers return.
//! Why:
//!  A failed verification command or malformed build input reports a sentence with the
//!  TypeScript class name NativeVerificationError.
//!  Captured from `package/git-policy/cli/bin/native-verification-process.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! ```

crate::message_only_error!(
    /// What:
    ///  The refusal the image and context helpers return for a failed verification command
    ///  or a malformed build input,
    ///  under the TypeScript class name `NativeVerificationError`.
    /// Why:
    ///  Callers compare or print the sentence without carrying a stack.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class NativeVerificationError extends Error {}
    /// ```
    NativeVerificationError,
    "NativeVerificationError"
);

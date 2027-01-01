//! What:
//!  The refusal type the installation helpers return for a person-actionable gate failure.
//! Why:
//!  The captured TypeScript throws `NativeGateError` for a malformed release,
//!  a missing environment folder,
//!  unreadable lock JSON and an unreadable file,
//!  and its name lets a caller tell those refusals from unrelated failures.
//!  Captured from `package/git-policy/cli/bin/native-gate-error.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeGateError } from './native-gate-error.ts';
//! ```

crate::message_only_error!(
    /// What:
    ///  A refusal the installation helpers return for a person-actionable gate failure,
    ///  under the stable class name `NativeGateError`.
    /// Why:
    ///  The captured TypeScript throws `NativeGateError` for a malformed release,
    ///  a missing environment folder,
    ///  unreadable lock JSON and an unreadable file,
    ///  and its name lets a caller tell those refusals from unrelated failures.
    ///  Captured from `package/git-policy/cli/bin/native-gate-error.ts`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class NativeGateError extends Error {
    ///   override name = 'NativeGateError';
    /// }
    /// ```
    InstallationGateError,
    "NativeGateError"
);

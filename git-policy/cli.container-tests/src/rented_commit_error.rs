//! What:
//!  The one refusal type the rented commit steps throw for an answer a person can act on.
//! Why:
//!  A refusal names the worktree,
//!  the commit or the remote and what a person does next.
//!  The type carries the name `RentedMachineError` so a log reader can tell a rented refusal
//!  apart from an unrelated failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class RentedMachineError extends Error {
//!   override name = 'RentedMachineError';
//! }
//! ```

crate::message_only_error!(
    /// `RentedMachineError` is the refusal a rented commit step returns instead of throwing.
    ///
    /// What:
    ///  Its siblings would be a plain `String` (loses the stable name) or an error enum (no other variants yet).
    /// Why:
    ///  The stable name and the exact message are both part of what the TypeScript error carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class RentedMachineError extends Error {
    ///   override name = 'RentedMachineError';
    /// }
    /// ```
    RentedMachineError,
    "RentedMachineError"
);

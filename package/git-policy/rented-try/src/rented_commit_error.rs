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

/// What:
///  The refusal a rented commit step returns instead of throwing.
/// Why:
///  Its stable name and exact message are what the TypeScript error carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RentedMachineError {
    /// The sentence a person reads.
    message: String,
}

/// What:
///  Constructing and reading the refusal.
/// Why:
///  Every refusal carries the same stable name and the sentence its caller gave.
impl RentedMachineError {
    /// The stable name a log reader matches.
    pub const NAME: &'static str = "RentedMachineError";

    /// Build a refusal from its sentence.
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// The sentence this refusal carries.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// The stable name this refusal answers to.
    pub const fn name(&self) -> &'static str {
        return "RentedMachineError";
    }
}

/// What:
///  Printing the refusal shows its sentence.
/// Why:
///  A log reader or person sees the message without a wrapper.
impl std::fmt::Display for RentedMachineError {
    /// Write the refusal sentence.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  The refusal is an error a caller can propagate.
/// Why:
///  Callers return it as the crate's failure type.
impl std::error::Error for RentedMachineError {}

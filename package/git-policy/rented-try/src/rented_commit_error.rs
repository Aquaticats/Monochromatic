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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RentedMachineError {
    message: String,
}

impl RentedMachineError {
    pub const NAME: &'static str = "RentedMachineError";

    pub fn new(message: impl Into<String>) -> Self {
        return Self { message: message.into() };
    }

    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    pub const fn name(&self) -> &'static str {
        return "RentedMachineError";
    }
}

impl std::fmt::Display for RentedMachineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

impl std::error::Error for RentedMachineError {}

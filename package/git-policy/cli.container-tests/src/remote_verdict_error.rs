//! The refusal type the rented gate evidence,
//! verdict,
//! run and command port return.
//! It keeps the TypeScript error class name beside the exact sentence a person reads.

use std::fmt;

use crate::guest_options_backend_resolution::GuestBackendChoiceError;
use crate::rented_commit_error::RentedMachineError as CommitRefusal;
use crate::rented_options_rented_machine_error::RentedMachineError as OptionRefusal;

/// One refusal of a rented gate call,
/// with its stable class name and sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteVerdictError {
    name: &'static str,
    message: String,
}

impl RemoteVerdictError {
    /// Build a refusal with the stable name `RentedMachineError`.
    pub fn rented_machine(message: impl Into<String>) -> Self {
        return Self {
            name: "RentedMachineError",
            message: message.into(),
        };
    }

    /// Build a refusal with the stable name `NativeVerificationError`.
    pub fn verification(message: impl Into<String>) -> Self {
        return Self {
            name: "NativeVerificationError",
            message: message.into(),
        };
    }

    /// Build a refusal with the stable name `Error`.
    pub fn plain(message: impl Into<String>) -> Self {
        return Self {
            name: "Error",
            message: message.into(),
        };
    }

    /// Build the refusal of one shared helper this port cannot call yet.
    pub fn missing_integration(operation: &str) -> Self {
        return Self::rented_machine(format!(
            "the Rust shared helper for {operation} is not available in this crate yet, so this call refuses instead of pretending to have reached a machine"
        ));
    }

    /// Answer the stable class name fixtures record.
    pub fn name(&self) -> &'static str {
        return self.name;
    }

    /// Borrow the refusal sentence.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

impl fmt::Display for RemoteVerdictError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(formatter, "{}: {}", self.name, self.message);
    }
}

impl std::error::Error for RemoteVerdictError {}

impl From<OptionRefusal> for RemoteVerdictError {
    fn from(error: OptionRefusal) -> Self {
        return Self::rented_machine(error.message());
    }
}

impl From<CommitRefusal> for RemoteVerdictError {
    fn from(error: CommitRefusal) -> Self {
        return Self::rented_machine(error.message());
    }
}

impl From<GuestBackendChoiceError> for RemoteVerdictError {
    fn from(error: GuestBackendChoiceError) -> Self {
        return Self::plain(error.message());
    }
}

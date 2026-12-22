//! Error types shared by the rented machine controls.

use crate::guest_options_backend_resolution::GuestBackendChoiceError;
use std::fmt;

/// The stable refusal type used by options,
/// listing,
/// create and destroy paths.
pub use crate::rented_options_rented_machine_error::RentedMachineError;

/// The stable refusal type used by guest recipe step failures.
pub use crate::guest_options_error::GuestDriverError;

/// Why one rented-machine call could not finish.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemoteMachineFailure {
    Refusal(RentedMachineError),
    GuestDriver(GuestDriverError),
    BackendChoice(GuestBackendChoiceError),
    Plain(String),
}

impl RemoteMachineFailure {
    /// The JavaScript class name this failure corresponds to.
    pub fn name(&self) -> &'static str {
        return match self {
            RemoteMachineFailure::Refusal(_) => "RentedMachineError",
            RemoteMachineFailure::GuestDriver(_) => "GuestDriverError",
            RemoteMachineFailure::BackendChoice(_) => "Error",
            RemoteMachineFailure::Plain(_) => "Error",
        };
    }

    /// The refusal sentence.
    pub fn message(&self) -> &str {
        return match self {
            RemoteMachineFailure::Refusal(error) => error.message(),
            RemoteMachineFailure::GuestDriver(error) => error.message(),
            RemoteMachineFailure::BackendChoice(error) => error.message(),
            RemoteMachineFailure::Plain(message) => message.as_str(),
        };
    }
}

impl fmt::Display for RemoteMachineFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

impl std::error::Error for RemoteMachineFailure {}

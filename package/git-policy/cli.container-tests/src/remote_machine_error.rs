//! Error types shared by the rented machine controls.

/// Import the backend choice refusal that resolving the run's backend word answers.
use crate::guest_options_backend_resolution::GuestBackendChoiceError;
/// Import the formatting module:
/// the `Display` impl below writes the failure's sentence through a `Formatter`.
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
    /// A rented machine refusal from a listing,
    /// create or destroy command.
    Refusal(
        /// The rented machine refusal whose message and class name the failure passes through.
        RentedMachineError,
    ),
    /// A guest driver refusal from a recipe or guest script step.
    GuestDriver(
        /// The guest driver refusal whose message and class name the failure passes through.
        GuestDriverError,
    ),
    /// A refusal from resolving the run's backend word.
    BackendChoice(
        /// The backend choice refusal from resolving the run's backend word.
        GuestBackendChoiceError,
    ),
    /// A plain refusal sentence with no class of its own.
    Plain(
        /// A plain refusal sentence carrying no separate class.
        String,
    ),
}

/// Answers the JavaScript class name and refusal sentence for whichever refusal kind this failure wraps.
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

/// Prints the failure's refusal sentence.
impl fmt::Display for RemoteMachineFailure {
    /// Writes the failure's refusal sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// Marks the failure as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for RemoteMachineFailure {}

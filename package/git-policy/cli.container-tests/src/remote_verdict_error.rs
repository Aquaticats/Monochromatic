//! The refusal type the rented gate evidence,
//! verdict,
//! run and command port return.
//! It keeps the TypeScript error class name beside the exact sentence a person reads.

/// Import the formatting module:
/// the `Display` impl below writes the refusal's class name and sentence through a `Formatter`.
use std::fmt;

/// Import the backend choice refusal that a failed backend resolution answers with.
use crate::guest_options_backend_resolution::GuestBackendChoiceError;
/// Import the commit fetcher's rented machine refusal under a local name,
/// since the options crate has one of the same name.
use git_policy_rented_try::rented_commit_error::RentedMachineError as CommitRefusal;
/// Import the options crate's rented machine refusal under a local name so both convert into this refusal.
use crate::rented_options_rented_machine_error::RentedMachineError as OptionRefusal;

/// One refusal of a rented gate call,
/// with its stable class name and sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteVerdictError {
    /// The JavaScript-style class name fixtures record beside the sentence.
    name: &'static str,
    /// The sentence a person reads about the refusal.
    message: String,
}

/// Builds one refusal of each class and reads back its class name and sentence.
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

/// Prints the class name and sentence as one line.
impl fmt::Display for RemoteVerdictError {
    /// What:
    ///  `fn fmt` writes the class name,
    ///  a colon and the sentence into the formatter.
    /// Why:
    ///  callers formatting the refusal see both the class and the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(`${error.name}: ${error.message}`);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}: {}", self.name, self.message);
    }
}

/// Marks the refusal as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for RemoteVerdictError {}

/// Converts the options crate's rented machine refusal into this refusal,
/// keeping its sentence.
impl From<OptionRefusal> for RemoteVerdictError {
    /// What:
    ///  `fn from` keeps the rented machine class name and copies the refusal's sentence.
    /// Why:
    ///  `?` turns an options refusal into the gate's own refusal without a manual match at each call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RentedMachineError(error.message);
    /// ```
    fn from(error: OptionRefusal) -> Self {
        return Self::rented_machine(error.message());
    }
}

/// Converts the commit fetcher's rented machine refusal into this refusal,
/// keeping its sentence.
impl From<CommitRefusal> for RemoteVerdictError {
    /// What:
    ///  `fn from` keeps the rented machine class name and copies the commit fetcher's sentence.
    /// Why:
    ///  a failed commit fetch becomes the gate's own refusal without a manual match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RentedMachineError(error.message);
    /// ```
    fn from(error: CommitRefusal) -> Self {
        return Self::rented_machine(error.message());
    }
}

/// Converts a backend choice refusal into the plain refusal this gate answers with.
impl From<GuestBackendChoiceError> for RemoteVerdictError {
    /// What:
    ///  `fn from` copies the backend choice refusal's sentence into a plain refusal.
    /// Why:
    ///  the backend choice refusal has no separate class in the captured verdict,
    ///  so its class is `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(error.message);
    /// ```
    fn from(error: GuestBackendChoiceError) -> Self {
        return Self::plain(error.message());
    }
}

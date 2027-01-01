//! What:
//!  The failure value shared by the campaign runner,
//!  container pass and signal modules.
//! Why:
//!  Tooling refusals,
//!  filesystem failures and program-start failures keep their TypeScript error names,
//!  Node codes and exact messages for the captured runtime corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // CargoMutantsToolingError | Error
//! ```

/// Import formatting so the failure prints its message.
use std::fmt;

/// Import the existing local campaign file failure with its name,
/// code and message.
use crate::campaign_files_errors::CampaignFilesError;
/// Import the existing campaign record failure with its name,
/// code and message.
use crate::campaign_record_error::CampaignRecordError;
/// Import the program failure carrier and its name and message readers.
use crate::mutation_units_failure::MutationUnitsError;

/// What:
///  `CampaignRuntimeError` is one failure of a campaign runtime operation.
///  Its variants keep the exact names and messages the TypeScript runner exposes:
///  `Tooling` corresponds to `CargoMutantsToolingError`,
///  `Unexpected` to a plain `Error`,
///  and the wrapper variants keep earlier modules' failures unchanged.
/// Why:
///  Fixtures compare the error name,
///  Node code and message byte for byte on every rejection path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignRuntimeError = CargoMutantsToolingError | Error | CampaignFilesError | CampaignRecordError;
/// ```
#[derive(Debug)]
pub enum CampaignRuntimeError {
    /// What:
    ///  `Tooling(String)` carries one exact `CargoMutantsToolingError` sentence.
    /// Why:
    ///  The runtime refuses malformed IDs,
    ///  wrong commands,
    ///  missing proofs and missed campaigns with these sentences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message)
    /// ```
    Tooling(
        /// What:
        ///  The exact refusal sentence.
        /// Why:
        ///  Captured diagnostics compare this text byte for byte.
        String,
    ),
    /// What:
    ///  `Unexpected { name, message }` carries a plain error class and message.
    /// Why:
    ///  A hook or host failure can propagate without becoming a tooling refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    Unexpected {
        /// The JavaScript error class name,
        /// such as `Error`.
        name: String,
        /// The exact error message.
        message: String,
    },
    /// What:
    ///  `Files(CampaignFilesError)` keeps a campaign file or lock failure unchanged.
    /// Why:
    ///  Claim and Node filesystem codes must survive the runtime wrapper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error
    /// ```
    Files(
        /// What:
        ///  The wrapped campaign file failure.
        /// Why:
        ///  Its class name,
        ///  code and message stay available.
        CampaignFilesError,
    ),
    /// What:
    ///  `Record(CampaignRecordError)` keeps a record or filesystem failure unchanged.
    /// Why:
    ///  Record identity,
    ///  report composition and OS errors keep their names and codes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error
    /// ```
    Record(
        /// What:
        ///  The wrapped record failure.
        /// Why:
        ///  Its class name,
        ///  code and message stay available.
        CampaignRecordError,
    ),
    /// What:
    ///  `Program(MutationUnitsError)` keeps a Podman or program runner failure unchanged.
    /// Why:
    ///  A start failure and a Podman nonzero refusal keep their distinct names and messages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error
    /// ```
    Program(
        /// What:
        ///  The wrapped program failure.
        /// Why:
        ///  Its tooling or unexpected variant stays intact.
        MutationUnitsError,
    ),
}

/// What:
///  Construction and JavaScript error field readers for `CampaignRuntimeError`.
/// Why:
///  Tests and callers classify failures without parsing display text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.code; error.message;
/// ```
impl CampaignRuntimeError {
    /// What:
    ///  `tooling(message)` builds a `CargoMutantsToolingError` refusal.
    /// Why:
    ///  Runtime guards share one constructor for their exact sentences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message)
    /// ```
    pub fn tooling(message: impl Into<String>) -> Self {
        // What: Wrap the owned message in the tooling variant.
        // Why:  Every refusal must outlive the call that built it.
        return Self::Tooling(message.into());
    }

    /// What:
    ///  `unexpected(name, message)` builds a plain error failure.
    /// Why:
    ///  A hook error or host failure keeps its class name and sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    pub fn unexpected(
        name: &str,
        message: impl Into<String>,
    ) -> Self {
        // What: Convert the borrowed name and message into owned values.
        // Why:  The failure outlives the call that produced it.
        let owned_name: String = String::from(name);
        let owned_message: String = message.into();
        return Self::Unexpected {
            name: owned_name,
            message: owned_message,
        };
    }

    /// What:
    ///  `name(&self)` returns the JavaScript error class name.
    /// Why:
    ///  Captured rejection paths compare the name beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &str {
        // What: Match each branch and read its recorded class name.
        // Why:  Tooling always names CargoMutantsToolingError while wrappers defer to their source.
        return match self {
            Self::Tooling(_message) => "CargoMutantsToolingError",
            Self::Unexpected {
                name,
                ..
            } => name.as_str(),
            Self::Files(error) => error.name(),
            Self::Record(error) => error.name(),
            Self::Program(error) => error.name(),
        };
    }

    /// What:
    ///  `code(&self)` returns the Node error code when one applies.
    /// Why:
    ///  Missing paths and spawn failures are compared by their code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code
    /// ```
    pub fn code(&self) -> Option<&str> {
        // What: Match each branch and borrow an optional Node code.
        // Why:  Tooling and plain errors carry none while wrapped failures may.
        return match self {
            Self::Tooling(_)
            | Self::Unexpected {
                ..
            } => None,
            Self::Files(error) => error.code(),
            Self::Record(error) => error.code(),
            Self::Program(_error) => None,
        };
    }

    /// What:
    ///  `message(&self)` returns the exact diagnostic sentence.
    /// Why:
    ///  Fixtures compare the message apart from the error class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> String {
        // What: Match each branch and render its message.
        // Why:  A wrapped record failure may store a message string rather than an accessor.
        return match self {
            Self::Tooling(message) => message.clone(),
            Self::Unexpected {
                message,
                ..
            } => message.clone(),
            Self::Files(error) => error.to_string(),
            Self::Record(error) => match error {
                CampaignRecordError::Tooling(message) => message.clone(),
                CampaignRecordError::JsonSyntax(message) => message.clone(),
                CampaignRecordError::Io(io_error) => io_error.to_string(),
            },
            Self::Program(error) => String::from(error.message()),
        };
    }

    /// What:
    ///  `js_string(&self)` renders JavaScript `String(error)` for diagnostic embedding.
    /// Why:
    ///  The signal stop catch line embeds `String(error)` with the error class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error)
    /// ```
    pub fn js_string(&self) -> String {
        // What: Render the JavaScript spelling of a tooling refusal and of a failing program.
        // Why:  The stop failure line uses this exact spelling.
        return match self {
            Self::Tooling(message) => format!("CargoMutantsToolingError: {message}"),
            Self::Unexpected {
                name,
                message,
            } => format!("{name}: {message}"),
            Self::Files(error) => format!("{}: {error}", error.name()),
            Self::Record(error) => format!("{}: {error}", error.name()),
            Self::Program(error) => match error {
                MutationUnitsError::Tooling(tooling) => {
                    format!("CargoMutantsToolingError: {}", tooling.message())
                }
                MutationUnitsError::Unexpected {
                    name,
                    message,
                } => format!("{name}: {message}"),
            },
        };
    }
}

/// What:
///  `Display` renders the exact diagnostic message.
/// Why:
///  Rust error printing shows the sentence the TypeScript error carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl fmt::Display for CampaignRuntimeError {
    /// What:
    ///  Writes the failure's message into the formatter.
    /// Why:
    ///  Callers and fixtures print the same sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Format the computed message string.
        // Why:  The message accessor handles every variant consistently.
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  The standard error trait lets callers propagate the failure with `?`.
/// Why:
///  Runtime operations use `Result` and standard error composition.
impl std::error::Error for CampaignRuntimeError {}

/// What:
///  `From<CampaignFilesError>` wraps a campaign file failure unchanged.
/// Why:
///  Attempt preparation and lock refusals propagate with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error
/// ```
impl From<CampaignFilesError> for CampaignRuntimeError {
    /// What:
    ///  Wraps the captured file failure.
    /// Why:
    ///  Its name,
    ///  code and message remain available through the runtime error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: CampaignFilesError) -> Self {
        return Self::Files(error);
    }
}

/// What:
///  `From<CampaignRecordError>` wraps a campaign record failure unchanged.
/// Why:
///  Report composition,
///  identity and filesystem calls propagate with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error
/// ```
impl From<CampaignRecordError> for CampaignRuntimeError {
    /// What:
    ///  Wraps the captured record failure.
    /// Why:
    ///  Its Node code and message stay visible to tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: CampaignRecordError) -> Self {
        return Self::Record(error);
    }
}

/// What:
///  `From<MutationUnitsError>` wraps a Podman or program failure unchanged.
/// Why:
///  `run_podman` failures propagate into runtime operations with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error
/// ```
impl From<MutationUnitsError> for CampaignRuntimeError {
    /// What:
    ///  Wraps the captured program failure.
    /// Why:
    ///  Tooling sentences and unexpected program start errors stay distinct.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: MutationUnitsError) -> Self {
        return Self::Program(error);
    }
}

/// What:
///  `From<std::io::Error>` wraps an operating-system failure as a record I/O error.
/// Why:
///  Filesystem calls in the runtime propagate with `?` while keeping Node codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error
/// ```
impl From<std::io::Error> for CampaignRuntimeError {
    /// What:
    ///  Wraps the operating-system failure in the shared record I/O variant.
    /// Why:
    ///  Its name is Error and its code is the Node code for the error kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: std::io::Error) -> Self {
        return Self::Record(CampaignRecordError::Io(error));
    }
}

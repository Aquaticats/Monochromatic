//! What:
//!  The refusal of the lifted crate names readers.
//! Why:
//!  `liftedLibrariesOf` raises a plain `Error` for an unusable decision list,
//!  and a standing manifest read failure raises the file read error;
//!  both carry a plain `Error` class name and one sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error(problem);
//! ```

/// Import formatting for the refusal display.
use std::fmt;

/// What:
///  One plain refusal of the lifted crate names readers.
/// Why:
///  Callers print the sentence and fixtures compare its normalized bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(message)
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftedCrateNamesError {
    /// The refusal sentence.
    message: String,
}

/// The constructor that builds one refusal from its sentence.
impl LiftedCrateNamesError {
    /// What:
    ///  Build one refusal from its sentence.
    /// Why:
    ///  Every reader reports its own stable sentence in plain `Error` form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message)
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejection outcomes compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name === 'Error'
    /// ```
    pub fn name(&self) -> &'static str {
        return "Error";
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print it and fixtures compare its bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Prints the stored refusal sentence.
impl fmt::Display for LiftedCrateNamesError {
    /// What:
    ///  Write the stored sentence.
    /// Why:
    ///  Display and the captured message are one text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Marks the refusal as a standard error,
/// so callers can propagate it with `?`.
impl std::error::Error for LiftedCrateNamesError {}

//! What:
//!  The one refusal of the source layout readers and the errors a full layout read
//!  can propagate from the planning data,
//!  the libraries file or the manifest.
//! Why:
//!  Callers branch by the TypeScript error class name,
//!  and a layout refusal says which file and shape could not answer.
//!  Captured from `package/git-policy/cli/bin/native-source-layout.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class SourceLayoutError extends PlacementDataError {}
//! ```

/// Import formatting for the refusal display.
use std::fmt;
/// Import the planning data refusal that a full layout read can propagate.
use crate::source_placement::PlacementDataError;

/// What:
///  A layout answer the planning data,
///  libraries file or manifest could not give.
/// Why:
///  No retry of a later step mends a wrong shape,
///  so callers print one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceLayoutError extends PlacementDataError {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLayoutError {
    // The refusal sentence.
    message: String,
}

impl SourceLayoutError {
    /// What:
    ///  Build a layout refusal from its sentence.
    /// Why:
    ///  Every reader reports the same class with its own exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SourceLayoutError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured outcomes compare the class name as well as the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name === 'SourceLayoutError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "SourceLayoutError";
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print it and fixtures compare its bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

impl fmt::Display for SourceLayoutError {
    /// What:
    ///  Write the stored sentence.
    /// Why:
    ///  Display and the captured message are one text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

impl std::error::Error for SourceLayoutError {}

/// What:
///  The failure a full `readSourceLayout` call can report.
/// Why:
///  Each underlying module has its own class name,
///  and the caller must see `PlacementDataError`,
///  `SourceLayoutError` or the raw manifest error as TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw placementDataError | sourceLayoutError | manifestReadError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceLayoutReadError {
    /// The planning data refused the file or its shape.
    PlacementData(PlacementDataError),
    /// The layout reader refused the data,
    /// libraries file or manifest paths.
    Layout(SourceLayoutError),
    /// The manifest file could not be read.
    ManifestRead {
        // The manifest's path.
        path: String,
        // The operating system's reason.
        reason: String,
    },
}

impl SourceLayoutReadError {
    /// What:
    ///  The TypeScript error class name this failure stands for.
    /// Why:
    ///  Captured outcomes compare error names for rejected inputs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            SourceLayoutReadError::PlacementData(error) => error.name(),
            SourceLayoutReadError::Layout(error) => error.name(),
            SourceLayoutReadError::ManifestRead { .. } => "Error",
        };
    }

    /// What:
    ///  The failure sentence.
    /// Why:
    ///  Callers print one line naming the unreadable input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            SourceLayoutReadError::PlacementData(error) => error.message().to_string(),
            SourceLayoutReadError::Layout(error) => error.message().to_string(),
            SourceLayoutReadError::ManifestRead {
                path,
                reason,
            } => format!("{path}: {reason}"),
        };
    }
}

impl fmt::Display for SourceLayoutReadError {
    /// What:
    ///  Write the failure sentence.
    /// Why:
    ///  One display path serves logs and fixtures.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

impl std::error::Error for SourceLayoutReadError {}

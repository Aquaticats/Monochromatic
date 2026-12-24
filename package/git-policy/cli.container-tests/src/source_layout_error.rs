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

/// Import the planning data refusal that a full layout read can propagate.
use crate::source_placement::PlacementDataError;
/// Import formatting for the refusal display.
use std::fmt;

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
    /// The refusal sentence a layout reader composed,
    /// printed alone as the whole answer and compared byte for byte by fixtures.
    message: String,
}

/// What:
///  `impl SourceLayoutError` holds the refusal's constructor and its two readers.
/// Why:
///  every layout reader reports one class name with its own sentence,
///  and fixtures compare both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceLayoutError { constructor(message: string) {} }
/// ```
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

/// What:
///  `impl fmt::Display for SourceLayoutError` prints the refusal as its stored sentence alone.
/// Why:
///  the printed answer must match the message fixtures compare,
///  with no type name in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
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

/// What:
///  `impl std::error::Error for SourceLayoutError` makes the layout refusal a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the reader's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceLayoutError extends Error {}
/// ```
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
    PlacementData(
        /// The planning data refusal with its own class name and sentence,
        /// passed on unchanged rather than rebuilt as a layout refusal.
        PlacementDataError,
    ),
    /// The layout reader refused the data,
    /// libraries file or manifest paths.
    Layout(
        /// The layout refusal carrying the sentence this module built,
        /// kept typed so its class name survives to the caller.
        SourceLayoutError,
    ),
    /// The manifest file could not be read.
    ManifestRead {
        /// The path of the manifest file the operating system refused to open,
        /// quoted back in the failure sentence.
        path: String,
        /// The operating system's own reason for the refusal,
        /// kept verbatim so a reader sees what the kernel said.
        reason: String,
    },
}

/// What:
///  `impl SourceLayoutReadError` answers the TypeScript class name and sentence of one full-read failure.
/// Why:
///  the three cases keep three class names,
///  and callers branch on which one they got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceLayoutReadError extends Error {}
/// ```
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
            SourceLayoutReadError::ManifestRead {
                ..
            } => "Error",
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

/// What:
///  `impl fmt::Display for SourceLayoutReadError` prints the failure as its sentence alone.
/// Why:
///  whichever case it holds,
///  the printed text matches the message the captured fixture compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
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

/// What:
///  `impl std::error::Error for SourceLayoutReadError` makes the full-read failure a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed enum.
/// Why:
///  the caller's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceLayoutReadError extends Error {}
/// ```
impl std::error::Error for SourceLayoutReadError {}

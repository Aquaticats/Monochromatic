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

crate::message_only_error!(
    /// What:
    ///  A layout answer the planning data,
    ///  libraries file or manifest could not give,
    ///  under the `SourceLayoutError` class name.
    /// Why:
    ///  No retry of a later step mends a wrong shape,
    ///  so every layout reader reports the same class with its own exact sentence,
    ///  and fixtures compare both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class SourceLayoutError extends PlacementDataError {}
    /// ```
    SourceLayoutError,
    "SourceLayoutError"
);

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

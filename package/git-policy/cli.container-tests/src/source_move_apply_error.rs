//! What:
//!  The one typed failure of the source move apply family.
//! Why:
//!  The TypeScript throws `SourceFolderMoveRefusalError` for authored refusals and
//!  `Error` for operating system or Git command failures,
//!  and the captured fixtures compare both the name and the sentence.
//!  Captured from `native-source-folder-move-types.ts` and the errors its siblings throw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new SourceFolderMoveRefusalError('...');
//! // throw new Error('...');
//! ```

/// Import formatting for the failure sentence.
use std::fmt;

/// What:
///  `SourceMoveApplyError` carries the TypeScript error name and message.
///  Its sibling `std::io::Error` carries only an operating system cause.
/// Why:
///  The caller prints the name and sentence and a refused move catches the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceMoveApplyError = { name: string; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMoveApplyError {
    /// What:
    ///  `name` is `SourceFolderMoveRefusalError` for an authored refusal and `Error` otherwise.
    ///  Its siblings are a bare message and an enum variant.
    /// Why:
    ///  The captured fixtures record the error class name beside its sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    name: &'static str,
    /// What:
    ///  `message` is the owned failure sentence.
    ///  Its sibling is `&str`,
    ///  which cannot outlive the failing call.
    /// Why:
    ///  The failure outlives the stack frame that made it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    message: String,
    /// What:
    ///  `from_io` marks a failure formatted from an operating system error.
    ///  Its sibling a boolean carried inside the message would need parsing.
    /// Why:
    ///  The captured corpus normalizes operating system wording to `<os error>`
    ///  while keeping the authors' own sentences exact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fromIo: boolean;
    /// ```
    from_io: bool,
}

/// The TypeScript name an authored move refusal throws.
pub const SOURCE_FOLDER_MOVE_REFUSAL_ERROR_NAME: &str = "SourceFolderMoveRefusalError";

/// The TypeScript name an ordinary failure throws.
pub const ORDINARY_ERROR_NAME: &str = "Error";

/// What:
///  `impl SourceMoveApplyError` holds the apply failure's two constructors and its readers.
/// Why:
///  a refusal and an operating-system failure report different class names,
///  and every apply step builds one through these constructors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceMoveApplyError extends Error {}
/// ```
impl SourceMoveApplyError {
    /// What:
    ///  `refusal` builds an authored move refusal with its TypeScript class name.
    /// Why:
    ///  Every refusal branch words its sentence and names the same class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SourceFolderMoveRefusalError(message);
    /// ```
    pub fn refusal(message: String) -> Self {
        return Self {
            name: SOURCE_FOLDER_MOVE_REFUSAL_ERROR_NAME,
            message,
            from_io: false,
        };
    }

    /// What:
    ///  `other` builds an ordinary failure such as a failed Git command.
    /// Why:
    ///  Process and operating system failures are `Error` in the captured fixtures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn other(message: String) -> Self {
        return Self {
            name: ORDINARY_ERROR_NAME,
            message,
            from_io: false,
        };
    }

    /// What:
    ///  `from_io` turns an operating system error into an ordinary failure.
    /// Why:
    ///  The captured corpus normalizes operating system wording to `<os error>`
    ///  but keeps the error name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error as Error;
    /// ```
    pub fn from_io(error: std::io::Error) -> Self {
        let mut failure: Self = Self::other(error.to_string());
        failure.from_io = true;
        return failure;
    }

    /// What:
    ///  `is_io` tells whether the failure came from an operating system call.
    /// Why:
    ///  A replay normalizes only those sentences to the captured marker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// /^E[A-Z]+:/.test(message);
    /// ```
    pub fn is_io(&self) -> bool {
        return self.from_io;
    }

    /// What:
    ///  `name` borrows the TypeScript error class name.
    /// Why:
    ///  Fixture outcomes compare the name separately from the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return self.name;
    }

    /// What:
    ///  `message` borrows the failure sentence.
    /// Why:
    ///  Tests and callers compare or print the exact message.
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
///  `impl fmt::Display for SourceMoveApplyError` prints the failure as its stored sentence alone.
/// Why:
///  callers print refusals without reading the field directly,
///  and the printed text matches what fixtures compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for SourceMoveApplyError {
    /// What:
    ///  `fmt` writes the failure sentence for `{}` formatting.
    /// Why:
    ///  Callers print refusals without reading the field directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `impl std::error::Error for SourceMoveApplyError` makes the apply failure a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the apply steps' `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceMoveApplyError extends Error {}
/// ```
impl std::error::Error for SourceMoveApplyError {}

//! What:
//!  The one error the rented gate option reader throws for a refused command line.
//! Why:
//!  Every refusal names the offending word and what to type instead,
//!  and the error keeps its stable JavaScript class name in fixtures and logs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class RentedMachineError extends Error { override name = 'RentedMachineError'; }
//! ```

/// What:
///  `RentedMachineError` holds the refusal sentence a caller prints and its stable class name.
/// Why:
///  Parsing options throws one error type so callers can tell a refusal from an internal failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class RentedMachineError extends Error { override name = 'RentedMachineError'; message: string; }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RentedMachineError {
    /// What:
    ///  `message: String` is the owned refusal sentence without a stack trace.
    /// Why:
    ///  The caller prints it after leaving the parser and the fixture records its exact text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    message: String,
}

/// What:
///  `impl RentedMachineError` holds the error's stable name and its constructor and reader.
/// Why:
///  the option reader and the rented-call decision both raise the same error type,
///  so its name and message are built one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RentedMachineError extends Error { static NAME = 'RentedMachineError'; }
/// ```
impl RentedMachineError {
    /// What:
    ///  `NAME` is the stable class name the TypeScript error declares.
    /// Why:
    ///  Logs and fixtures compare the name as well as the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const NAME = 'RentedMachineError';
    /// ```
    pub const NAME: &'static str = "RentedMachineError";

    /// What:
    ///  `new` constructs the error from any text that becomes a `String`.
    /// Why:
    ///  The option reader builds each refused sentence with formatting and hands ownership here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RentedMachineError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // What: `.into()` converts the borrowed or formatted text into the owned `String` field.
        // Why:  the error may outlive the stack frame that produced the sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new RentedMachineError(String(message));
        // ```
        return Self {
            message: message.into(),
        };
    }

    /// What:
    ///  `message` borrows the refusal sentence for printing or comparison.
    /// Why:
    ///  Tests compare the exact sentence and callers write it to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        // What: `&self.message` borrows the owned `String` as a read-only slice.
        // Why:  the caller needs the text without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return &self.message;
    }

    /// What:
    ///  `name` returns the stable class name of this refusal.
    /// Why:
    ///  The TypeScript tests and logs identify the error by its `name` field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.name;
    /// ```
    pub fn name(&self) -> &'static str {
        // What: `Self::NAME` is a static string literal shared by every value.
        // Why:  no allocation is needed for a constant class name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return RentedMachineError.name;
        // ```
        return Self::NAME;
    }
}

/// What:
///  `impl Display for RentedMachineError` writes only the refusal sentence.
/// Why:
///  `caughtValueText` in TypeScript returns `error.message`,
///  so printing the error matches the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.toString(); // returns error.message for an Error subclass with its own name
/// ```
impl std::fmt::Display for RentedMachineError {
    /// What:
    ///  `fmt` forwards the stored sentence to the formatter.
    /// Why:
    ///  Formatting the error must yield the exact message the fixtures recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What: `formatter.write_str(self.message())` writes the borrowed text without allocating.
        // Why:  formatting already owns the output buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.write(this.message);
        // ```
        return formatter.write_str(self.message());
    }
}

/// What:
///  `impl Error for RentedMachineError` marks the refusal as a standard Rust error.
/// Why:
///  Callers can propagate it with `?` and tests can inspect it as an `Error` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RentedMachineError extends Error {}
/// ```
impl std::error::Error for RentedMachineError {}

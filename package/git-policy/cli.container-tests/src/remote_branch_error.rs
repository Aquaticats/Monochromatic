//! What:
//!  The typed refusal a rented branch step carries,
//!  with its stable class name and exact sentence.
//! Why:
//!  The branch check throws `RentedMachineError` for its own refusals
//!  and injected stand-ins may throw a plain error;
//!  both must stay visible in fixtures and process output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class RentedMachineError extends Error { override name = 'RentedMachineError'; }
//! ```

/// Import the display trait for the refusal sentence.
use std::fmt;

/// What:
///  `RemoteBranchError` owns the error class name and its message.
///  Its siblings would be a bare `String` losing the class name or a Rust enum
///  fixing every possible message shape.
/// Why:
///  Captured TypeScript rejections compare both `name` and `message`,
///  and injected runners may propagate a plain `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchError = { name: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoteBranchError {
    /// What:
    ///  `name` is the error class name,
    ///  normally `RentedMachineError` or `Error`.
    ///  Its sibling `&'static str` cannot carry a future named error.
    /// Why:
    ///  Fixtures record the class name beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    name: String,
    /// What:
    ///  `message` is the owned refusal sentence.
    ///  Its sibling `&str` would borrow from a temporary format buffer.
    /// Why:
    ///  The sentence outlives the function that built it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    message: String,
}

/// Construction and accessors of one branch refusal.
impl RemoteBranchError {
    /// What:
    ///  `new` builds a named refusal from text.
    /// Why:
    ///  Callers produce both typed refusals and rethrown plain errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RemoteBranchError(name, message);
    /// ```
    pub fn new(
        name: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        // What: `into` converts each argument into one owned String.
        // Why:  the refusal owns both fields after the call returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { name, message };
        // ```
        return Self {
            name: name.into(),
            message: message.into(),
        };
    }

    /// What:
    ///  `rented_machine` builds the stable `RentedMachineError` refusal.
    /// Why:
    ///  Every branch refusal names this class as TypeScript does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new RentedMachineError(message);
    /// ```
    pub fn rented_machine(message: impl Into<String>) -> Self {
        // What: `Self::new` receives the fixed class word and the sentence.
        // Why:  one place owns the typed class name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new RemoteBranchError('RentedMachineError', message);
        // ```
        return Self::new(String::from("RentedMachineError"), message);
    }

    /// What:
    ///  `plain` builds a plain `Error` with a caller-given sentence.
    /// Why:
    ///  An injected runner that throws in TypeScript propagates a plain Error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn plain(message: impl Into<String>) -> Self {
        // What: `Self::new` receives the plain class word and the sentence.
        // Why:  the fixture distinguishes a thrown plain Error from a refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new RemoteBranchError('Error', message);
        // ```
        return Self::new(String::from("Error"), message);
    }

    /// What:
    ///  `name` borrows the error class name.
    /// Why:
    ///  The fixture and process output read it without copying.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        // What: `&self.name` borrows the owned class name.
        // Why:  callers read it as a slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.name;
        // ```
        return self.name.as_str();
    }

    /// What:
    ///  `message` borrows the refusal sentence.
    /// Why:
    ///  Tests compare the exact sentence and the binary prints it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        // What: `&self.message` borrows the owned sentence.
        // Why:  callers read it without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return self.message.as_str();
    }
}

/// Render one refusal as its sentence,
/// matching `caughtValueText`.
impl fmt::Display for RemoteBranchError {
    /// What:
    ///  `fmt` writes the stored sentence into the formatter.
    /// Why:
    ///  Formatting uses the same message the fixture records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `write_str` copies the sentence without allocating.
        // Why:  the formatter already owns its output buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return message;
        // ```
        return formatter.write_str(self.message());
    }
}

/// Mark the refusal as a standard error value.
impl std::error::Error for RemoteBranchError {}

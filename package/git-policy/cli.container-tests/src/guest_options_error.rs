//! What:
//!  The one typed error a guest driver's steps return for a refusal a person can act on,
//!  and the rule that wraps a caught value that is not an error.
//! Why:
//!  A refusal names the step that refused,
//!  the command it ran or the answer the guest gave,
//!  and what a person does next.
//!  It carries no stack of this package's own frames,
//!  because every way a guest driver stops is a sentence
//!  about one throwaway guest rather than a defect in this package.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class GuestDriverError extends Error { override name = 'GuestDriverError'; }
//! export function refusalOf({ caught }: { caught: unknown }): Error { ... }
//! ```

/// Import `std::fmt` for the `Display` implementation of the typed error.
/// What:
///     `std::fmt` is Rust's standard formatting module;
/// `Formatter` and `fmt::Result` let the error print the same `name: message` text a
///     JavaScript `Error` prints through `String(error)`.
/// Why:
///     Callers log the error through its `Display` text,
/// so the stable class name travels beside the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String(error) uses Error.prototype.toString: `${name}: ${message}`.
/// ```
use std::fmt;

/// What:
///  One refusal of a guest driver's step,
///  with its stable class name,
///  its message and the text of a wrapped caught value when there was one.
///  The fields are owned `String` values because a refusal can outlive the
///  step that built it (siblings `&str` would borrow from temporary logs);
///  `cause_text` uses `Option<String>` because a caught value is absent for an error that was already an error.
/// Why:
///  A person reads the name and message from a log;
///  `refusal_of` returns an existing error unchanged and wraps a bare caught value with its cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GuestDriverError extends Error {
///   override name = 'GuestDriverError';
///   constructor(message: string, options?: { cause?: unknown }) { super(message, options); }
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestDriverError {
    /// What:
    ///  Stable class name that tells a refusal of a guest driver's step apart from an unrelated error in a log;
    ///  `String` owns the name
    ///  because an existing error can carry another class name (sibling
    ///  `&'static str` cannot hold an arbitrary reported class name).
    /// Why:
    ///  `GuestDriverError: ...` and `Error: ...` must remain distinct in logs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name = 'GuestDriverError';
    /// ```
    name: String,
    /// What:
    ///  The sentence a person acts on;
    ///  `String` owns the message (sibling `&str` would borrow from a caught value that may be dropped).
    /// Why:
    ///  Logs and refusals print this text as the error's message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    message: String,
    /// What:
    ///  The rendered text of the caught value that was wrapped,
    ///  or `None` when the returned error already was an error;
    ///  `Option<String>` is the typed absence of a wrapped cause (sibling `Result` would carry
    ///  no error channel for this optional detail).
    /// Why:
    ///  `refusalOf` preserves the cause of a bare caught value for a reader
    ///  that inspects the refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cause?: unknown;
    /// ```
    cause_text: Option<String>,
}

/// What:
///  What a failed step handed back to the refusal builder.
///  This typed enum covers the two branches of `refusalOf`:
///  an existing error value,
///  or a bare caught value converted to text (sibling structs would allow a missing branch).
/// Why:
///  Rust has no untyped `unknown` caught value;
///  naming the two branches keeps the refusal logic typed while preserving the TypeScript rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CaughtValue = Error | string; // Error.isError decides the branch.
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaughtGuestValue {
    /// What:
    ///  An error that is already a refusal and is returned unchanged.
    ///  `GuestDriverError` is owned because the value moves into the refusal
    ///  result (sibling `&GuestDriverError` would borrow for one call only).
    /// Why:
    ///  The class,
    ///  message and cause of the failing program reach the caller unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (Error.isError(caught)) return caught;
    /// ```
    Error(
        /// The guest driver refusal returned unchanged,
        /// because it already carries the class,
        /// message and cause.
        GuestDriverError,
    ),
    /// What:
    ///  A caught value that was not an error,
    ///  already rendered as text to its string conversion;
    ///  `String` owns that text because the wrapped refusal keeps a copy of the cause (sibling `&str` would borrow).
    /// Why:
    ///  A program that threw a bare string left no stack of its own to keep,
    ///  so the refusal wraps its text and names it as the cause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new GuestDriverError(caughtValueText(caught), { cause: caught });
    /// ```
    NotAnError(
        /// The text the caught non-error value converted to,
        /// kept as the refusal's cause.
        String,
    ),
}

/// What:
///  `GuestDriverError::new` builds the refusal named `GuestDriverError`.
///  The message takes `impl Into<String>` so a literal or owned message both
///  fit without a separate overload (sibling `&str` alone would force callers to allocate before the call).
/// Why:
///  Step commands and reboot checks all throw the same named refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new GuestDriverError('the guest recipe\'s destroy step exited 1');
/// ```
impl GuestDriverError {
    /// What:
    ///  Build a refusal named `GuestDriverError` with no wrapped cause.
    ///  `impl Into<String>` accepts a literal or owned message,
    ///  and the returned `GuestDriverError` owns both text fields (sibling `&str` cannot own the message).
    /// Why:
    ///  Every refusal a guest driver reports starts from one plain sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const error = new GuestDriverError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> GuestDriverError {
        // What: `String::from("GuestDriverError")` allocates the stable class
        // name for a fresh refusal.
        // Why: `GuestDriverError` is the class name a log reader filters on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // error.name = 'GuestDriverError';
        // ```
        let stored_name: String = String::from("GuestDriverError");
        // What: `message.into()` consumes the caller's text into an owned
        // `String` (the `.into()` wrapper conversion).
        // Why: The struct stores the message after the call returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const message: string = input;
        // ```
        let stored_message: String = message.into();
        // What: `None` is the absent `Option` variant for "no wrapped cause".
        // Why: A freshly built refusal was not wrapped around another value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const causeText = undefined;
        // ```
        let stored_cause: Option<String> = None;
        // What: Return the complete record with the `return` keyword and a
        // trailing semicolon; `implicit_return` is denied in this crate.
        // Why: The caller receives the constructed refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { name, message, causeText };
        // ```
        return GuestDriverError {
            name: stored_name,
            message: stored_message,
            cause_text: stored_cause,
        };
    }

    /// What:
    ///  Build a refusal with an explicit class name and no wrapped cause.
    ///  `impl Into<String>` lets an existing error's name and message move in
    ///  without extra allocation (sibling `&str` alone cannot own them).
    /// Why:
    ///  `refusalOf` returns an existing error unchanged,
    ///  and a typed caller
    ///  that already has an error can keep its own class name and message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function namedError(name: string, message: string) { return { name, message }; }
    /// ```
    pub fn with_name(
        name: impl Into<String>,
        message: impl Into<String>,
    ) -> GuestDriverError {
        // What: `name.into()` turns the caller's name text into an owned String.
        // Why: The refusal record keeps the name after this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const storedName = name;
        // ```
        let stored_name: String = name.into();
        // What: `message.into()` turns the caller's message text into an owned String.
        // Why: The refusal record keeps the message after this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const storedMessage = message;
        // ```
        let stored_message: String = message.into();
        // What: `None` stands for no wrapped cause on an existing error.
        // Why: This constructor does not wrap a bare caught value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const causeText = undefined;
        // ```
        let stored_cause: Option<String> = None;
        // What: Return the existing-style error record.
        // Why: The caller keeps its original class name and message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { name: storedName, message: storedMessage, causeText };
        // ```
        return GuestDriverError {
            name: stored_name,
            message: stored_message,
            cause_text: stored_cause,
        };
    }

    /// What:
    ///  The refusal's stable class name;
    ///  `&str` borrows from the stored `String` for the duration of the read (sibling `String` would copy).
    /// Why:
    ///  Tests and logs read whether a refusal is `GuestDriverError` or another existing error's class.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        // What: `&self.name` borrows the stored name field read-only.
        // Why: The caller reads the class name without copying it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.name;
        // ```
        return &self.name;
    }

    /// What:
    ///  The refusal's message;
    ///  `&str` borrows from the stored `String`
    ///  (sibling `String` would copy the whole sentence).
    /// Why:
    ///  Logs and tests read the message a person acts on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        // What: `&self.message` borrows the stored message read-only.
        // Why: The caller reads the sentence without copying it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return &self.message;
    }

    /// What:
    ///  The wrapped caught value's text,
    ///  or `None` when no value was wrapped;
    ///  `Option<&str>` borrows the stored `Option<String>` without copying
    ///  (sibling `Option<String>` would allocate a new copy).
    /// Why:
    ///  A reader distinguishes a wrapped refusal from an existing error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.cause === undefined ? undefined : String(error.cause);
    /// ```
    pub fn cause_text(&self) -> Option<&str> {
        // What: `self.cause_text.as_deref()` borrows the optional text as
        // `Option<&str>` without moving it out of the error (.as_deref wrapper
        // conversion).
        // Why: The error stays whole for a later Display call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.causeText;
        // ```
        return self.cause_text.as_deref();
    }

    /// What:
    ///  Whether this refusal carries the `GuestDriverError` class name;
    ///  `bool` is the answer type (sibling `Result` would need an error).
    /// Why:
    ///  A caller can tell a guest driver refusal from an existing error of
    ///  another class without comparing text at each call site.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error instanceof GuestDriverError;
    /// ```
    pub fn is_guest_driver_error(&self) -> bool {
        // What: `self.name == "GuestDriverError"` compares the stored class
        // name with the stable name; bool is the comparison's result.
        // Why: Existing errors of another class keep their own name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.name === 'GuestDriverError';
        // ```
        return self.name == "GuestDriverError";
    }
}

/// What:
///  Print the refusal the way JavaScript's `String(error)` prints an error:
///  the stable class name,
///  a colon and one space,
///  then the message.
///  `fmt::Formatter` is the output sink (sibling `String` would allocate on
///  every log line) and `fmt::Result` is the formatting outcome.
/// Why:
///  Tests and logs compare or display the same `GuestDriverError: message` text the TypeScript class produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error); // 'GuestDriverError: the guest recipe\'s destroy step exited 1'
/// ```
impl fmt::Display for GuestDriverError {
    /// What:
    ///  Write `name: message` to the formatter;
    ///  `fmt::Formatter<'_>` is the borrowed sink and `fmt::Result` reports a failed write.
    /// Why:
    ///  `write!` uses the standard formatting channel without allocating an intermediate string.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `${this.name}: ${this.message}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `write!` copies the stored name, ": " and message into the
        // formatter and returns its formatting result directly.
        // Why: The text matches JavaScript Error string conversion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.write(`${self.name}: ${self.message}`);
        // ```
        return write!(formatter, "{}: {}", self.name, self.message);
    }
}

/// What:
///  Mark `GuestDriverError` as a standard error value.
///  The empty impl block gives the marker trait (sibling custom traits are
///  not needed for `Box<dyn Error>` and `?` conversion).
/// Why:
///  The runner can return it from `Result` and log it as an `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Every Error instance is an Error already.
/// ```
impl std::error::Error for GuestDriverError {}

/// What:
///  The refusal to use for a caught value:
///  an existing error is returned unchanged,
///  and a non-error text is wrapped in a new `GuestDriverError` carrying its text as the cause.
///  `CaughtGuestValue` is consumed by value
///  because the wrapped or existing error moves into the result (sibling `&CaughtGuestValue` would force cloning).
/// Why:
///  Every failed step uses one rule:
///  keep an error's own class and cause,
///  and give a bare caught string a refusal a person can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalOf({ caught }: { caught: unknown }): Error {
///   if (Error.isError(caught)) return caught;
///   return new GuestDriverError(caughtValueText(caught), { cause: caught });
/// }
/// ```
pub fn refusal_of(caught: CaughtGuestValue) -> GuestDriverError {
    // What: `match caught` selects the existing-error or bare-value branch.
    // Why: Only a non-error caught value is wrapped; an existing error keeps
    // its class, message and cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Error.isError(caught)) return caught;
    // ```
    match caught {
        // What: `CaughtGuestValue::Error(error)` moves the existing error out
        // of the enum variant.
        // Why: It already is the refusal to throw unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return caught;
        // ```
        CaughtGuestValue::Error(error) => return error,
        // What: `CaughtGuestValue::NotAnError(text)` moves the bare caught
        // text into this branch.
        // Why: It must be wrapped in a fresh GuestDriverError with a cause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = caughtValueText(caught);
        // ```
        CaughtGuestValue::NotAnError(text) => {
            // What: `String::from("GuestDriverError")` allocates the stable
            // class name for the wrapped refusal.
            // Why: A wrapped caught value is a guest driver refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = 'GuestDriverError';
            // ```
            let name: String = String::from("GuestDriverError");
            // What: `text.clone()` duplicates the caught text (the `.clone()`
            // ownership copy) so both the message and cause keep a copy.
            // Why: The refusal reports the message and remembers the cause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cause = text;
            // ```
            let cause_copy: String = text.clone();
            // What: `Some(cause_copy)` wraps the cause text in the present
            // Option variant.
            // Why: The wrapped refusal carries a caught cause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const causeText = cause;
            // ```
            let wrapped_cause: Option<String> = Some(cause_copy);
            // What: Return the wrapped `GuestDriverError` record.
            // Why: The caller logs and acts on the refusal sentence and cause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { name, message: text, causeText };
            // ```
            return GuestDriverError {
                name,
                message: text,
                cause_text: wrapped_cause,
            };
        }
    }
}

//! What:
//!     The question read from standard input as one line of JSON.
//! Why:
//!     The service starts one window per refused program and describes that
//!     program, its signer, the connection and the waiting count here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Question = { name: string; path: string; signer?: string | null; connection: Connection; waiting: number };
//! ```

/// Import the serde trait that lets a Rust value be read from JSON text.
/// What:
///     `serde::Deserialize` turns the incoming JSON line into a typed `Question`
///     so missing fields and wrong shapes fail before a window opens.
/// Why:
///     A confusing answer must never be produced from an unreadable question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deserialize } from './json-reader';
/// ```
use serde::Deserialize;

/// Import the serde trait that lets tests write a `Question` back as JSON.
/// What:
///     `serde::Serialize` is the writing half of the same framework; tests use it
///     to build fixture strings from the typed value.
/// Why:
///     Tests compare the parser against JSON with exact field names without
///     spelling the whole line by hand each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serialize } from './json-writer';
/// ```
use serde::Serialize;

/// Import `Display` so the parse error can be printed to standard error.
/// What:
///     `std::fmt::Display` is the standard Rust trait for a user-facing message.
/// Why:
///     The service log can show why a question was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // interface { toString(): string }
/// ```
use std::fmt;

/// Import `Error` so the parse error behaves like every standard Rust error.
/// What:
///     `std::error::Error` is the marker trait that lets `?` and error boxes carry
///     our failure type.
/// Why:
///     Callers can propagate the error without knowing its concrete type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class QuestionError extends Error
/// ```
use std::error::Error;

/// What:
///     `enum Connection` describes either an outgoing attempt to an address and
///     port or a visitor arriving at a local port.
/// Why:
///     The sentence, the scope choices and the answer's scope all depend on this
///     distinction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Connection = { direction: 'outgoing'; port: number; address: string } | { direction: 'incoming'; port: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "direction", rename_all = "kebab-case")]
pub enum Connection {
    /// What:
    ///     `Connection::Outgoing` is a program trying to reach a remote port on one
    ///     address; the JSON tag is `"outgoing"`.
    /// Why:
    ///     It supplies the "was stopped from using the internet." sentence and
    ///     allows both the port and the address scopes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { direction: 'outgoing', port: number, address: string }
    /// ```
    Outgoing {
        /// The remote port number the program tried to reach.
        port: u16,
        /// The remote address text the service observed.
        address: String,
    },
    /// What:
    ///     `Connection::Incoming` is a stranger's attempt to reach a local port; the
    ///     JSON tag is `"incoming"`.
    /// Why:
    ///     It selects the "turned away a visitor on port 25565." sentence and omits
    ///     an address scope the question cannot identify.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { direction: 'incoming', port: number }
    /// ```
    Incoming {
        /// The local port number the visitor tried to reach.
        port: u16,
    },
}

/// What:
///     `struct Question` holds every plain value one pop-up needs from the service.
/// Why:
///     One typed value crosses the process boundary instead of several loose
///     strings that could drift out of order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Question = { name: string; path: string; signer: string | null; connection: Connection; waiting: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// What:
    ///     `name: String` is the short program name the service wants shown in the
    ///     heading, not necessarily the file name.
    /// Why:
    ///     The heading comes from the service, while display cleaning keeps files
    ///     with hostile names from breaking the layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // name: string
    /// ```
    pub name: String,
    /// The full path of the refused program.
    pub path: String,
    /// The signer name, or `None` when Windows found no valid signature.
    pub signer: Option<String>,
    /// The connection that was refused.
    pub connection: Connection,
    /// How many further programs wait behind this one; zero hides the count.
    #[serde(default)]
    pub waiting: u32,
}

/// What:
///     `struct QuestionError` is the failure returned when standard input is not a
///     usable question.
/// Why:
///     The program prints no answer for an unusable question and exits with a
///     distinct status, so the reason must be readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class QuestionError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionError {
    /// What:
    ///     `message: String` is the one-line explanation shown on standard error.
    /// Why:
    ///     A person or the service log needs to know which input rule was broken.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // message: string
    /// ```
    message: String,
}

/// What:
///     `impl QuestionError` gives the error type its constructor and text.
/// Why:
///     Validation sites build one from a static reason without repeating fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace QuestionError { function new(reason: string): QuestionError; }
/// ```
impl QuestionError {
    /// What:
    ///     `fn new(reason: &str) -> QuestionError` copies a short reason into the
    ///     owned error message.
    /// Why:
    ///     The error may outlive the input line it describes, so it owns its text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(reason: string): QuestionError
    /// ```
    fn new(reason: &str) -> QuestionError {
        // What: Copy the borrowed reason into an owned string.
        // Why: The error leaves this function after the input line is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const message = reason;
        // ```
        let message = reason.to_string();
        // What: Construct the error value with its message.
        // Why: Every rejection carries the same explainable shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new QuestionError(message);
        // ```
        return QuestionError {
            message,
        };
    }
}

/// What:
///     `impl fmt::Display for QuestionError` prints the stored reason.
/// Why:
///     `eprintln!` and callers that format errors need the plain sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// QuestionError.prototype.toString = function () { return this.message; };
/// ```
impl fmt::Display for QuestionError {
    /// What:
    ///     `fn fmt` writes the stored message into the formatter.
    /// Why:
    ///     Standard Rust error printing calls this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fmt(f) { f.write(this.message); }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Write the message text as the whole display form.
        // Why: The error already holds a human sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return formatter.write_str(this.message);
        // ```
        return formatter.write_str(&self.message);
    }
}

/// What:
///     `impl Error for QuestionError` marks the type as a standard Rust error.
/// Why:
///     Callers can use `?` on parsing without naming the concrete error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // QuestionError implements Error
/// ```
impl Error for QuestionError {}

/// What:
///     `fn parse_line(line: &str) -> Result<Question, QuestionError>` turns one
///     stdin line into a validated question.
/// Why:
///     Every refusal of bad input happens before the window opens, so no answer
///     line is ever guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLine(line: string): Question // throws QuestionError
/// ```
pub fn parse_line(line: &str) -> Result<Question, QuestionError> {
    // What: Trim the line's trailing newline characters before parsing.
    // Why: The protocol sends one JSON line; the line ending is not part of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.replace(/\r?\n$/, '');
    // ```
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    // What: Refuse an empty line before asking serde to parse it.
    // Why: A blank input is a missing question, not a JSON syntax surprise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trimmed.length === 0) throw new QuestionError('question is empty');
    // ```
    if trimmed.is_empty() {
        // What: Return the explicit empty-input failure.
        // Why: The exit code must say no answer exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new QuestionError('question is empty');
        // ```
        return Err(QuestionError::new("question is empty"));
    }
    // What: Parse the text into the typed question, or return serde's error text.
    // Why: Unknown fields and malformed JSON are reported by the same parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const question = JSON.parse(trimmed) as Question;
    // ```
    let question = match serde_json::from_str::<Question>(trimmed) {
        // What: A successful parse yields the question value.
        // Why: Validation runs on this value next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // question is usable
        // ```
        Ok(value) => value,
        // What: Any parse failure is converted into a question error.
        // Why: The caller handles one error type and prints one clear sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new QuestionError('invalid question JSON: ' + error.message);
        // ```
        Err(error) => {
            // What: Prefix serde's message with the field that is wrong.
            // Why: The service log needs to know it was the question, not a file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reason = `invalid question JSON: ${error}`;
            // ```
            let reason = format!("invalid question JSON: {error}");
            // What: Return the wrapped failure.
            // Why: No window may open for unreadable JSON.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new QuestionError(reason);
            // ```
            return Err(QuestionError::new(&reason));
        }
    };
    // What: Validate the semantic fields and return the checked question.
    // Why: A port of zero or blank name would produce an unusable answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // validate(question); return question;
    // ```
    return validate(question);
}

/// What:
///     `fn validate(question: Question) -> Result<Question, QuestionError>` checks
///     the fields whose values the window cannot show correctly.
/// Why:
///     Rejecting impossible inputs early keeps the answer meaningful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validate(question: Question): Question
/// ```
fn validate(question: Question) -> Result<Question, QuestionError> {
    // What: Check that the heading name is not blank.
    // Why: An empty heading would leave the person without the program's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (question.name.length === 0) throw new QuestionError('name is empty');
    // ```
    if question.name.is_empty() {
        // What: Return the field-specific failure.
        // Why: The service log names what the question lacked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new QuestionError('name is empty');
        // ```
        return Err(QuestionError::new("name is empty"));
    }
    // What: Check that the full path is not blank.
    // Why: The person needs the whole path before answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (question.path.length === 0) throw new QuestionError('path is empty');
    // ```
    if question.path.is_empty() {
        // What: Return the missing-path failure.
        // Why: An empty path cannot be displayed as a location.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new QuestionError('path is empty');
        // ```
        return Err(QuestionError::new("path is empty"));
    }
    // What: Check the connection's port and, for outgoing, its address.
    // Why: A port of zero cannot exist in a firewall rule and an empty address
    //      would make the address scope meaningless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (connection.port === 0) throw ...; if (outgoing && address === '') throw ...;
    // ```
    let valid_connection = match &question.connection {
        // What: An outgoing connection needs a nonzero port and a nonempty address.
        // Why: Both values are shown in scope choices and used in the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // port !== 0 && address.length > 0
        // ```
        Connection::Outgoing {
            port,
            address,
        } => *port != 0 && !address.is_empty(),
        // What: An incoming connection only needs a nonzero port.
        // Why: A visitor arrives at a local port with no remote address to name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // port !== 0
        // ```
        Connection::Incoming {
            port,
        } => *port != 0,
    };
    // What: Refuse a connection that failed its check.
    // Why: The answer could not be narrowed to a real port or address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!validConnection) throw new QuestionError('connection port or address is invalid');
    // ```
    if !valid_connection {
        // What: Return the invalid-connection failure.
        // Why: The caller exits without printing an answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new QuestionError('connection port or address is invalid');
        // ```
        return Err(QuestionError::new("connection port or address is invalid"));
    }
    // What: Return the validated question unchanged.
    // Why: Validation only rejects; it never rewrites the service's values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return question;
    // ```
    return Ok(question);
}

/// What:
///     `mod tests;` pulls in the sidecar test file for this module.
/// Why:
///     The repository keeps unit tests in `*_tests.rs` records beside the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './question.test';
/// ```
#[cfg(test)]
#[path = "question_tests.rs"]
mod tests;

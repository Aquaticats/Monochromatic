//! What:
//!     The question read from standard input as one line of JSON.
//! Why:
//!     The service starts one window per refused outgoing program and describes that program,
//!     its signer and the connection here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Question = { name: string; path: string; signer?: string | null; connection: Connection };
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
///     `serde::Serialize` is the writing half of the same framework;
/// tests use it to build fixture strings from the typed value.
/// Why:
///     Tests compare the parser against JSON with exact field names without spelling the whole line by hand each time.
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
///     `std::error::Error` is the marker trait that lets `?` and error boxes carry our failure type.
/// Why:
///     Callers can propagate the error without knowing its concrete type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class QuestionError extends Error
/// ```
use std::error::Error;

/// Import the question refusal sentences from rule core.
/// What:
///     `wfwc_rule_core::pop_up_text` holds the question refusal sentences a person can read.
/// Why:
///     `parse_line` reports every empty or malformed question with these shared sentences,
///     so a bad input line reaches standard error in the window's own wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// What:
///     `enum Protocol` names the transport protocol the refused connection used:
///     TCP or UDP.
/// Why:
///     A rule limited to a port needs the protocol,
///     and only UDP is named in the window where it helps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Protocol = 'tcp' | 'udp';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// What:
    ///     `Protocol::Tcp` is the TCP transport,
    ///     serialized as `"tcp"`.
    /// Why:
    ///     Most web and service connections use TCP.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'tcp'
    /// ```
    Tcp,
    /// What:
    ///     `Protocol::Udp` is the UDP transport,
    ///     serialized as `"udp"`.
    /// Why:
    ///     UDP is named in the sentence and port choice because it changes the rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'udp'
    /// ```
    Udp,
}

/// What:
///     `struct Connection` describes one outgoing attempt to an address and port over one protocol.
/// Why:
///     The sentence,
///     the scope choices and the answer's scope all read these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Connection = { protocol: 'tcp' | 'udp'; port: number; address: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connection {
    /// What:
    ///     `protocol: Protocol` is the transport used for this port.
    /// Why:
    ///     A port rule needs TCP or UDP to be meaningful.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // protocol: Protocol
    /// ```
    pub protocol: Protocol,
    /// The remote port number the program tried to reach.
    pub port: u16,
    /// The remote address text the service observed.
    pub address: String,
}

/// What:
///     `struct Question` holds every plain value one pop-up needs from the service.
/// Why:
///     One typed value crosses the process boundary instead of several loose strings that could drift out of order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Question = { name: string; path: string; signer: string | null; connection: Connection };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// What:
    ///     `name: String` is the short program name the service wants shown in the heading,
    ///     not necessarily the file name.
    /// Why:
    ///     The heading comes from the service,
    ///     while display cleaning keeps files with hostile names from breaking the layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // name: string
    /// ```
    pub name: String,
    /// The full path of the refused program.
    pub path: String,
    /// The signer name,
    /// or `None` when Windows found no valid signature.
    pub signer: Option<String>,
    /// The connection that was refused.
    pub connection: Connection,
}

/// What:
///     `struct QuestionError` is the failure returned when standard input is not a usable question.
/// Why:
///     The program prints no answer for an unusable question and exits with a distinct status,
///     so the reason must be readable.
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
    ///     `fn new(reason: &str) -> QuestionError` copies a short reason into the owned error message.
    /// Why:
    ///     The error may outlive the input line it describes,
    ///     so it owns its text.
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
///     `fn parse_line(line: &str) -> Result<Question, QuestionError>` turns one stdin line into a validated question.
/// Why:
///     Every refusal of bad input happens before the window opens,
///     so no answer line is ever guessed.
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
        // Why: An empty input names no question, so no window may open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new QuestionError('question is empty');
        // ```
        return Err(QuestionError::new(pop_up_text::empty_question_message()));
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
            let detail = error.to_string();
            let reason = pop_up_text::invalid_question_message(&detail);
            // What: Return the question JSON failure as a `QuestionError`.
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
        return Err(QuestionError::new(pop_up_text::empty_name_message()));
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
        return Err(QuestionError::new(pop_up_text::empty_path_message()));
    }
    // What: Check the connection's port and address.
    // Why: A port of zero cannot exist in a firewall rule and an empty address
    //      would make the address scope meaningless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (connection.port === 0 || connection.address === '') throw ...;
    // ```
    let valid_connection = question.connection.port != 0 && !question.connection.address.is_empty();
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
        return Err(QuestionError::new(pop_up_text::invalid_connection_message()));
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
///     `mod tests;` pulls in the sidecar test file `question_tests.rs`,
///     which covers question parsing and every refusal case.
/// Why:
///     The input parser and its refusal sentences must be pinned before a window opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './question.test';
/// ```
#[cfg(test)]
#[path = "question_tests.rs"]
mod tests;

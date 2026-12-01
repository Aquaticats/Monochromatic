//! What:
//! The two streams a shadowed tool writes into,
//! as one name each:
//! standard output and standard error.
//! Why:
//! The cap asks the same three questions of each stream
//! ("is this stream a terminal?",
//! "how many of its bytes passed?",
//! "which of the two passed the cap?"),
//! and a copy that counts one stream at a time needs a name to say which one it counted.
//! One name per stream is what lets a table hold a value per stream,
//! a copy answer "this one passed",
//! and a line print the words a reader knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-two-streams-of-a-tool.ts
//! export type Stream = 'standard-output' | 'standard-error';
//! export const STREAMS: readonly Stream[] = ['standard-output', 'standard-error'];
//! ```

/// What:
/// `pub enum Stream` is one of the two streams a shadowed tool writes into:
/// `StandardOutput` (the answer a search prints) or `StandardError` (the messages it prints beside the answer).
/// The siblings a reader might expect are a `bool` (which says only "the other one")
/// and a `&str` (which any text could claim to be);
/// an `enum` is what makes the two cases exhaustive,
/// so a copy or a line that forgets one is a compile error and not a wrong run.
/// Why:
/// A stream is an answer to "which one?",
/// and the answer travels from the copy that counted it to the line that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stream = 'standard-output' | 'standard-error';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    /// The tool's standard output:
    /// the answer it prints.
    StandardOutput,
    /// The tool's standard error:
    /// the messages it prints beside the answer.
    StandardError,
}

/// What:
/// `pub const STREAMS: [Stream; 2]` is both streams,
/// in the order a person names them.
/// The siblings a reader might expect are `Vec<Stream>` (which allocates a list that never changes)
/// and calling `Stream::ALL_STREAMS` a trait constant (a trait for two values nothing else shares).
/// Why:
/// A table with one cell per stream is built by walking this list,
/// so no code repeats the pair and a third stream would be one edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAMS: readonly Stream[] = ['standard-output', 'standard-error'];
/// ```
pub const STREAMS: [Stream; 2] = [Stream::StandardOutput, Stream::StandardError];

/// What:
/// `pub const OUTPUT_CAP_TOKEN: &str = "output-cap"` is the name the line a cut on standard output prints gives that
/// cap.
/// Why:
/// The name is a constant rather than a word written into the line builder,
/// so a control can ask for it without a copy of the text,
/// and a caller greping its log keeps finding the runs earlier releases named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OUTPUT_CAP_TOKEN = 'output-cap';
/// ```
pub const OUTPUT_CAP_TOKEN: &str = "output-cap";

/// What:
/// `pub const STANDARD_ERROR_CAP_TOKEN: &str = "standard-error-cap"` is the name the line a cut on standard error
/// prints gives that cap.
/// Why:
/// Two streams have two caps,
/// and a caller that reads a log has to be able to tell which of them fired.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const STANDARD_ERROR_CAP_TOKEN = 'standard-error-cap';
/// ```
pub const STANDARD_ERROR_CAP_TOKEN: &str = "standard-error-cap";

/// The behaviour of one stream's name.
impl Stream {
    /// What:
    /// `pub fn index(self) -> usize` is this stream's place in `STREAMS` and in a two-cell table.
    /// Why:
    /// A table of one value per stream is indexed by this number,
    /// and a number written at each use site would let one stream's cell be read for the other's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const index = (stream: Stream): number => (stream === 'standard-output' ? 0 : 1);
    /// ```
    pub fn index(self) -> usize {
        // What:     `match self` names both cases and answers each with its place in `STREAMS`.
        // Why:      The match is exhaustive, so a stream added to the enum cannot keep an unhandled cell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream === 'standard-output' ? 0 : 1;
        // ```
        return match self {
            Stream::StandardOutput => 0,
            Stream::StandardError => 1,
        };
    }

    /// What:
    /// `pub fn as_a_line_names_it(self) -> &'static str` is the words the shadow's own lines use for this stream:
    /// `standard output` or `standard error`.
    /// Why:
    /// The stop line says which stream passed the cap,
    /// and the words must be the same ones the crate's README and this code use,
    /// or a reader looking for the stream in the manual finds another name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const words = (stream: Stream): string => (stream === 'standard-output' ? 'standard output' : 'standard error');
    /// ```
    pub fn as_a_line_names_it(self) -> &'static str {
        // What:     `match self` answers each stream with the words a line prints.
        // Why:      A reader of a line learns which stream was cut, so the words are the whole of that answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream === 'standard-output' ? 'standard output' : 'standard error';
        // ```
        return match self {
            Stream::StandardOutput => "standard output",
            Stream::StandardError => "standard error",
        };
    }

    /// What:
    /// `pub fn as_a_token_names_it(self) -> &'static str` is the cap's own name in a line for this stream:
    /// `output-cap` or `standard-error-cap`.
    /// Why:
    /// A caller greps its log for the name of the limit that fired,
    /// and the two streams have two limits,
    /// so one token for both would say that a run was cut without saying which side of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const token = (stream: Stream): string => (stream === 'standard-output' ? 'output-cap' : 'standard-error-cap');
    /// ```
    pub fn as_a_token_names_it(self) -> &'static str {
        // What:     `match self` answers each stream with the token that names its cap.
        // Why:      `limit=output-cap` is the token earlier releases printed for a cut on standard output,
        // so that stream keeps it and only standard error's cap is new.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream === 'standard-output' ? 'output-cap' : 'standard-error-cap';
        // ```
        return match self {
            Stream::StandardOutput => OUTPUT_CAP_TOKEN,
            Stream::StandardError => STANDARD_ERROR_CAP_TOKEN,
        };
    }
}

/// The unit tests of the names.
#[cfg(test)]
#[path = "the_two_streams_of_a_tool_tests.rs"]
mod tests;

//! What:
//!     The bound on waiting for one answer frame from the raised copy of wfwc,
//!     the plain words a command shows when that bound expires,
//!     and the mapping from a raised failure to a change answer.
//! Why:
//!     These decisions need no Windows call,
//!     so Linux tests prove the bound and screen without a raised process.

/// What:
///     `std::io::Read` is Rust's byte-stream reading trait,
///     the sibling of `Write` and of the built-in byte slice `[u8]`.
/// Why:
///     The answer reader takes any readable stream,
///     so Windows uses its named pipe and Linux tests use an in-memory stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Node `Readable` has a `read` method.
/// ```
use std::io::Read;
/// What:
///     `std::time::Duration` is an amount of time in Rust's standard library.
/// Why:
///     The answer wait is written once as a duration and used by every read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     `crate::confirmed_check::{ ElevatedResult, decode_elevated_result }`
///     are the answer frame value and the parser for its JSON text.
/// Why:
///     Reading one raised answer decodes the same result shapes the raised copy encodes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedResult, decodeElevatedResult } from './confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedResult,
    decode_elevated_result,
};
/// What:
///     `crate::environment::ChangeAnswer` is the command's change outcome value.
/// Why:
///     A raised failure becomes the change answer whose screen the command shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer } from './environment.ts';
/// ```
use crate::environment::ChangeAnswer;
/// What:
///     `wfwc_service_messages::MAX_MESSAGE_BYTES` is the largest frame body both ends accept.
/// Why:
///     An answer frame is checked against the same size limit the sender obeys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_MESSAGE_BYTES } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::MAX_MESSAGE_BYTES;

/// What:
///     `ANSWER_WAIT_LIMIT_SECONDS` is how long one answer frame may take to arrive from the raised copy.
///     `u64` holds the whole seconds the service protocol constant uses.
/// Why:
///     It is the same ten-second bound the package already gives one service client message or reply:
///     after the consent window closes the raised part asks the person nothing,
///     long setup and change or removal work sends a heartbeat every two seconds,
///     and each service reply read is itself bounded by this same limit,
///     so a silence this long means the raised copy stopped answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_WAIT_LIMIT_SECONDS = MESSAGE_TIME_LIMIT_SECONDS;
/// ```
pub const ANSWER_WAIT_LIMIT_SECONDS: u64 = wfwc_service_messages::MESSAGE_TIME_LIMIT_SECONDS;
/// What:
///     `ANSWER_WAIT_LIMIT` is the same bound as a `Duration`,
///     the type deadlines and waits take.
/// Why:
///     The Windows pipe read computes one deadline from it for each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_WAIT_LIMIT = ANSWER_WAIT_LIMIT_SECONDS * 1000;
/// ```
pub const ANSWER_WAIT_LIMIT: Duration = Duration::from_secs(ANSWER_WAIT_LIMIT_SECONDS);

/// What:
///     `RaisedError` is why talking to the raised copy stopped:
///     cancelled,
///     closed without an answer,
///     silent until the bound passed,
///     or a plain failure message.
///     Its sibling is a bare `String`,
///     which would lose the different endings each command shows differently.
/// Why:
///     Callers choose the no-answer,
///     silent,
///     cancelled and failed screens from this value instead of reading error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RaisedError =
///   | { kind: 'cancelled' }
///   | { kind: 'no_answer' }
///   | { kind: 'silent' }
///   | { kind: 'failed'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RaisedError {
    /// Windows' permission window was answered No.
    Cancelled,
    /// The raised part closed its pipe without sending an answer.
    NoAnswer,
    /// The raised part sent no frame within `ANSWER_WAIT_LIMIT`.
    Silent,
    /// The raised part sent an unreadable answer or could not be reached.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `raised_copy_silent_message` writes the plain sentence shown when the raised copy said nothing.
/// Why:
///     The person learns what happened,
///     that the change may already have run before the silence,
///     and where to look without a claim that nothing was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function raisedCopySilentMessage(): string
/// ```
pub fn raised_copy_silent_message() -> String {
    return format!(
        "The administrator copy of wfwc did not answer within {ANSWER_WAIT_LIMIT_SECONDS} seconds. It may have changed something before it stopped answering, so check with wfwc rules and wfwc."
    );
}

/// What:
///     `change_answer_from_raised_error` maps one raised failure to the command's change answer.
/// Why:
///     Cancelled permission,
///     a closed copy,
///     a silent copy and a plain failure each reach their own outcome screen through one mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeAnswerFromRaisedError(error: RaisedError): ChangeAnswer
/// ```
pub fn change_answer_from_raised_error(error: RaisedError) -> ChangeAnswer {
    // `match` maps each raised ending to the change outcome the command shows.
    return match error {
        RaisedError::Cancelled => ChangeAnswer::PermissionDenied,
        RaisedError::NoAnswer => ChangeAnswer::NoAnswer,
        RaisedError::Silent => {
            ChangeAnswer::Refused {
                reason: raised_copy_silent_message(),
            }
        }
        RaisedError::Failed(message) => {
            ChangeAnswer::Refused {
                reason: message,
            }
        }
    };
}

/// What:
///     `read_message` reads and decodes one answer frame from the raised copy.
/// Why:
///     A passed answer bound,
///     a closed pipe,
///     and an unreadable frame each become the raised ending callers show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMessage(stream: Readable): Result<ElevatedResult, RaisedError>
/// ```
pub fn read_message<R: Read>(stream: &mut R) -> Result<ElevatedResult, RaisedError> {
    // `bytes` is the raw frame body read from the stream.
    let bytes: Vec<u8> = read_frame_with_wait(stream)?;
    // `text` is the body decoded as UTF-8 message text.
    let text: String = match String::from_utf8(bytes) {
        Ok(value) => value,
        Err(_) => {
            return Err(RaisedError::Failed(
                "the raised part sent an answer this command cannot read".to_string(),
            ));
        }
    };
    // `decode_elevated_result` parses the typed result or answers `None`.
    let Some(parsed) = decode_elevated_result(text.as_str()) else {
        return Err(RaisedError::Failed(
            "the raised part sent an answer this command cannot read".to_string(),
        ));
    };
    // `Ok(parsed)` hands the decoded raised result to the caller.
    return Ok(parsed);
}

/// What:
///     `read_frame_with_wait` reads one four-byte length prefix and its body,
///     refusing empty or oversized frames.
/// Why:
///     The frame format is the service's own,
///     and a timed-out byte read must stay a distinct silent ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFrameWithWait(stream: Readable): Result<Uint8Array, RaisedError>
/// ```
fn read_frame_with_wait<R: Read>(stream: &mut R) -> Result<Vec<u8>, RaisedError> {
    // `header` is the four-byte big-endian body length prefix.
    let mut header: [u8; 4] = [0u8; 4];
    read_exact_with_wait(stream, &mut header)?;
    // `length` is the announced body size as a buffer length.
    let length: usize = u32::from_be_bytes(header) as usize;
    if length == 0 || length > MAX_MESSAGE_BYTES {
        // `NoAnswer` keeps today's reading of a refused frame as a closed exchange.
        return Err(RaisedError::NoAnswer);
    }
    // `body` is the zeroed buffer the announced body bytes fill.
    let mut body: Vec<u8> = vec![0u8; length];
    read_exact_with_wait(stream, &mut body)?;
    // `Ok(body)` hands the complete frame body to the decoder.
    return Ok(body);
}

/// What:
///     `read_exact_with_wait` fills one buffer and names a passed deadline as silence.
/// Why:
///     The pipe reader returns `TimedOut` when its deadline passes,
///     while an end of file or broken pipe means the raised copy closed without answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExactWithWait(stream: Readable, buffer: Uint8Array): Result<void, RaisedError>
/// ```
fn read_exact_with_wait<R: Read>(
    stream: &mut R,
    buffer: &mut [u8],
) -> Result<(), RaisedError> {
    // `match` turns `read_exact`'s result into the raised ending kinds.
    return match stream.read_exact(buffer) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => Err(RaisedError::Silent),
        Err(_) => Err(RaisedError::NoAnswer),
    };
}

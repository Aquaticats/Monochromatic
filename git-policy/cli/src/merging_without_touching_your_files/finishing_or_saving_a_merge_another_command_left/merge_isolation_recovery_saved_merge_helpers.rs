//! What:
//!  The small answers a saved merge made again asks about a commit object's bytes
//!  and the note it logs when it stays on its side ref.
//! Why:
//!  The commit object Git prints carries the message and the signature in one byte string,
//!  and the decision that makes a saved merge again reads both from it;
//!  these helpers stand apart from that decision,
//!  in their own file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const noEnding = <T>(answer: T): T => { debug(...); return answer; };
//! const signed = aSignedCommit(header); const empty = anEmptyLineIn(bytes);
//! ```

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;

/// The header line a signature begins with.
const SIGNATURE_HEADER: &str = "gpgsig ";

/// What:
///  One decision's answer that ends the way the tool already ends,
///  and the note in the log that says a saved merge stayed where it was saved.
/// Why:
///  Every question this decision cannot answer is answered by the ending the tool already has,
///  and a reader of the log needs to know which state was met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noEnding<T>(answer: T): T { debug('theSavedMergeMadeAgain', 'left where it was saved'); return answer; }
/// ```
pub(crate) fn no_ending<T>(answer: T) -> T {
    debug(
        "theSavedMergeMadeAgain",
        "this saved merge cannot be made again on the branch as it now stands, so it stays on its side ref",
    );
    return answer;
}

/// What:
///  Where a commit object's header ends,
///  which is the first empty line in it.
/// Why:
///  Everything after that line is the message,
///  and everything before it is the header a signature stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEmptyLineIn = (bytes: Uint8Array): number | undefined => { for (let i = 0; i + 1 < bytes.length; i += 1) if (bytes[i] === 10 && bytes[i + 1] === 10) return i; };
/// ```
pub(crate) fn an_empty_line_in(bytes: &[u8]) -> Option<usize> {
    // What: `0..len.saturating_sub(1)` is the range of indices where a two-byte look still fits;
    //       `len()` is the byte count (a `usize`, where a reader might expect `u32` or `i64`), and
    //       `saturating_sub` is the subtraction that answers 0 instead of going below it.
    // Why:  a commit of one byte or none has no empty line, and the range must not wrap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index + 1 < bytes.length; index += 1) {
    // ```
    for index in 0..bytes.len().saturating_sub(1) {
        // What: `b'\n'` is a single byte, the line feed, and `bytes[index]` is one byte of the object.
        // Why:  two line feeds in a row are the empty line that separates a commit's header from its message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   if (bytes[index] === 10 && bytes[index + 1] === 10) return index;
        // ```
        if bytes[index] == b'\n' && bytes[index + 1] == b'\n' {
            return Some(index);
        }
    }
    // What: `None` is the absent variant of `Option`, so this function answers "no empty line here".
    // Why:  a caller that finds none cannot tell a message from a header, so it leaves the merge where it was saved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  Whether a commit object's header carries a signature.
/// Why:
///  Git writes one header line per signature and its first line begins with this word,
///  so the header's own lines are the whole test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSignedCommit(header: Uint8Array): boolean { return header.text().split('\n').some((line) => line.startsWith('gpgsig ')); }
/// ```
pub(crate) fn a_signed_commit(header: &[u8]) -> bool {
    // What: the header as text, with bytes that are not text replaced; `String` is an owned buffer
    //       where `&str` would be a borrowed view.
    // Why:  the header is compared line by line, and a line is a string operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string = new TextDecoder().decode(header);
    // ```
    let text: String = String::from_utf8_lossy(header).into_owned();
    // What: each line of the header, and whether it begins with the signature word.
    // Why:  one such line is a signature this command cannot make again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) if (line.startsWith(SIGNATURE_HEADER)) return true;
    // ```
    for line in text.split('\n') {
        if line.starts_with(SIGNATURE_HEADER) {
            return true;
        }
    }
    // What: `false` is the answer for a header with no signature line.
    // Why:  an unsigned saved merge is one whose second merge needs no key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

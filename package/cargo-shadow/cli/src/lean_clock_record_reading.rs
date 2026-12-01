//! What:
//! What this tool's record of the two clocks answers a pass,
//! told apart from a name nothing is at,
//! and the line a person reads when the answer is that the record could not be read.
//! Why:
//! The rule that weighs ages against an earlier clock lives in `src/lean_clock.rs`,
//! and it needs the three answers this module gives:
//! the record the last pass left,
//! nothing at the name,
//! and something at the name that this pass could not read.
//! The third answer is not one state:
//! a record cut short and a file of another kind cannot be read by any later pass,
//! and nothing but a person's repair changes them,
//! while an open that failed because the process was out of descriptors,
//! or because the file system answered an input error,
//! is a state the next pass reads again.
//! A line that told a person to remove a good record for the second kind
//! would forget a counted step the next pass would have read (L-4 of the second-pass read of `0.1.5-alpha.30`),
//! so the two kinds are told apart here,
//! and the line each leaves is written here once.
//! It is a module of its own because `src/lean_clock.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lean-clock-record-reading.ts: readRecord, whetherALaterPassCanReadIt, theLineAPassPrints
//! ```

/// What:
/// `use std::io;` imports the standard library's error type and the ways of asking it what failed.
/// Why:
/// The kind a read failure is told by is read from this type and from nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node:fs throws an Error whose `code` is the kernel's own name for the failure
/// ```
use std::io;
/// What:
/// `use std::path::Path;` imports a borrowed file-system path.
/// Its sibling `PathBuf` is the owned form,
/// which the caller's state directory is.
/// Why:
/// The state directory is lent to the reader, not given to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// What:
/// `use crate::lean_clock::{CLOCK_RECORD_FILE_NAME, ClockRecord, parse_record};` imports the record's own name in the state
/// directory,
/// the three numbers a record holds,
/// and the reader of those three lines.
/// Why:
/// This module is the record's name and the reader of its text,
/// and the text's shape and the rule that weighs it belong to the clock the text states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLOCK_RECORD_FILE_NAME, ClockRecord, parseRecord } from './lean_clock.ts'
/// ```
use crate::lean_clock::{
    CLOCK_RECORD_FILE_NAME,
    ClockRecord,
    parse_record,
};

/// What:
/// `CLOCK_RECORD_BYTES` is how many bytes of the record are read:
/// three tags and three numbers fit far inside this,
/// and a file of another kind at the name is not read past it.
/// Its siblings are `usize`, which is what an allocation and a comparison with a length want, and `u32` and `u64`, which a system
/// call's own limit is sometimes stated in.
/// Why:
/// The bound is a property of the read, so it stands beside the read,
/// and a record that outgrew it would be answered as a file of another kind rather than read past its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOCK_RECORD_BYTES = 4096
/// ```
const CLOCK_RECORD_BYTES: usize = 4 * 1024;
/// What:
/// `use rustix::io::Errno;` imports the kernel's own names for the failures a system call answers.
/// Why:
/// The two kinds of read failure are told apart by the kernel's own number and not by a report of an operating system
/// in words a locale could change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the `code` of a thrown fs error, e.g. 'EACCES' or 'EMFILE'
/// ```
use rustix::io::Errno;

/// What:
/// `pub enum WhetherALaterPassCanReadIt` is the two kinds of a read that failed:
/// the file cannot be read by any pass until a person changes it,
/// or the failure is one a later pass need not meet.
/// Why:
/// The line a person is shown depends on which kind it is,
/// and only the first can be answered by removing the file:
/// a record that cannot be read again holds nothing a pass can use,
/// while a good record read during a moment of missing descriptors is read by the next pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhetherALaterPassCanReadIt = 'cannot-pass' | 'may-pass'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhetherALaterPassCanReadIt {
    /// No later pass reads this file as the record until a person changes it:
    /// its text stopped inside a line,
    /// its kind or its mode refuses the read,
    /// or it was read whole and is not this record.
    CannotPass,
    /// A later pass reads the same file again and need not meet this failure:
    /// the process was out of descriptors,
    /// or the file system answered an input error.
    MayPass,
}

/// What:
/// `pub enum ClockReading` is what a pass found at the record's name:
/// the record the last pass wrote,
/// nothing there,
/// or something there that it could not read as the record,
/// with the reason and whether a later pass could read it.
/// Why:
/// The three are not one answer.
/// A name with nothing at it is a first pass,
/// which trusts the clock and says nothing;
/// a name with a record the pass cannot read may hold a step this tool was counting,
/// and taking it for a first pass drops the step in the direction that removes
/// (High 4 of the second-pass read of `0.1.5-alpha.29`).
/// The mount record's rule is the one a fault is answered by:
/// a record that cannot be read keeps everything it would have qualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClockReading = { kind: 'record'; record: ClockRecord } | { kind: 'not-there' } | { kind: 'unreadable'; why: string; whether: WhetherALaterPassCanReadIt }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClockReading {
    /// The record the last pass left.
    Record(
        /// The wall second,
        /// the boot second,
        /// and the step it counted,
        /// as the last pass wrote them.
        ClockRecord,
    ),
    /// Nothing is at the name,
    /// so this pass is the first one this account runs and it trusts the wall clock.
    NotThere,
    /// Something is at the name and this pass could not read it as the record.
    Unreadable {
        /// The reason the read or the parse gave,
        /// which the line a person reads repeats in its own brackets.
        why: String,
        /// Whether a later pass reads the same file again,
        /// which decides whether the line can send a person to remove it.
        whether: WhetherALaterPassCanReadIt,
    },
}

/// What:
/// `pub fn read_record(directory: &Path) -> ClockReading` is what the last pass left in this tool's state directory,
/// told apart from a name nothing is at.
/// Why:
/// The two moves can only be compared with a moment something kept,
/// and the difference between "no record" and "a record that cannot be read" is the difference between an ordinary first
/// pass and a state in which a removal may not rest on any age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRecord = (directory: string): ClockReading => { let text; try { text = readFileSync(join(directory, NAME), 'utf8'); } catch (error) { return error.code === 'ENOENT' ? { kind: 'not-there' } : { kind: 'unreadable', why: String(error), whether: whetherALaterPassCanReadIt(error) }; } const record = parseRecord(text); return record === undefined ? { kind: 'unreadable', why: 'it was read and is not the record this version of the tool writes', whether: 'cannot-pass' } : { kind: 'record', record }; };
/// ```
pub fn read_record(directory: &Path) -> ClockReading {
    // What: `read_unlinked_small_text` is the small read of this tool's own records, which refuses a link, a pipe or a folder
    // at the name, and its answer is the text or the error the operating system gave.
    // Why: the error is what tells a name nothing is at from a name whose file is there and could not be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readUnlinkedSmallText(join(directory, CLOCK_RECORD_FILE_NAME), CLOCK_RECORD_BYTES)
    // ```
    let text: String = match crate::lean_text::read_unlinked_small_text(
        &directory.join(CLOCK_RECORD_FILE_NAME),
        CLOCK_RECORD_BYTES,
    ) {
        Ok(found) => found,
        // What: `NotFound` is the operating system's own answer that nothing is at the name, and every other error is a file
        // that is there and could not be read.
        // Why: only the first is a first pass; the second may hold a step, and a guess about it is the direction that removes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return { kind: 'not-there' }
        // ```
        Err(error) => {
            // What: `error.kind()` is the standard library's reading of the kernel's number, and `NotFound` is the one kind
            // a name nothing is at answers.
            // Why: the arm is asked before any other reading of the error, so a first pass is not called a fault.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.kind === ErrorKind.NotFound)
            // ```
            if error.kind() == io::ErrorKind::NotFound {
                return ClockReading::NotThere;
            }
            // What: `ClockReading::Unreadable { .. }` is the fault answer, carrying the reason in the operating system's
            // words and whether a later pass could read the same file.
            // Why: the two decide what the line says, and only one of them can send a person to remove a file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'unreadable', why: String(error), whether: whetherALaterPassCanReadIt(error) }
            // ```
            return ClockReading::Unreadable {
                why: error.to_string(),
                whether: whether_a_later_pass_can_read_it(&error),
            };
        }
    };
    return match parse_record(&text) {
        // What: `Some(found)` is the record this version reads.
        // Why: the three numbers are the clock this pass weighs ages by.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'record', record: found }
        // ```
        Some(found) => ClockReading::Record(found),
        // What: `None` is a file that was read whole and is not this record: one cut short by a power loss, or one another
        // version wrote.
        // Why: a step such a file holds is not readable either, so the pass may not take it for a first pass, and no later
        // pass reads it differently: the text is the file's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unreadable', why: 'it was read and is not the record this version of the tool writes', whether: 'cannot-pass' }
        // ```
        None => ClockReading::Unreadable {
            why: String::from("it was read and is not the record this version of the tool writes"),
            whether: WhetherALaterPassCanReadIt::CannotPass,
        },
    };
}

/// What:
/// `pub fn whether_a_later_pass_can_read_it(error: &io::Error) -> WhetherALaterPassCanReadIt` is the kind a failed read
/// belongs to.
/// Why:
/// The line a person reads may send them to remove the file only when no later pass reads it,
/// and the answer to that is in the kernel's own number for the failure:
/// a mode or a kind refuses the read until a person changes the file,
/// while a missing descriptor or an input error is a moment and not a property of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whetherALaterPassCanReadIt = (error: Error): WhetherALaterPassCanReadIt => { const code = (error as NodeJS.ErrnoException).code; if (code === undefined) return 'cannot-pass'; return ['EACCES', 'EPERM', 'EISDIR', 'ELOOP', 'ENOTDIR'].includes(code) ? 'cannot-pass' : 'may-pass' }
/// ```
pub fn whether_a_later_pass_can_read_it(error: &io::Error) -> WhetherALaterPassCanReadIt {
    // What: `error.raw_os_error()` is the kernel's own number, or `None` when the failure was the program's own finding
    // rather than a system call's.
    // Why: the number is what tells a mode or a kind from a moment, and the program's own finding is the reader's refusal of
    // a file that is not a regular file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = (error as NodeJS.ErrnoException).errno
    // ```
    let Some(number) = error.raw_os_error() else {
        // What: a refusal the reader made itself, which is what a pipe, a folder or a device at the name answers.
        // Why: no later pass reads such an entry as the record, and only a person changes what is at the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'cannot-pass'
        // ```
        return WhetherALaterPassCanReadIt::CannotPass;
    };
    return match Errno::from_raw_os_error(number) {
        // What: the kernel's own names for a read a mode, a kind or a name refuses.
        // Why: none of them changes between two passes, so the file is one a person has to look at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'EACCES': case 'EPERM': case 'EISDIR': case 'ELOOP': case 'ENOTDIR': return 'cannot-pass'
        // ```
        Errno::ACCESS | Errno::PERM | Errno::ISDIR | Errno::LOOP | Errno::NOTDIR => {
            WhetherALaterPassCanReadIt::CannotPass
        }
        // What: every other failure, among them a process out of descriptors and a file system's input error.
        // Why: the next pass opens the same file again, and the record is the one it would have read, so nothing is asked of a
        // person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return 'may-pass'
        // ```
        _ => WhetherALaterPassCanReadIt::MayPass,
    };
}

/// What:
/// `pub fn the_line_a_pass_prints(state: Option<&Path>, why: &str, whether: WhetherALaterPassCanReadIt) -> String` is the
/// one line a pass that could not read the record prints.
/// Why:
/// The pass weighs no age in either kind and removes nothing,
/// and what a person can do about the file differs with the kind:
/// a record no later pass reads has to be removed before the tool trusts the clock again,
/// and a record a later pass reads is not a person's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineAPassPrints = (state, why, whether): string => { const path = state === undefined ? CLOCK_RECORD_FILE_NAME : join(state, CLOCK_RECORD_FILE_NAME); return whether === 'cannot-pass' ? `the clock: \`${path}\` could not be read (${why}), ... remove that file ...` : `the clock: \`${path}\` could not be read (${why}), ... the next pass reads the record again` }
/// ```
pub fn the_line_a_pass_prints(
    state: Option<&Path>,
    why: &str,
    whether: WhetherALaterPassCanReadIt,
) -> String {
    // What: `record_path` names the file that could not be read, which is this tool's record inside the state directory.
    // Why: a person who has to repair the file is told which one, and "the record" alone is a name they would have to guess.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordPath = state === undefined ? CLOCK_RECORD_FILE_NAME : join(state, CLOCK_RECORD_FILE_NAME)
    // ```
    let record_path: String = match state {
        Some(directory) => directory.join(CLOCK_RECORD_FILE_NAME).display().to_string(),
        None => String::from(CLOCK_RECORD_FILE_NAME),
    };
    return match whether {
        // What: the line for a record no later pass reads: it names the file, the reason, what the pass does, and the three
        // steps a person takes, ending with the consequence of the last one.
        // Why: the file is the only witness of a step this tool was counting, and nothing the tool can do reads it again, so a
        // person is the only way back to a pass that weighs ages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the clock: \`${recordPath}\` could not be read (${why}), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing; nothing repairs this file, so every pass after it keeps the same until the file is gone: check the machine's date against a clock you trust, put the clock right if it is wrong, then remove that file; the pass after that finds no record, and a pass with no record trusts the clock the machine reports, so a step the file held is not recovered`
        // ```
        WhetherALaterPassCanReadIt::CannotPass => format!(
            "the clock: `{record_path}` could not be read ({why}), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing; nothing repairs this file, so every pass after it keeps the same until the file is gone: check the machine's date against a clock you trust, put the clock right if it is wrong, then remove that file; the pass after that finds no record, and a pass with no record trusts the clock the machine reports, so a step the file held is not recovered"
        ),
        // What: the line for a record a later pass reads: it names the file, the reason, what this pass does, and what the next
        // pass does, and it asks nothing of a person.
        // Why: a good record read during a moment of missing descriptors is read again, and telling a person to remove it would
        // forget a step the next pass would have read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the clock: \`${recordPath}\` could not be read (${why}), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing; this is a failure of the read and not of the record, so the next pass reads that file again, and this one leaves it exactly as it was`
        // ```
        WhetherALaterPassCanReadIt::MayPass => format!(
            "the clock: `{record_path}` could not be read ({why}), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing; the read failed and the record did not, so the next pass reads that file again, and this pass leaves it exactly as it was"
        ),
    };
}

/// The controls of this module's reading and of the two lines.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_clock_record_reading_tests.rs"]
mod lean_clock_record_reading_tests;

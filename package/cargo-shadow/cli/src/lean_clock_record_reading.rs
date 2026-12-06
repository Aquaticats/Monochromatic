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
//! while an open that failed because the process was out of descriptors
//! is a state the next pass reads again,
//! and a file system's input error,
//! a stale network file handle or a socket at the name is a state this tool knows neither way.
//! A line that told a person to remove a good record for the second kind
//! would forget a counted step the next pass would have read (L-4 of the second-pass read of `0.1.5-alpha.30`),
//! and a line that promised the next pass reads a file which stays unreadable for good would send a person back to a
//! pass that says the same thing every time (L-2 of the second-pass read of `0.1.5-alpha.31`),
//! so the three kinds are told apart here,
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
/// The state directory is lent to the reader,
/// not given to it.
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
/// Its siblings are `usize`,
/// which is what an allocation and a comparison with a length want,
/// and `u32` and `u64`,
/// which a system
/// call's own limit is sometimes stated in.
/// Why:
/// The bound is a property of the read,
/// so it stands beside the read,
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
/// `pub enum WhetherALaterPassCanReadIt` is what this tool knows about a read that failed:
/// that no later pass reads the file until a person changes it,
/// that a later pass need not meet the failure again,
/// or neither.
/// Why:
/// The line a person is shown depends on which it is,
/// and only the first can be answered by removing the file:
/// a record that cannot be read again holds nothing a pass can use,
/// while a good record read during a moment of missing descriptors is read by the next pass,
/// and a number this tool has no reading of may be either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhetherALaterPassCanReadIt = 'cannot-pass' | 'may-pass' | 'not-known'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhetherALaterPassCanReadIt {
    /// No later pass reads this file as the record until a person changes it:
    /// its text stopped inside a line,
    /// its kind or its mode refuses the read,
    /// or it was read whole and is not this record.
    CannotPass,
    /// A later pass reads the same file again and need not meet this failure:
    /// the process was out of descriptors or out of memory,
    /// it was interrupted,
    /// or the file system asked to be tried again.
    MayPass,
    /// Neither is known:
    /// the failure has an error number that is no mode or kind of the entry and no state of the process either,
    /// among them a file system's input error (`EIO`),
    /// a stale network file handle (`ESTALE`),
    /// and a socket at the name (`ENXIO`,
    /// which the open of it answers),
    /// so the line says what this pass cannot weigh and leaves the file to be looked at
    /// (L-2 of the second-pass read of `0.1.5-alpha.31`).
    NotKnown,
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
/// `pub fn whether_a_later_pass_can_read_it(error: &io::Error) -> WhetherALaterPassCanReadIt` is what this tool knows
/// about a failed read.
/// Why:
/// The line a person reads may send them to remove the file only when no later pass reads it,
/// and may promise the next pass reads it only when the failure is one a moment caused:
/// a mode or a kind refuses the read until a person changes the file,
/// a missing descriptor or a missing page is a state of the process,
/// and a number that is neither is a number this tool has no reading of.
/// The last is the one a socket at the name answers (`ENXIO`),
/// and a file system's input error (`EIO`),
/// and a stale network file handle (`ESTALE`),
/// so the answer for them is that this tool does not know
/// (L-2 of the second-pass read of `0.1.5-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whetherALaterPassCanReadIt = (error: Error): WhetherALaterPassCanReadIt => { const code = (error as NodeJS.ErrnoException).code; if (code === undefined) return 'cannot-pass'; if (['EACCES', 'EPERM', 'EISDIR', 'ELOOP', 'ENOTDIR'].includes(code)) return 'cannot-pass'; if (['EMFILE', 'ENFILE', 'ENOMEM', 'EAGAIN', 'EINTR'].includes(code)) return 'may-pass'; return 'not-known' }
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
        // What: the kernel's own names for a failure the process was in for a moment: no descriptor, no name for a file, no
        // memory, try again, and interrupted.
        // Why: the next pass opens the same file again with what it was short of, so nothing is asked of a person and the line may
        // say the next pass reads the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'EMFILE': case 'ENFILE': case 'ENOMEM': case 'EAGAIN': case 'EINTR': return 'may-pass'
        // ```
        Errno::MFILE | Errno::NFILE | Errno::NOMEM | Errno::AGAIN | Errno::INTR => {
            WhetherALaterPassCanReadIt::MayPass
        }
        // What: every other number, among them a file system's input error and a socket at the name.
        // Why: this tool has no reading of such a number that says a later pass need not meet it, and a line built on one
        // would either promise a read no pass makes or send a person to remove a good record
        // (L-2 of the second-pass read of `0.1.5-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return 'not-known'
        // ```
        _ => WhetherALaterPassCanReadIt::NotKnown,
    };
}

/// What:
/// `pub fn the_line_a_pass_prints(state: Option<&Path>, why: &str, whether: WhetherALaterPassCanReadIt) -> String` is the
/// one line a pass that could not read the record prints.
/// Why:
/// The pass weighs no age and removes nothing whichever way the read failed,
/// and what a person can do about the file differs with what the tool knows:
/// a record no later pass reads has to be removed before the tool trusts the clock again,
/// a record a later pass reads is not a person's to remove,
/// and a file whose failure is neither is one to look at when a later pass says the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineAPassPrints = (state, why, whether): string => { const path = state === undefined ? CLOCK_RECORD_FILE_NAME : join(state, CLOCK_RECORD_FILE_NAME); if (whether === 'cannot-pass') return `the clock: \`${path}\` could not be read (${why}), ... remove that file ...`; if (whether === 'may-pass') return `the clock: \`${path}\` could not be read (${why}), ... the next pass reads the record again`; return `the clock: \`${path}\` could not be read (${why}), ... a later pass that prints this same line is the sign to look at that file ...` }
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
        // What: the line for a read this tool knows neither way: it names the file and the reason, says what this pass does,
        // says that a later pass printing the same line is the sign to look at the file, and names what to do in each of the two
        // states a look at it finds.
        // Why: a promise that the next pass reads it would be false of a file that stays unreadable, and an order to remove it
        // would drop a step the next pass reads once a disk or a network file system answers again
        // (L-2 of the second-pass read of `0.1.5-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the clock: \`${recordPath}\` could not be read (${why}), ... a later pass that prints this same line is the sign to look at that file ...`
        // ```
        WhetherALaterPassCanReadIt::NotKnown => format!(
            "the clock: `{record_path}` could not be read ({why}), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing; this tool knows neither that a later pass reads that file nor that it cannot, so this pass leaves it exactly as it was, and a later pass that prints this same line is the sign to look at that file: if what stands there is not a record this tool wrote, remove it, and if a regular file of text is there, look at the disk or the file system it is on, because every pass keeps every age unweighed until that file can be read or is gone"
        ),
    };
}

/// The controls of this module's reading and of the three lines.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_clock_record_reading_tests.rs"]
mod lean_clock_record_reading_tests;

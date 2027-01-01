//! The words for a record of mount points that is there and is not read,
//! with what a person can do about each cause.

/// The record's last line and the two ways a text falls short of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECORD_END, Wholeness } from './remembered-mount-points';
/// ```
use super::remembered_mount_points::{
    RECORD_END,
    Wholeness,
};
/// A borrowed file path,
/// which the words name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
/// `fn why_not_whole(file: &Path, found: Wholeness) -> String` is the reason the record could not be called whole,
/// with the repair its own state takes.
/// Why:
/// A person is the only one who can say whether a line a write stopped at was a line the record should hold,
/// so the reason names the file,
/// the state,
/// and the line to add at the end of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNotWhole = (file: string, found: Wholeness): string => found === 'cut-short' ? `${file} does not end with a line feed ... add this line at the end of the file: ${RECORD_END}` : `${file} carries no mark of being whole ... add this line at the end of the file: ${RECORD_END}`;
/// ```
pub(super) fn why_not_whole(
    file: &Path,
    found: Wholeness,
) -> String {
    return match found {
        Wholeness::CutShort => format!(
            "{} does not end with a line feed, so the last line a write left holds the characters it had written when it stopped (to repair it: remove that line if this record should not hold it, then add this line at the end of the file: {RECORD_END})",
            file.display()
        ),
        Wholeness::Unmarked => format!(
            "{} ends with a line feed and carries no mark of being whole, which is what a record a build before this one wrote looks like, so whether a write stopped exactly between two of its lines cannot be told (to repair it: look at its last line, remove it if the write cut it short, then add this line at the end of the file: {RECORD_END})",
            file.display()
        ),
    };
}

/// What:
/// `fn why_the_record_could_not_be_read(file: &Path, error: &std::io::Error) -> String` is the reason the read of the record
/// answered with,
/// and what a person can do about that reason.
/// Why:
/// The record is read as a regular file and never through a link,
/// so the read is refused for what is at the name and not only for what reading it would have given:
/// a link,
/// a folder,
/// a pipe,
/// a device and a socket are refused as they stand,
/// and no later pass reads them differently,
/// so a sentence that sends a person to read the file again sends them nowhere (issue 6866).
/// What is at the name is what those kinds differ in,
/// and the kernel answers that without following it,
/// so one question is asked before the sentence is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyTheRecordCouldNotBeRead = (file: string, error: Error): string => { const at = lstatSync(file, { throwIfNoEntry: false })?.fileType(); if (at?.isSymbolicLink()) return `${file} is a symbolic link, ...`; if (at?.isDirectory()) return `${file} is a folder, ...`; if (at?.isFile()) return whyARegularFileCouldNotBeRead(file, error); if (at !== undefined) return `${file} is not a regular file but a pipe, a device or a socket, ...`; return `${file} could not be read (${error}), ...`; };
/// ```
pub(super) fn why_the_record_could_not_be_read(
    file: &Path,
    error: &std::io::Error,
) -> String {
    // What: `at_the_name` is the kernel's own answer about the entry at the record's name, read without following a link, or
    // `None` when even that could not be answered.
    // Why: the entry's kind is the one fact the read's error does not carry for a folder, a pipe, a device and a socket, which
    // all answer one refusal the reader writes itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const atTheName = lstatSync(file, { throwIfNoEntry: false })?.fileType()
    // ```
    let at_the_name: Option<std::fs::FileType> = match std::fs::symlink_metadata(file) {
        Ok(entry) => Some(entry.file_type()),
        Err(_) => None,
    };
    return match at_the_name {
        // What: a symbolic link at the name is refused by the open that may not follow it, and the file it leads to may be one a
        // person can read.
        // Why: this is the kind the issue reports: the file can be read, and the pass refuses it for what it is, so the sentence
        // says what to do with the text the link leads to rather than sending a person to read it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at?.isSymbolicLink() => `${file} is a symbolic link, ... copy its text into a file at the name and take the link away ...`
        // ```
        Some(the_kind_of_the_entry) if the_kind_of_the_entry.is_symlink() => format!(
            "{} is a symbolic link, and this tool reads its record from a regular file at that name and never through a link (the file the link leads to may be one you can read: if it holds a record this tool wrote, copy its text into a file at the name and take the link away; if it holds no record this tool wrote, take the link away, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: a folder at the name holds no record, and the reader refuses it before reading anything.
        // Why: a folder is a state a person made by hand or a stray write left, so the sentence says to move it away rather than to
        // read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at?.isDirectory() => `${file} is a folder, ... move it away or remove it ...`
        // ```
        Some(the_kind_of_the_entry) if the_kind_of_the_entry.is_dir() => format!(
            "{} is a folder, and this tool reads its record from a regular file at that name (if the folder is not the record this tool wrote, move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: a regular file is the one entry kind that can hold a record, so the reason is the read's own.
        // Why: a mode that refuses the read, bytes that are not text and a read that failed for a moment are three repairs, and
        // only the last of them is a pass that comes again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at?.isFile() => whyARegularFileCouldNotBeRead(file, error)
        // ```
        Some(the_kind_of_the_entry) if the_kind_of_the_entry.is_file() => {
            why_a_regular_file_could_not_be_read(file, error)
        }
        // What: a pipe, a device or a socket is not a regular file, and the reader refuses it by the kind of the entry it opened.
        // Why: the three are refused for what they are as well, so the sentence names all three and says what a person does about
        // them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at !== undefined => `${file} is not a regular file but a pipe, a device or a socket, ... move it away or remove it ...`
        // ```
        Some(_) => format!(
            "{} is not a regular file but a pipe, a device or a socket, and this tool reads its record from a regular file at that name (if what is at the name is not the record this tool wrote, move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: the entry itself could not be looked at, so the answer is the read's error and the two things a person can look at.
        // Why: a folder on the way that is not a folder and a name too long are refused by every pass, and neither a removal nor a
        // mode is the repair, so the sentence names the file and the folders that lead to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undefined => `${file} could not be read (${error}), ... a record is a regular file of text at that name ...`
        // ```
        None => format!(
            "{} could not be read ({error}), and what is at that name could not be looked at either (look at the file and at the folders that lead to it: a record is a regular file of text at that name, and a pass with nothing there writes a new one from the mount table it reads)",
            file.display()
        ),
    };
}

/// What:
/// `fn why_a_regular_file_could_not_be_read(file: &Path, error: &std::io::Error) -> String` is the reason a regular file at the
/// record's name answered with,
/// and what a person can do about that reason.
/// Why:
/// Three states are left once the entry is a regular file,
/// and they are the three the read's own error tells apart:
/// a mode that refuses this user the read,
/// bytes that are not text,
/// and every other failure of the read,
/// which is the state of the moment a process out of descriptors is in
/// and the state a file system's input error or a stale network file handle is in,
/// which no pass is known to recover from
/// (L-2 of the second-pass read of `0.1.5-alpha.31`).
/// The first two are the file's own state,
/// which a person changes once,
/// and the third asks nothing of a person while it lasts,
/// so its sentence says what this pass left and what a repeat of the same line means,
/// and promises no read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyARegularFileCouldNotBeRead = (file: string, error: Error): string => { if (error.kind === 'permission-denied') return `${file} is a regular file this user may not read, ...`; if (error.kind === 'invalid-data') return `${file} holds bytes that are not text, ...`; return `${file} could not be read (${error}), ... the next pass reads that file again ...`; };
/// ```
fn why_a_regular_file_could_not_be_read(
    file: &Path,
    error: &std::io::Error,
) -> String {
    return match error.kind() {
        // What: a mode that refuses this user the read is a property of the file, and the trace of the read is what says so.
        // Why: the record is this account's own inside this account's state directory, so a pass elsewhere reads nothing, and the
        // repair is a mode or a removal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // 'permission-denied' => `${file} is a regular file this user may not read (make it readable by you ...)`
        // ```
        std::io::ErrorKind::PermissionDenied => format!(
            "{} is a regular file this user may not read (make it readable by you if it is the record this tool wrote, or move it away, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: bytes that are not UTF-8 are the one `InvalidData` this reader answers, because it is the one reader of a record
        // that takes no bound on the length it reads.
        // Why: a record of this tool is text, so a file of bytes no pass wrote is a file to take away and not to read again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // 'invalid-data' => `${file} holds bytes that are not text (move it away or remove it ...)`
        // ```
        std::io::ErrorKind::InvalidData => format!(
            "{} holds bytes that are not text, and every record this tool writes is text (move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: every other failure of a read of a regular file: a process out of descriptors, a file system's input error, a stale
        // network file handle and every number like them.
        // Why: the next pass opens the same file again, so nothing is asked of a person while the failure lasts, and the sentence
        // may not promise that the next pass reads a file that stays unreadable, so it says what a repeat of the same line means
        // (L-2 of the second-pass read of `0.1.5-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // _ => `${file} could not be read (${error}), which is a failure of the read rather than of the entry at that name (this pass leaves it exactly as it was, and the next pass opens that file again: a later pass that prints this same line is the sign to look at that file)`
        // ```
        _ => format!(
            "{} could not be read ({error}), which is a failure of the read rather than of the entry at that name (this pass leaves it exactly as it was, and the next pass opens that file again: a later pass that prints this same line is the sign to look at that file)",
            file.display()
        ),
    };
}

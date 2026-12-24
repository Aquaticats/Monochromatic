//! What a failed question about a file or a folder says:
//! that nothing is there,
//! that the system does not let this program read it,
//! or nothing at all.

/// Imports the error that a question to the file system fails with,
/// and its kinds.
/// What:
///     `std::io` is Rust's standard library module for input and output.
///     `Error` is what a failed question gives back and `ErrorKind` is the list of what it can be about
///     (`NotFound`,
///     `PermissionDenied` and so on).
/// Why:
///     The kind of the failure is what tells an answer from silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a failed `fs` call throws an error whose `code` is 'ENOENT', 'EACCES' and so on.
/// ```
use std::io::{
    Error,
    ErrorKind,
};

/// Imports the standard library's borrowed file path type.
/// What:
///     `Path` is a borrowed view of a file path.
/// Why:
///     The functions here only read paths lent to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// Whether the opened folder answers:
/// it can be listed and holds at least one entry.
///
/// An opened folder with nothing at all in it counts as silent.
/// That is what a mount point looks like after its drive went,
/// and it lists without any error.
/// The price is that a folder somebody emptied to the last entry,
/// hidden folder included,
/// keeps what was listed in it
/// until something is in it again or another folder is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedFolderAnswers(opened: string): boolean {
///   try { return readdirSync(opened).length > 0; } catch { return false; }
/// }
/// ```
pub fn opened_folder_answers(opened: &Path) -> bool {
    // What:     `match std::fs::read_dir(opened) { Ok(mut entries) => ..., Err(error) => ... }` asks for the folder's
    //           entries; `Ok` carries an iterator over them (`mut` because taking the next one advances it) and `Err`
    //           the failure. `matches!(x, Some(Ok(_)))` is true when the next item exists and is not itself a failure.
    // Why:      One entry is enough to know the folder is there and talking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return openDir.readSync() !== null; } catch (error) { log(error); return false; }
    // ```
    return match std::fs::read_dir(opened) {
        Ok(mut entries) => matches!(entries.next(), Some(Ok(_))),
        Err(error) => {
            tracing::warn!(dir = %opened.display(), error = %error, "the opened folder does not answer");
            false
        }
    };
}

/// Whether the system refuses to let this program list `folder`.
/// The refusal comes from the permission check,
/// before anything in the folder is read,
/// so asking again and again costs the drive nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDeniesListing(folder: string): boolean {
///   try { opendirSync(folder).closeSync(); return false; } catch (error) { return ['EACCES', 'EPERM'].includes(error.code); }
/// }
/// ```
pub fn system_denies_listing(folder: &Path) -> bool {
    // What:     `matches!(x, Err(error) if ...)` is true when the answer is a failure for which the condition holds.
    // Why:      Only a denial counts; silence and a missing folder are told elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error?.code === 'EACCES' || error?.code === 'EPERM';
    // ```
    return matches!(std::fs::read_dir(folder), Err(error) if error.kind() == ErrorKind::PermissionDenied);
}

/// Whether the system refuses to let this program open `file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDeniesReading(file: string): boolean
/// ```
pub fn system_denies_reading(file: &Path) -> bool {
    // `matches!(x, Err(error) if ...)` is true when opening fails and the condition holds.
    return matches!(std::fs::File::open(file), Err(error) if error.kind() == ErrorKind::PermissionDenied);
}

/// Whether `path` is a folder,
/// or the failure of asking.
/// A link is followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isFolder = (path: string): boolean => statSync(path).isDirectory();
/// ```
pub fn is_folder(path: &Path) -> std::io::Result<bool> {
    // What:     `std::fs::metadata(path)?` asks what the path is; `?` returns a failure to the caller at once, like a
    //           thrown error, and otherwise unwraps the answer.
    // Why:      Unlike `Path::is_dir`, which answers `false` to every failure, silence must be told apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = statSync(path);
    // ```
    let found: std::fs::Metadata = std::fs::metadata(path)?;
    // `Ok(...)` is the success case of the result.
    return Ok(found.is_dir());
}

/// What a failed question about a path says.
/// What:
///     An `enum` is a value that is exactly one of the listed cases.
///     `#[derive(...)]` has the compiler write copying,
/// comparing and printing.
/// Why:
///     The three are answered differently:
///     what is gone is forgotten,
///     what is silent or denied is kept,
///     and only a denial is the person's own setting to take back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = 'gone' | 'silent' | 'denied';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Nothing is there any more.
    Gone,
    /// No answer,
    /// so nothing is known.
    Silent,
    /// The system does not let this program read it.
    Denied,
}

/// The one place that says which of the three a failure at `path` is.
///
/// - "You may not read this" is a denial wherever it happens,
///   at the opened folder too.
///   `PermissionDenied` holds both numbers Unix gives it,
///   `EACCES` (ordinary rights) and `EPERM` (macOS privacy protection).
/// - "Not found" is an answer only below an opened folder that still answers,
///   so a drive that vanished between two questions takes nothing off.
/// - Everything else (an input or output error,
///   a connection that is gone,
///   a timeout,
///   a stale handle) is silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAFailureSays(error: NodeJS.ErrnoException, path: string, opened: string): Failure
/// ```
pub fn what_a_failure_says(
    error: &Error,
    path: &Path,
    opened: &Path,
) -> Failure {
    if error.kind() == ErrorKind::PermissionDenied {
        return Failure::Denied;
    }
    // What:     `matches!(value, A | B)` is true when the value is one of the listed kinds; `|` means "or".
    //           `NotADirectory` is "something on the way is a file now". `&&` asks the opened folder only then.
    // Why:      These are the only failures that say nothing is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (['ENOENT', 'ENOTDIR'].includes(error.code) && path !== opened && openedFolderAnswers(opened)) return 'gone';
    // ```
    let not_there: bool = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
    if not_there && path != opened && opened_folder_answers(opened) {
        return Failure::Gone;
    }
    return Failure::Silent;
}

/// Whether this failure at `path` is the answer that nothing is there for the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureMeansNothingThere = (error, path, opened) => whatAFailureSays(error, path, opened) === 'gone';
/// ```
pub fn failure_means_nothing_there(
    error: &Error,
    path: &Path,
    opened: &Path,
) -> bool {
    return what_a_failure_says(error, path, opened) == Failure::Gone;
}

/// The tests of the answers,
/// against real folders and made-up failures.
#[cfg(test)]
#[path = "what_a_failure_says_tests.rs"]
mod tests;

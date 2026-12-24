//! Whether a failure from a drive says that nothing is there,
//! or says nothing at all.
//! Only an answer takes a track off the list,
//! stops it or marks it gone:
//! a drive that was pulled out,
//! a cloud mount that lost its connection or a phone that stopped talking has answered
//! nothing,
//! so what the list holds stays.
//! A folder or a file the system does not let the player read is told apart from both,
//! and keeps what the list holds too.
//! Every walk of the app and every look at a changed path decides it here.

/// Imports the set type of the standard library.
/// What:
///     `HashSet` holds each value once and says at once whether it holds one.
///     Its sibling `BTreeSet` keeps an order too,
///     which nothing here needs.
/// Why:
///     The found tracks and the silent places are both asked once for every listed track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;

/// Imports the error that a question to the file system fails with,
/// and its kinds.
/// What:
///     `std::io` is Rust's standard library module for input and output.
///     `Error` is what a failed question gives back and `ErrorKind` is the list of what it can be about
///     (`NotFound`,
/// `PermissionDenied` and so on).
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

/// Imports the standard library's borrowed and owned file path types.
/// What:
///     `Path` is a borrowed view of a file path;
/// its sibling `PathBuf` is the owned one.
/// Why:
///     The functions here only read paths lent to them,
/// and the merge keeps owned ones in a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Whether the opened folder answers:
/// it can be listed and holds at least one entry.
///
/// An opened folder with nothing at all in it counts as silent.
/// That is what a mount point looks like after its drive went,
/// and it lists without any error.
/// The price is that a folder somebody emptied to the last entry,
/// hidden folder included,
/// keeps its list
/// until something is in it again or another folder is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedFolderAnswers(opened: string): boolean {
///   try { return readdirSync(opened).length > 0; } catch { return false; }
/// }
/// ```
pub(crate) fn opened_folder_answers(opened: &Path) -> bool {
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

/// Whether the system refuses to let the player list `folder`.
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
pub(crate) fn system_denies_listing(folder: &Path) -> bool {
    // What:     `matches!(x, Err(error) if ...)` is true when the answer is a failure for which the condition holds.
    // Why:      Only a denial counts; silence and a missing folder are told elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error?.code === 'EACCES' || error?.code === 'EPERM';
    // ```
    return matches!(std::fs::read_dir(folder), Err(error) if error.kind() == ErrorKind::PermissionDenied);
}

/// Whether the system refuses to let the player open `file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDeniesReading(file: string): boolean
/// ```
pub(crate) fn system_denies_reading(file: &Path) -> bool {
    // `matches!(x, Err(error) if ...)` is true when opening fails and the condition holds.
    return matches!(std::fs::File::open(file), Err(error) if error.kind() == ErrorKind::PermissionDenied);
}

/// Whether opening a track failed because the system refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDenial = (error: PlayerError) => ['EACCES', 'EPERM'].includes(error.cause?.code);
/// ```
pub(crate) fn is_denial(error: &crate::error::PlayerError) -> bool {
    // What:     `matches!` with the pattern `PlayerError::Io(cause) if ...` is true for a file-system failure of that kind.
    // Why:      A file that cannot be decoded is another matter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error instanceof IoError && error.kind === 'PermissionDenied';
    // ```
    return matches!(error, crate::error::PlayerError::Io(cause) if cause.kind() == ErrorKind::PermissionDenied);
}

/// Whether `path` is a folder,
/// or the failure of asking.
/// A link is followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isFolder = (path: string): boolean => statSync(path).isDirectory();
/// ```
pub(crate) fn is_folder(path: &Path) -> std::io::Result<bool> {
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
///     what is gone leaves the list,
///     what is silent or denied stays,
///     and only a denial is the person's own setting to take back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = 'gone' | 'silent' | 'denied';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Nothing is there any more.
    Gone,
    /// No answer,
    /// so nothing is known.
    Silent,
    /// The system does not let the player read it.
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
pub(crate) fn what_a_failure_says(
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
pub(crate) fn failure_means_nothing_there(
    error: &Error,
    path: &Path,
    opened: &Path,
) -> bool {
    return what_a_failure_says(error, path, opened) == Failure::Gone;
}

/// What a walk could not read,
/// put in the controller's terms on the thread that walked,
/// so the controller walks no list of paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Gaps = { endedWithoutError: boolean; unread: Uint8Array[]; openedFolderDenied: boolean };
/// ```
#[derive(Debug, Default)]
pub(crate) struct Gaps {
    /// Whether everything that could not be read was denied,
    /// none silent,
    /// so that the rest of the walk is whole.
    pub(crate) ended_without_error: bool,
    /// The denied paths as the facts of a library name them:
    /// relative to the opened folder,
    /// which is the empty name itself.
    pub(crate) unread: Vec<Vec<u8>>,
    /// Whether the opened folder itself is denied.
    pub(crate) opened_folder_denied: bool,
}

/// How the gaps are made.
impl Gaps {
    /// Sorts out what one walk of `opened` could not read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const gapsOf = (opened: string, unanswered: string[], denied: string[]): Gaps => ...
    /// ```
    pub(crate) fn of(
        opened: &Path,
        unanswered: &[PathBuf],
        denied: &[PathBuf],
    ) -> Gaps {
        // `.iter().map(PathBuf::as_path).collect()` gathers borrowed views of the denied paths into a set.
        let refused: HashSet<&Path> = denied.iter().map(PathBuf::as_path).collect();
        let mut ended_without_error: bool = true;
        for path in unanswered {
            // One path that is silent and not denied is enough to say no.
            if !refused.contains(path.as_path()) {
                ended_without_error = false;
                break;
            }
        }
        let mut unread: Vec<Vec<u8>> = Vec::with_capacity(denied.len());
        for path in denied {
            // `if let Some(...)` runs only when the path does lie below the opened folder.
            if let Some(relative) = crate::music_folder_library_service::path_below_root(opened, path) {
                unread.push(relative);
            }
        }
        return Gaps {
            ended_without_error,
            unread,
            opened_folder_denied: refused.contains(opened),
        };
    }
}

/// Whether `path` is one of `places` or lies below one.
/// It asks the set once per folder level,
/// however many places there are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesAtOrBelow = (path: string, places: Set<string>) => ancestorsAndSelf(path).some((p) => places.has(p));
/// ```
pub(crate) fn lies_at_or_below(
    path: &Path,
    places: &HashSet<PathBuf>,
) -> bool {
    // `path.ancestors()` gives the path itself, then the folder it is in, and so on up to the top.
    for above in path.ancestors() {
        if places.contains(above) {
            return true;
        }
    }
    return false;
}

/// What:
///     `struct SilentPlaces<'a>(HashSet<&'a Path>)` holds the paths that gave no answer as a set of borrowed views.
///     `'a` says that it lives no longer than the list it borrows from.
///     A set over a `Vec`,
///     because it is asked once for every track.
/// Why:
///     A drive that is pulled out in the middle of a large library leaves a silent path for each folder it still had
///     to list.
///     Going through all of them for every track would take the square of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SilentPlaces = ReadonlySet<string>;
/// ```
pub(crate) struct SilentPlaces<'a>(
    /// The paths themselves,
    /// a file or a folder that stands for all below it.
    HashSet<&'a Path>,
);

/// How the silent places are gathered and asked.
impl SilentPlaces<'_> {
    /// Gathers the paths that gave no answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const among = (unanswered: string[]): SilentPlaces => new Set(unanswered);
    /// ```
    pub(crate) fn among(unanswered: &[PathBuf]) -> SilentPlaces<'_> {
        // `.map(PathBuf::as_path)` lends each owned path as a view, and `.collect()` gathers the views into the set.
        return SilentPlaces(unanswered.iter().map(PathBuf::as_path).collect());
    }

    /// Whether `path` is,
    /// or lies below,
    /// a path that gave no answer,
    /// so that nothing is known about it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const cover = (silent: SilentPlaces, path: string) => ancestorsAndSelf(path).some((above) => silent.has(above));
    /// ```
    pub(crate) fn cover(
        &self,
        path: &Path,
    ) -> bool {
        // Nearly every walk is answered everywhere, and then no path is taken apart.
        if self.0.is_empty() {
            return false;
        }
        // What:     `path.ancestors()` gives the path itself, then the folder it is in, and so on up to the top.
        // Why:      The set is asked as often as the path is deep, however many places are silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const above of ancestorsAndSelf(path)) if (silent.has(above)) return true;
        // ```
        for above in path.ancestors() {
            if self.0.contains(above) {
                return true;
            }
        }
        return false;
    }
}

/// Puts back into a walk's result every listed track that the walk could not ask about,
/// and keeps the result in the order a walk gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepWhatGaveNoAnswer(root: string, listed: string[], found: string[], unanswered: string[]): void
/// ```
pub(crate) fn keep_what_gave_no_answer(
    root: &Path,
    listed: &[PathBuf],
    found: &mut Vec<PathBuf>,
    unanswered: &[PathBuf],
) {
    // A walk that was answered everywhere is taken as it is, with no work.
    if unanswered.is_empty() {
        return;
    }
    // What:     `let present: HashSet<&Path> = found.iter().map(PathBuf::as_path).collect();` builds
    //           a set of borrowed views of the found paths. `.iter()` lends each, `.map(PathBuf::as_path)` turns
    //           each owned path into its borrowed view and `.collect()` gathers them into the set named by the type.
    //           `HashSet` over `Vec` because it is asked "is this one in it" once per listed track.
    // Why:      A track the walk did find must not be added twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const present = new Set(found);
    // ```
    let present: HashSet<&Path> = found.iter().map(PathBuf::as_path).collect();
    let silent: SilentPlaces<'_> = SilentPlaces::among(unanswered);
    let mut kept: Vec<PathBuf> = Vec::new();
    for path in listed {
        if !present.contains(path.as_path()) && silent.cover(path) {
            // `.clone()` copies the listed path, because the result owns its paths.
            kept.push(path.clone());
        }
    }
    // `.extend(kept)` moves every kept path to the end of the result.
    found.extend(kept);
    crate::walk_order::sort_in_walk_order(root, found);
}

/// The tests of the decision,
/// against real folders and made-up failures.
#[cfg(test)]
#[path = "drive_answer_tests.rs"]
pub(crate) mod tests;
/// The same from the controller's side.
#[cfg(test)]
#[path = "drive_answer_controller_tests.rs"]
mod controller_tests;

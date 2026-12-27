//! The music files the player has open on the drive right now,
//! and the refusal to open or read more of them while the drive is being ejected.
//!
//! An eject succeeds only when nothing is open,
//! so the answer to the system waits for the count here to reach zero.
//! Folder listings count as open too,
//! and the files alone are counted apart,
//! so the walk can tell when a song is reading from the drive.

/// What:
///     `Read` is the trait (an interface) of things bytes come out of;
///     `Seek` of things whose reading position moves;
///     `SeekFrom` says where a move is measured from.
/// Why:
///     The counted file behaves as the file it wraps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `AtomicU64` is a number several threads change safely without a lock;
///     `Ordering` says how strictly a change is seen by other threads.
/// Why:
///     Refusals are counted from any reading thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so a plain number.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// What:
///     `Mutex` is a value only one thread touches at a time;
///     `Condvar` lets a thread sleep until another says the value changed.
/// Why:
///     The thread that answers the system sleeps until the last file closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { once } from 'node:events';
/// ```
use std::sync::{
    Condvar,
    Mutex,
    PoisonError,
};
/// What:
///     `Duration` is a length of time and `Instant` a moment on a clock that only goes forward.
/// Why:
///     The wait for the last file has an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What is open on the drive,
/// and which folder is held still.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OnTheDrive = { open: number; files: number; leaving?: string };
/// ```
struct OnTheDrive {
    /// How many files and folder listings are open.
    open: usize,
    /// How many of the open ones are files,
    /// not folder listings.
    files: usize,
    /// The opened folder whose drive is being ejected,
    /// while no folder below it is to be opened.
    leaving: Option<PathBuf>,
}

/// One lock for both,
/// so no eject can begin between the look at the folder and the count.
static OPEN: Mutex<OnTheDrive> = Mutex::new(OnTheDrive {
    open: 0,
    files: 0,
    leaving: None,
});
/// Said when `OPEN` goes down.
static CLOSED_ONE: Condvar = Condvar::new();
/// How many opens and reads were refused since the program started.
static REFUSED: AtomicU64 = AtomicU64::new(0);

/// How many files were ever counted open,
/// for the test that a refused opening is not counted even for a moment.
#[cfg(test)]
static COUNTED_SO_FAR: AtomicU64 = AtomicU64::new(0);

/// How many files were ever counted open,
/// so a test can say no opening even began.
/// What:
///     `u64` is the unsigned 64-bit count (not `usize`,
/// whose width changes with the computer).
/// Why:
///     a refused open must leave this number unchanged,
/// which proves no file was started.
#[cfg(test)]
pub(crate) fn counted_so_far() -> u64 {
    // What: `load` reads the counter, `Acquire` seeing every increment before it.
    // Why: the answer is compared with the count taken before the quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return countedSoFar;
    // ```
    return COUNTED_SO_FAR.load(Ordering::Acquire);
}

/// One open file or folder listing,
/// counted for as long as this value lives.
/// What:
///     `file` tells an open file from a folder listing.
/// Why:
///     Rust runs `drop` when a value goes away,
///     so the count cannot be forgotten,
///     and the walk tells by the files alone when a song reads the drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpenOnTheDrive implements Disposable {
///   constructor(private readonly isFile: boolean) {}
/// }
/// ```
pub(crate) struct OpenOnTheDrive {
    /// True for an open file,
    /// false for a folder listing.
    file: bool,
}

/// Counting in.
impl OpenOnTheDrive {
    /// Count one more open thing on the drive,
    /// with `file` saying whether it is a file being read or a look at the drive's metadata.
    /// The drive is looked at while the count is held,
    /// so no answer can be given between the look and the count,
    /// and a refused opening is never counted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function countOpen(file: boolean): OpenOnTheDrive // throws when the drive is leaving
    /// ```
    fn count_open(file: bool) -> std::io::Result<OpenOnTheDrive> {
        // What: the guard `open` keeps every other reader and changer of the number out until it is dropped.
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `?` returns the refusal; the number is then unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (SweepGate.shared().isDriveLeaving()) throw new Error("the drive is being ejected");
        // ```
        refuse_while_the_drive_leaves()?;
        open.open += 1;
        // What: `if file` counts one more open file, and `#[cfg(test)]` also raises the test's ever-counted total.
        // Why:      a file being read and a metadata look are both open work, but only a file is a song being read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (file) { open.files += 1; if (isTest) countedSoFar += 1; }
        // ```
        if file {
            open.files += 1;
            #[cfg(test)]
            COUNTED_SO_FAR.fetch_add(1, Ordering::AcqRel);
        }
        // What: `Ok(OpenOnTheDrive { file })` wraps the count guard in the success case of `Result`.
        // Why:      the caller holds it until its work ends, and dropping it counts the open thing out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { file };
        // ```
        return Ok(OpenOnTheDrive {
            file,
        });
    }

    /// Count one more open file,
    /// unless the drive is leaving.
    /// The drive is looked at while the count is held,
    /// so no answer can be given between the look and the count,
    /// and a refused opening is never counted.
    pub(crate) fn unless_the_drive_leaves() -> std::io::Result<OpenOnTheDrive> {
        // What: `count_open(true)` locks the count, refuses a leaving drive and counts this one as a file.
        // Why:      every open of a track counts here as a file, while metadata looks count only as open work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return countOpen(true);
        // ```
        return OpenOnTheDrive::count_open(true);
    }

    /// Count one whole write while the drive stays,
    /// and refuse it only while the drive is leaving,
    /// not when the player is quitting:
    /// a quit still saves the levels it measured.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static unlessTheDriveIsLeavingForWholeWork(): OpenOnTheDrive // throws while the drive is leaving
    /// ```
    pub(crate) fn unless_the_drive_is_leaving_for_whole_work() -> std::io::Result<OpenOnTheDrive> {
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        if crate::sweep_gate::SweepGate::shared().is_drive_leaving() {
            note_a_refusal();
            return Err(std::io::Error::other("the drive is being ejected"));
        }
        open.open += 1;
        return Ok(OpenOnTheDrive {
            file: false,
        });
    }

    /// Count a metadata look on the drive until it ends,
    /// unless the drive is leaving.
    /// It counts as open so the answer waits for it,
    /// and not as a file,
    /// because no song is being read.
    pub(crate) fn unless_the_drive_leaves_for_a_stamp() -> std::io::Result<OpenOnTheDrive> {
        // What: `count_open(false)` locks the count, refuses a leaving drive and counts this look as open,
        //       leaving the number of open files unchanged.
        // Why:      an eject must wait for a metadata look, but no song is being read during it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return countOpen(false);
        // ```
        return OpenOnTheDrive::count_open(false);
    }

    /// Count a folder listing of `folder`,
    /// unless its drive is leaving:
    /// an open folder keeps a drive busy like an open file.
    /// `None` means the caller waits and asks again;
    /// a listing is never refused,
    /// because a walk would take that for a folder with nothing in it.
    pub(crate) fn unless_held_still(folder: &Path) -> Option<OpenOnTheDrive> {
        // What: refuse to open any folder once a quit was asked for.
        // Why: the next folder of a walk must not start a listing in the drive's kernel work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (SweepGate.shared().isQuitting()) return undefined;
        // ```
        if crate::sweep_gate::SweepGate::shared().is_quitting() {
            return None;
        }
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `if let Some(root) = .. && ..` checks only when there is a leaving folder.
        if let Some(root) = open.leaving.as_ref()
            && folder.starts_with(root)
        {
            return None;
        }
        open.open += 1;
        return Some(OpenOnTheDrive {
            file: false,
        });
    }

    /// Count one more open file,
    /// for a test that holds one open.
    #[cfg(test)]
    pub(crate) fn new() -> OpenOnTheDrive {
        // What: `lock` waits for sole access; `unwrap_or_else(PoisonError::into_inner)` takes the number also
        // when another thread panicked while holding it.
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        open.open += 1;
        open.files += 1;
        #[cfg(test)]
        COUNTED_SO_FAR.fetch_add(1, Ordering::AcqRel);
        return OpenOnTheDrive {
            file: true,
        };
    }
}

/// Counting out.
impl Drop for OpenOnTheDrive {
    /// Count one file less and tell whoever waits.
    fn drop(&mut self) {
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        open.open -= 1;
        if self.file {
            open.files -= 1;
        }
        CLOSED_ONE.notify_all();
    }
}

/// Open no folder below `root` from now on,
/// or,
/// with `None`,
/// open them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdStillBelow(root?: string): void
/// ```
pub(crate) fn hold_still_below(root: Option<&Path>) {
    // What: `map` turns the borrowed path into an owned one to keep, when there is one.
    OPEN.lock().unwrap_or_else(PoisonError::into_inner).leaving = root.map(Path::to_path_buf);
}

/// Keep the count from changing while a test looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdTheCount(): Lock
/// ```
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn hold_the_count() -> impl Sized {
    return OPEN.lock().unwrap_or_else(PoisonError::into_inner);
}

/// How many files are open on the drive now.
pub(crate) fn open_now() -> usize {
    return OPEN.lock().unwrap_or_else(PoisonError::into_inner).open;
}

/// True while a file,
/// not only a folder listing,
/// is open on the drive.
/// A song held whole in memory has closed its file,
/// so it no longer reads the drive.
pub(crate) fn a_file_is_open() -> bool {
    return OPEN.lock().unwrap_or_else(PoisonError::into_inner).files > 0;
}

/// Sleep until no file is open,
/// for at most `wait`;
/// `true` when none is.
pub(crate) fn wait_until_none_is_open(wait: Duration) -> bool {
    let until: Instant = Instant::now() + wait;
    let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    while open.open > 0 {
        // What: `saturating_duration_since` is the time left, or zero.
        let left: Duration = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        // What: `wait_timeout` gives the lock up while asleep and takes it again; `.0` is the lock.
        open = CLOSED_ONE
            .wait_timeout(open, left)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
    return true;
}

/// How many refusals there have been.
/// A reading that saw this number change may be cut short,
/// so its result is not kept.
pub(crate) fn refusals() -> u64 {
    return REFUSED.load(Ordering::Acquire);
}

/// Note that a reading was ended by the eject.
pub(crate) fn note_a_refusal() {
    REFUSED.fetch_add(1, Ordering::AcqRel);
}

/// An error while the drive is being ejected,
/// nothing otherwise.
/// What:
///     `std::io::Result<()>` is "it went well,
/// with nothing to give back" or a reading error.
/// Why:
///     Every open and read of a background decoder asks here first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWhileTheDriveLeaves(): void // throws
/// ```
pub(crate) fn refuse_while_the_drive_leaves() -> std::io::Result<()> {
    // What: refuse every measuring open and read once a quit was asked for.
    // Why: the next piece, song, folder or header must not start in the drive's kernel work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (SweepGate.shared().isQuitting()) throw new Error("the player is quitting");
    // ```
    if crate::sweep_gate::SweepGate::shared().is_quitting() {
        // What: `Err` is the failure; `io::Error::other` builds one with words of our own.
        // Why: a quit is not a failed file, so no refusal is counted for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error("the player is quitting");
        // ```
        return Err(std::io::Error::other("the player is quitting"));
    }
    if !crate::sweep_gate::SweepGate::shared().is_drive_leaving() {
        // What: `Ok(())` is success with no value. Why: the drive stays, so reading goes on.
        return Ok(());
    }
    note_a_refusal();
    // What: `Err` is the failure; `io::Error::other` builds one with words of our own.
    return Err(std::io::Error::other("the drive is being ejected"));
}

/// A file on the drive that is counted while it is open.
/// What:
///     `<File>` is a type parameter:
/// whatever kind of file is wrapped.
///     `_open` is held only for what its `drop` does.
/// Why:
///     The background decoder and reading ahead each have their own kind of file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counted<File> = { file: File; open: OpenOnTheDrive };
/// ```
pub(crate) struct Counted<File> {
    /// The file itself.
    file: File,
    /// Counts this file.
    _open: OpenOnTheDrive,
}

/// Wrapping.
impl<File> Counted<File> {
    /// Open a file unless the drive is leaving.
    /// It is counted before the open and in one step with the look at the drive,
    /// so that an answer cannot be given between them.
    pub(crate) fn open(path: &std::path::Path) -> std::io::Result<Counted<std::fs::File>> {
        let counted = OpenOnTheDrive::unless_the_drive_leaves()?;
        // What: `?` hands a failed open on to the caller; the count is then dropped with `counted`.
        let file = std::fs::File::open(path)?;
        // What: `Ok` is success. Why: the file and its count travel together.
        return Ok(Counted {
            file,
            _open: counted,
        });
    }

    /// Count `file` for as long as it stays open.
    /// It stands for a file a test makes up:
    /// a real file goes through `open`,
    /// which counts it before it is opened.
    #[cfg(test)]
    pub(crate) fn new(file: File) -> Counted<File> {
        return Counted {
            file,
            _open: OpenOnTheDrive::new(),
        };
    }

}

/// The open file's own questions.
impl Counted<std::fs::File> {
    /// The open file's metadata,
    /// such as its length.
    pub(crate) fn metadata(&self) -> std::io::Result<std::fs::Metadata> {
        return self.file.metadata();
    }
}

/// Reading through to the file.
impl<File: Read> Read for Counted<File> {
    /// Refuse while the drive leaves,
    /// else read.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        // What: the trailing `?` hands the error on to the caller at once.
        refuse_while_the_drive_leaves()?;
        return self.file.read(buffer);
    }
}

/// Moving in the file.
impl<File: Seek> Seek for Counted<File> {
    /// A move reads nothing,
    /// so it is passed on.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.file.seek(position);
    }
}

/// What:
///     `MediaSource` is the decoder library's trait for a file it can read.
/// Why:
///     The counted file is handed to the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Counted implements MediaSource {}
/// ```
impl<File: symphonia::core::io::MediaSource> symphonia::core::io::MediaSource for Counted<File> {
    /// As the file says.
    fn is_seekable(&self) -> bool {
        return self.file.is_seekable();
    }

    /// As the file says.
    fn byte_len(&self) -> Option<u64> {
        return self.file.byte_len();
    }
}

/// What:
///     `Drive` is the reading-ahead package's trait for a file it reads pieces of.
/// Why:
///     A file being read ahead counts too.
///     It is not refused:
///     reading ahead is stopped as a whole instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Counted implements Drive {}
/// ```
impl<File: monochromatic_file_read_ahead::Drive> monochromatic_file_read_ahead::Drive
    for Counted<File>
{
    /// Refuses once a quit was asked for,
    /// else passes the stamp question on to the file.
    fn stamp(&mut self) -> std::io::Result<monochromatic_file_read_ahead::Stamp> {
        // What: the trailing `?` hands a quit's refusal on before the file is asked.
        // Why: a metadata read must not start after the quit was asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refuseWhileTheDriveLeaves();
        // ```
        refuse_while_the_drive_leaves()?;
        return self.file.stamp();
    }

    /// Refuses once a quit was asked for,
    /// else passes the piece question on to the file.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // What: the trailing `?` hands a quit's refusal on before the drive reads a piece.
        // Why: the next song read ahead must not start another piece after the quit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refuseWhileTheDriveLeaves();
        // ```
        refuse_while_the_drive_leaves()?;
        return self.file.read_at(offset, into);
    }
}

/// Unit tests of `files_on_the_drive`,
/// in the sidecar file `files_on_the_drive_tests.rs`.
#[cfg(test)]
#[path = "files_on_the_drive_tests.rs"]
mod tests;

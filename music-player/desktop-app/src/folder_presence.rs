//! Looks,
//! on a thread of its own,
//! whether the open folder is still there
//!
//! A look is a question to the drive,
//! and on a network share or a sleeping disk a question costs something,
//! so none is asked on a timer of this file's own.
//! The controller asks when something hints at a loss,
//! and at most once a minute while music plays (`controller_folder_gone.rs`).

/// Import the two path types.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one,
///     both from the standard library.
/// Why:
///     The thread keeps its own copy of the folder's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the counter threads can share.
/// What:
///     `AtomicUsize` is a whole number that several threads may add to without a lock,
///     and `Ordering` says what else they see in step with it.
/// Why:
///     The tests count how often the drive was asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let looks: number = 0;
/// ```
#[cfg(test)]
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import the channel that carries the news between threads.
/// What:
///     `mpsc` is the standard library's queue with a `Sender` half and a `Receiver` half.
/// Why:
///     The looking thread says once that the folder is gone,
///     and learns through a second queue that nobody waits any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
/// Import the shared pointer and the write-once cell.
/// What:
///     `Arc` lets several threads own one value,
///     and `OnceLock` is a box that can be filled a single time and then only read.
/// Why:
///     The looking thread learns which drive the folder is on,
///     and the thread that lists the folder reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let device: number | undefined; // shared by reference, TS has one thread
/// ```
use std::sync::{
    Arc,
    OnceLock,
};
/// Import threads.
/// What:
///     `std::thread` starts operating system threads and names the handle that wakes one.
/// Why:
///     A question to a drive can stay unanswered for minutes,
///     and the thread that feeds the audio must not be the one that waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    Thread,
};
/// Which drive an entry lies on,
/// as the number the system gives its file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deviceOf = (stats: Stats): number | undefined => stats.dev;
/// ```
// What:     `#[cfg(unix)]` compiles the next item only for Linux and macOS.
// Why:      Only they number file systems in the standard library.
#[cfg(unix)]
fn device_of(metadata: &std::fs::Metadata) -> Option<u64> {
    // What:     `MetadataExt` is the trait that adds `dev()` to the metadata; importing it makes the method visible.
    // Why:      A mount point left behind by an unmounted drive lies on another file system.
    // In TS you'd write (pseudocode):
    // ```ts
    // return stats.dev;
    // ```
    /// The trait that gives metadata its drive number.
    use std::os::unix::fs::MetadataExt;
    return Some(metadata.dev());
}

/// Windows gives no such number here:
/// a detached drive takes its letter and the folder with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deviceOf = (): undefined => undefined;
/// ```
#[cfg(not(unix))]
fn device_of(_metadata: &std::fs::Metadata) -> Option<u64> {
    return None;
}

/// Whether the opened folder `root` is no longer there.
/// It is gone when its entry does not answer or is no folder,
/// and when it is empty and lies on another drive than `device`,
/// which is what an unmounted drive leaves at its mount point.
/// A folder the person emptied stays on its drive and is not gone.
/// A folder that may not be read is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isGone(root: string, device: number | undefined): boolean
/// ```
pub(crate) fn is_gone(
    root: &Path,
    device: Option<u64>,
) -> bool {
    // What: count these looks and answer not gone while the drive is leaving.
    // Why: a refused or racing look must not read as an unmounted folder.
    let Some(_presence_open) = crate::files_on_the_drive::OpenOnTheDrive::unless_held_still(root)
    else {
        return false;
    };
    // What:     `match` on the answer of `metadata`: `Ok` carries the entry, `Err` the refusal.
    // Why:      A missing entry and a dead mount both answer `Err`.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stats = statSync(root); } catch (error) { return error.code !== 'EACCES'; }
    // ```
    let metadata: std::fs::Metadata = match std::fs::metadata(root) {
        Ok(metadata) => metadata,
        Err(error) => {
            tracing::debug!(?error, root = %root.display(), "the opened folder does not answer as a folder");
            return error.kind() != std::io::ErrorKind::PermissionDenied;
        }
    };
    if !metadata.is_dir() {
        return true;
    }
    // What:     `device.is_some() && device_of(..) != device` compares two optional numbers.
    // Why:      Only a folder that moved to another file system is asked whether it is empty.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (device === undefined || stats.dev === device) return false;
    // ```
    if device.is_none() || device_of(&metadata) == device {
        return false;
    }
    // What:     `read_dir` lists lazily; `.next()` asks for the first entry, `None` when there is none.
    // Why:      One entry is enough to know the folder is not the empty mount point.
    // In TS you'd write (pseudocode):
    // ```ts
    // return opendirSync(root).readSync() === null;
    // ```
    match std::fs::read_dir(root) {
        Ok(mut entries) => return entries.next().is_none(),
        Err(error) => {
            tracing::debug!(?error, root = %root.display(), "the opened folder could not be listed");
            return false;
        }
    }
}

/// The thread that looks at one open folder when asked.
/// Dropping it ends the thread after the look it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderPresence { look(): void; answer(): boolean | undefined }
/// ```
pub(crate) struct FolderPresence {
    /// Each message asks for one look.
    /// Closing it,
    /// by dropping this,
    /// ends the thread.
    asks: Sender<()>,
    /// One answer for each look:
    /// whether the folder has gone.
    answers: Receiver<bool>,
    /// The drive the folder was on when it was first seen.
    device: Arc<OnceLock<u64>>,
    /// How many looks have been made.
    #[cfg(test)]
    looks: Arc<AtomicUsize>,
    /// Whether a look is out.
    looking: bool,
    /// Whether something hinted at a loss after that look was asked for,
    /// so that its answer may be older than the hint.
    look_once_more: bool,
}

/// The methods of the thread's owner.
impl FolderPresence {
    /// Start the thread for `root` and ask for the first look,
    /// which notes the drive the folder is on;
    /// `wake` is woken at each answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(root: string, wake: Thread): FolderPresence
    /// ```
    pub(crate) fn start(
        root: PathBuf,
        wake: Thread,
    ) -> FolderPresence {
        // What:     `mpsc::channel()` makes the two ends of a queue.
        // Why:      One carries the questions to the thread, one the answers back.
        // In TS you'd write (pseudocode):
        // ```ts
        // const { port1, port2 } = new MessageChannel();
        // ```
        let (asks, asked) = mpsc::channel::<()>();
        let (answers_out, answers) = mpsc::channel::<bool>();
        let device: Arc<OnceLock<u64>> = Arc::new(OnceLock::new());
        #[cfg(test)]
        let looks: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        // What:     `Arc::clone` gives the new thread its own handle on the same value.
        // Why:      The thread fills them and this thread's owner reads them.
        // In TS you'd write (pseudocode):
        // ```ts
        // const seenDevice = device;
        // ```
        let seen_device: Arc<OnceLock<u64>> = Arc::clone(&device);
        #[cfg(test)]
        let made: Arc<AtomicUsize> = Arc::clone(&looks);
        // What:     `thread::spawn(move || ...)` runs the closure on a new thread, which takes its values with it.
        // Why:      A look may never return.
        // Gotcha:   Nothing joins this thread: a join would wait for the drive.
        // In TS you'd write (pseudocode):
        // ```ts
        // new Worker(lookWhenAsked);
        // ```
        thread::spawn(move || {
            // What:     `for () in asked` waits for each message and ends when the sender is dropped.
            // Why:      The thread asks the drive only when told to.
            // In TS you'd write (pseudocode):
            // ```ts
            // for await (const _ of asked) { ... }
            // ```
            for () in asked {
                #[cfg(test)]
                made.fetch_add(1, Ordering::Release);
                let gone: bool = is_gone(&root, seen_device.get().copied());
                // A folder already gone at the first look went between being opened and being looked at:
                // a folder that was never there is waited for before anything watches it.
                if !gone
                    && seen_device.get().is_none()
                    && let Ok(metadata) = std::fs::metadata(&root)
                    && let Some(number) = device_of(&metadata)
                {
                    // What:     `set` fills the cell; it answers `Err` when already full, which cannot happen here.
                    // Why:      Later looks compare with the first.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // device ??= number;
                    // ```
                    let _already = seen_device.set(number);
                }
                if answers_out.send(gone).is_err() {
                    return;
                }
                wake.unpark();
            }
        });
        let mut presence: FolderPresence = FolderPresence {
            asks,
            answers,
            device,
            #[cfg(test)]
            looks,
            looking: false,
            look_once_more: false,
        };
        presence.look();
        return presence;
    }

    /// Ask for a look,
    /// without waiting for it.
    /// While one is out no second is piled on it;
    /// it is asked once that one has answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// look(): void
    /// ```
    pub(crate) fn look(&mut self) {
        if self.looking {
            self.look_once_more = true;
            return;
        }
        // `send` fails only when the thread has ended, and then there is nobody to answer.
        self.looking = self.asks.send(()).is_ok();
    }

    /// Whether the folder has gone,
    /// when a look has answered since the last call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answer(): boolean | undefined
    /// ```
    pub(crate) fn answer(&mut self) -> Option<bool> {
        // What:     `let Ok(gone) = ... else` leaves when no message waits.
        // Why:      The engine thread must go on feeding the audio.
        // In TS you'd write (pseudocode):
        // ```ts
        // const gone = queue.shift(); if (gone === undefined) return undefined;
        // ```
        let Ok(gone) = self.answers.try_recv() else {
            return None;
        };
        self.looking = false;
        if self.look_once_more {
            self.look_once_more = false;
            // An older answer of "there" does not count; "gone" does.
            if !gone {
                self.look();
                return None;
            }
        }
        return Some(gone);
    }

    /// Whether an answer is still to come.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isLooking(): boolean
    /// ```
    #[cfg(test)]
    pub(crate) fn is_looking(&self) -> bool {
        return self.looking;
    }

    /// How many looks the thread has made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// looksMade(): number
    /// ```
    #[cfg(test)]
    pub(crate) fn looks_made(&self) -> usize {
        return self.looks.load(Ordering::Acquire);
    }

    /// The drive the folder was first seen on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// device(): number | undefined
    /// ```
    pub(crate) fn device(&self) -> Option<u64> {
        return self.device.get().copied();
    }
}

/// Tests of what counts as gone.
#[cfg(test)]
#[path = "folder_presence_tests.rs"]
mod tests;

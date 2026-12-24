//! Watches,
//! on a thread of its own,
//! that the open folder is still there
//!
//! A renamed folder and a detached drive do not always send the watcher anything
//! (Windows tells nothing of a rename of the watched folder itself),
//! so one thread looks at the folder's own entry,
//! no more often than the waiting at a start looks for a folder that is away.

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
    RecvTimeoutError,
    Sender,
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
/// Import the length of time.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The rest between two looks is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const restMs: number = 3000;
/// ```
use std::time::Duration;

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
    return Some(metadata.dev())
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
    return None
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
            return error.kind() != std::io::ErrorKind::PermissionDenied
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
            return false
        }
    }
}

/// One watch over one open folder.
/// Dropping it ends the looking thread after the look it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderPresence { device?: number; hasGone(): boolean }
/// ```
pub(crate) struct FolderPresence {
    /// Holds one message once the folder was seen and then found gone.
    gone: Receiver<()>,
    /// The drive the folder was on when it was first seen.
    device: Arc<OnceLock<u64>>,
    /// Never sent on:
    /// the looking thread sees it closed when this watch is dropped.
    _wanted: Sender<()>,
}

/// The methods of a watch.
impl FolderPresence {
    /// Start looking at `root`,
    /// waking `wake` when it has gone.
    /// A path that is not a folder at the first look is not watched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(root: string, lookAgainAfter: number, wake: Thread): FolderPresence
    /// ```
    pub(crate) fn start(
        root: PathBuf,
        look_again_after: Duration,
        wake: Thread,
    ) -> FolderPresence {
        // What:     `mpsc::channel()` makes the two ends of a queue.
        // Why:      One carries the news out, one only says by being closed that nobody waits.
        // In TS you'd write (pseudocode):
        // ```ts
        // const { port1, port2 } = new MessageChannel();
        // ```
        let (gone_out, gone) = mpsc::channel::<()>();
        let (wanted, still_wanted) = mpsc::channel::<()>();
        let device: Arc<OnceLock<u64>> = Arc::new(OnceLock::new());
        // What:     `Arc::clone` gives the new thread its own handle on the same cell.
        // Why:      The thread fills it and this thread's owner reads it.
        // In TS you'd write (pseudocode):
        // ```ts
        // const seenDevice = device;
        // ```
        let seen_device: Arc<OnceLock<u64>> = Arc::clone(&device);
        // What:     `thread::spawn(move || ...)` runs the closure on a new thread, which takes its values with it.
        // Why:      A look may never return.
        // Gotcha:   Nothing joins this thread: a join would wait for the drive.
        // In TS you'd write (pseudocode):
        // ```ts
        // new Worker(lookUntilGone);
        // ```
        thread::spawn(move || {
            // Only a folder that was once seen can go.
            let mut seen: bool = false;
            loop {
                if is_gone(&root, seen_device.get().copied()) {
                    if seen && gone_out.send(()).is_ok() {
                        wake.unpark();
                    }
                    return;
                }
                if !seen {
                    if let Ok(metadata) = std::fs::metadata(&root) && let Some(number) = device_of(&metadata) {
                        // What:     `set` fills the cell; it answers `Err` when already full, which cannot happen here.
                        // Why:      Later looks compare with the first.
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // device ??= number;
                        // ```
                        let _already = seen_device.set(number);
                    }
                    seen = true;
                }
                // Rest, and end at once when the watch is dropped.
                if still_wanted.recv_timeout(look_again_after) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        });
        return FolderPresence {
            gone,
            device,
            _wanted: wanted,
        }
    }

    /// Whether the folder has gone since the watch began,
    /// without waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasGone(): boolean
    /// ```
    pub(crate) fn has_gone(&self) -> bool {
        // What:     `try_recv` takes a waiting message or says at once that there is none.
        // Why:      The engine thread must go on feeding the audio.
        // In TS you'd write (pseudocode):
        // ```ts
        // return queue.shift() !== undefined;
        // ```
        return self.gone.try_recv().is_ok()
    }

    /// The drive the folder was first seen on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// device(): number | undefined
    /// ```
    pub(crate) fn device(&self) -> Option<u64> {
        return self.device.get().copied()
    }
}

/// Tests of what counts as gone.
#[cfg(test)]
#[path = "folder_presence_tests.rs"]
mod tests;

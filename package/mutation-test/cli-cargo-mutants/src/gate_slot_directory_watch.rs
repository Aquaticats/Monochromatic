//! What:
//!  A first-change watch on the slot directory so a waiting gate wakes when a slot is released.
//! Why:
//!  The watch is started before the caller looks at the directory,
//!  so a release between the look and the wait is not lost;
//!  the bounded re-check remains the fallback for a holder that was killed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { watchDirectoryChanges, type DirectoryWatch } from './directory-watch.ts';
//! ```

/// Import rustix inotify creation,
/// watching and flags.
use rustix::fs::inotify::{
    self,
    CreateFlags,
    WatchFlags,
};
/// Import future boxing for the object-safe watch trait.
use std::future::Future;
/// Import the owned descriptor type.
use std::os::fd::OwnedFd;
/// Import pinning for the boxed future.
use std::pin::Pin;
/// Import the tokio descriptor readiness wrapper.
use tokio::io::unix::AsyncFd;

/// What:
///  A watch on one directory that settles on the first change.
/// Why:
///  The waiting loop needs a future for the next change and a way to stop watching after each look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectoryWatch = { readonly changed: Promise<void>; close(): void };
/// ```
pub trait DirectoryWatch: Send {
    /// What:
    ///  Waits for the first change,
    ///  staying pending when the directory cannot be watched or was closed.
    /// Why:
    ///  The caller races this future against the bounded re-check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await watch.changed;
    /// ```
    fn changed(&mut self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;

    /// What:
    ///  Stops watching the directory.
    /// Why:
    ///  Only one watch may stay open while a long wait looks again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watch.close();
    /// ```
    fn close(&mut self);
}

/// What:
///  A watch on a directory that the kernel cannot watch.
/// Why:
///  An unwatchable directory still lets the bounded re-check decide the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { changed: new Promise(() => {}), close: () => {} };
/// ```
struct UnwatchableDirectory;

/// What:
///  The fallback watch whose change never settles.
/// Why:
///  It matches TypeScript's closeNothing path when Node's watcher cannot start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const close = closeNothing;
/// ```
impl DirectoryWatch for UnwatchableDirectory {
    /// Returns a future that never resolves.
    fn changed(&mut self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        return Box::pin(std::future::pending::<()>());
    }

    /// Stops nothing because no watch started.
    fn close(&mut self) {}
}

/// What:
///  An inotify watch held by the tokio runtime's descriptor reactor.
/// Why:
///  Readiness wakes the waiting loop at once without blocking a thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watcher = fs.watch(directory, { persistent: false }, onChange);
/// ```
struct InotifyDirectoryWatch {
    /// The inotify descriptor registered for readiness.
    descriptor: AsyncFd<OwnedFd>,
}

/// What:
///  Wakes on the first inotify readiness event.
/// Why:
///  The caller only needs to know that something in the directory changed and then looks again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await watch.changed;
/// ```
impl DirectoryWatch for InotifyDirectoryWatch {
    /// Awaits readability of the inotify descriptor.
    fn changed(&mut self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        return Box::pin(async move {
            let _ready = self.descriptor.readable().await;
        });
    }

    /// Dropping the watch closes the descriptor;
    /// nothing else is needed here.
    fn close(&mut self) {}
}

/// What:
///  Starts watching a directory for the first change.
/// Why:
///  The wait loop creates one watch before each look and closes it after the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using watch = watchDirectoryChanges(directory);
/// ```
pub fn watch_directory_changes(directory: &str) -> Box<dyn DirectoryWatch> {
    // What: Create a non-blocking close-on-exec inotify descriptor.
    // Why: Readiness is awaited through tokio rather than blocking the thread.
    let created = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC);
    let descriptor: OwnedFd = match created {
        Ok(found) => found,
        Err(error) => {
            tracing::warn!(
                tag = "gateSlotWatch",
                message = format!(
                    "{directory} cannot be watched ({error}); the bounded re-check decides instead."
                )
                .as_str(),
            );
            return Box::new(UnwatchableDirectory);
        }
    };
    // What: Watch every event on the directory path.
    // Why: A release or claim publication writes and renames entries there.
    let watched = inotify::add_watch(&descriptor, directory, WatchFlags::ALL_EVENTS);
    if let Err(error) = watched {
        tracing::warn!(
            tag = "gateSlotWatch",
            message = format!(
                "{directory} cannot be watched ({error}); the bounded re-check decides instead."
            )
            .as_str(),
        );
        return Box::new(UnwatchableDirectory);
    }
    // What: Register the descriptor with tokio's reactor.
    // Why: The changed future awaits readiness without blocking a worker thread.
    // SAFETY: The owned descriptor stays open inside the AsyncFd for its whole life.
    let registered = unsafe { AsyncFd::<OwnedFd>::register(descriptor) };
    return match registered {
        Ok(found) => Box::new(InotifyDirectoryWatch {
            descriptor: found,
        }),
        Err(error) => {
            tracing::warn!(
                tag = "gateSlotWatch",
                message = format!(
                    "{directory} cannot be watched ({error}); the bounded re-check decides instead."
                )
                .as_str(),
            );
            Box::new(UnwatchableDirectory)
        }
    };
}

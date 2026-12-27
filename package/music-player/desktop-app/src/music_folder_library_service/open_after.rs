//! Opening a library after the worker before it has stopped,
//! without making the caller wait.

/// Import the parent's names.
/// What:
///     `use super::*` brings the handle's type,
/// the request and the thread.
/// Why:
///     This is another `impl MusicFolderLibrary` block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parent from './musicFolderLibraryService';
/// ```
use super::*;

/// What:
///     `impl MusicFolderLibrary` adds a method to the handle from this file.
/// Why:
///     Switching libraries is its own job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // One more static method of class MusicFolderLibrary.
/// ```
impl MusicFolderLibrary {
    /// Open like `open`,
    /// after the worker given has stopped,
    /// without making the caller wait.
    /// What:
    ///     `Option<MusicFolderLibrary>` is the old handle or nothing;
    /// the new thread drops it first.
    /// Why:
    ///     Dropping waits for the old thread,
    /// and its writer lock must be free before the next opening.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openAfter(request: OpenRequest, previous?: MusicFolderLibrary): MusicFolderLibrary
    /// ```
    pub(crate) fn open_after(
        request: OpenRequest,
        wake: thread::Thread,
        previous: Option<MusicFolderLibrary>,
    ) -> MusicFolderLibrary {
        drop(previous);
        // `#[cfg(test)] None` passes the test hooks' argument only in a test build.
        return Self::start(
            request,
            wake,
            None,
            #[cfg(test)]
            None,
        );
    }

    /// Test constructor with callbacks run on the worker thread.
    #[cfg(test)]
    pub(crate) fn open_with_hooks(
        request: OpenRequest,
        wake: thread::Thread,
        hooks: Arc<DesktopTestHooks>,
        previous: Option<MusicFolderLibrary>,
    ) -> MusicFolderLibrary {
        return Self::start(request, wake, previous, Some(hooks));
    }
}

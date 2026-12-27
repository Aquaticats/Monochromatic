//! Worker start and path helpers for the cached music-folder start.
//!
//! What:
//! `worker` holds the small controller methods that pick cache paths,
//! start the folder worker,
//! and release the previous worker.
//! Why:
//! the sibling start file stays under the code-line limit.

/// Import the parent module's names so this child can extend `Controller`.
use super::*;

/// Worker start and path methods of `Controller`.
impl Controller {
    /// The app config folder and home folder for the cache,
    /// or test paths.
    pub(crate) fn cache_paths(&self) -> Option<(PathBuf, PathBuf)> {
        #[cfg(test)]
        {
            return self.music_folder_test_paths.clone();
        }
        #[cfg(not(test))]
        {
            let app: PathBuf = crate::identity::config_dir()?;
            let home: PathBuf = directories::BaseDirs::new()?.home_dir().to_path_buf();
            return Some((app, home));
        }
    }

    /// Start the worker for one folder and return its handle,
    /// never waiting.
    pub(crate) fn start_worker(
        &self,
        request: OpenRequest,
        wake: Thread,
        previous: Option<MusicFolderLibrary>,
    ) -> MusicFolderLibrary {
        #[cfg(test)]
        if let Some(hooks) = self.music_folder_test_hooks.as_ref() {
            return MusicFolderLibrary::open_with_hooks(request, wake, Arc::clone(hooks), previous);
        }
        return MusicFolderLibrary::open_after(request, wake, previous);
    }

    /// Take the old worker away from the controller.
    /// What:
    ///     `Option<MusicFolderLibrary>` is the old handle,
    /// or nothing.
    /// Why:
    ///     Dropping it waits for its thread,
    /// which may be writing to a slow drive,
    ///     so the next worker drops it on its own thread before it opens:
    ///     the controller does not wait,
    /// and the writer lock is still free by then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// releaseWorker(): MusicFolderLibrary | undefined
    /// ```
    pub(crate) fn release_worker(&mut self) -> Option<MusicFolderLibrary> {
        self.music_folder_start
            .look_abandoned
            .store(true, std::sync::atomic::Ordering::Release);
        self.music_folder_start.look = None;
        // `take()` moves the handle out and leaves nothing behind.
        return self.music_folder_start.library.take();
    }
}

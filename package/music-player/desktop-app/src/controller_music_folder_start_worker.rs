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
    ) -> MusicFolderLibrary {
        #[cfg(test)]
        if let Some(hooks) = self.music_folder_test_hooks.as_ref() {
            return MusicFolderLibrary::open_with_hooks(request, wake, Arc::clone(hooks));
        }
        return MusicFolderLibrary::open(request, wake);
    }

    /// Stop the old worker bounded before the next one opens so its writer lock is free.
    /// Why:
    /// opening another library must use the same installation number and its own facts file.
    pub(crate) fn release_worker(
        &mut self,
    ) {
        self.music_folder_start.look = None;
        self.music_folder_start.known_level_paths.clear();
        if let Ok(mut facts) = self.music_folder_start.known_facts.lock() {
            facts.clear();
        }
        if let Some(old) = self.music_folder_start.library.take() {
            drop(old);
        }
    }
}

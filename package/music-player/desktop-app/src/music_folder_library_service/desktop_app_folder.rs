//! Real-folder implementation of the shared app-folder trait.

/// Import the desktop writer-number lock and note path helper.
use crate::music_folder_cache::{
    HeldWriterNumber,
    hold_writer_number,
    own_write_state_path,
};
/// Import the atomic replacement writer already used for small app-folder records.
use crate::session::replace_file;
/// Import path and I/O types.
use std::io;
/// What:
/// imports `std::path::PathBuf` so desktop app folder can reach the shared types and helpers it names.
use std::path::PathBuf;
/// Import the shared notes and writer-number trait.
use truepeak_core::music_folder_library::AppFolder;

/// The app's own config folder and the held writer number.
/// What:
/// `DesktopAppFolder` stores notes under deterministic app-folder paths and holds the number's lock.
/// Why:
/// desktop joins the shared rules with the existing writer-number lock and atomic file replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DesktopAppFolder implements AppFolder { constructor(appFolder: string, libraryKey: string, held: HeldWriterNumber) {} }
/// ```
pub(crate) struct DesktopAppFolder {
    /// The app's own folder under the config directory.
    pub(crate) app_folder: PathBuf,
    /// The cache-folder path that keys this library's notes.
    pub(crate) library_key: PathBuf,
    /// The key of the folder's path,
    /// under which the note lies when the library had no mark yet.
    pub(crate) path_key: PathBuf,
    /// The open locked writer-number file for this running copy.
    pub(crate) held: HeldWriterNumber,
}

/// What:
/// the methods of `impl DesktopAppFolder` used while desktop app folder runs.
impl DesktopAppFolder {
    /// What:
    /// `fn note_path(&self, key: &str) -> PathBuf` names one note's file of this running copy in the app folder.
    /// Why:
    /// two copies hold two numbers and write two files,
    /// so a note about one of them must not stand where the other reads its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const notePath = (key) => ownWriteStatePath(appFolder, libraryKey, `${writerNumber}-${key}`);
    /// ```
    fn note_path(
        &self,
        key: &str,
    ) -> PathBuf {
        let number: u64 = self.held.number();
        let numbered: String = format!("{number:016x}-{key}");
        return own_write_state_path(&self.app_folder, &self.library_key, &numbered);
    }

    /// Where a note written without a number lies:
    /// under the library's mark,
    /// or under the folder's path when the library had no mark yet.
    fn unnumbered_paths(
        &self,
        key: &str,
    ) -> [PathBuf; 2] {
        return [
            own_write_state_path(&self.app_folder, &self.library_key, key),
            own_write_state_path(&self.app_folder, &self.path_key, key),
        ];
    }

    /// Where a note of this copy may lie,
    /// the one to believe first.
    fn note_paths(
        &self,
        key: &str,
    ) -> [PathBuf; 4] {
        let number: u64 = self.held.number();
        let numbered: String = format!("{number:016x}-{key}");
        let [under_the_mark, under_the_path] = self.unnumbered_paths(key);
        // A library first opened empty had no mark, and its note lies under its path until the next write.
        return [
            self.note_path(key),
            own_write_state_path(&self.app_folder, &self.path_key, &numbered),
            under_the_mark,
            under_the_path,
        ];
    }
}

/// What:
/// the methods of `DesktopAppFolder` used while desktop app folder runs.
impl AppFolder for DesktopAppFolder {
    /// Read one note,
    /// answering absent when its file does not exist.
    fn read_note(
        &self,
        key: &str,
    ) -> io::Result<Option<Vec<u8>>> {
        for note in self.note_paths(key) {
            // `match` picks by the outcome: the bytes, "no such file", or a real failure.
            match std::fs::read(&note) {
                Ok(bytes) => return Ok(Some(bytes)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        return Ok(None);
    }

    /// Replace one note whole through the atomic writer.
    fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        let path = self.note_path(key);
        std::fs::create_dir_all(&self.app_folder)?;
        return replace_file(&path, bytes);
    }

    /// Remove one note,
    /// accepting an already absent note.
    fn delete_note(
        &self,
        key: &str,
    ) -> io::Result<()> {
        // A note left without a number would be read again once the numbered one is gone.
        for note in self.note_paths(key) {
            match std::fs::remove_file(&note) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        return Ok(());
    }

    /// Return the writer number the held lock carries.
    fn writer_number(&self) -> u64 {
        return self.held.number();
    }

    /// Lock a second writer number while the old lock is still held.
    fn take_new_writer_number(&mut self) -> io::Result<u64> {
        let replacement = hold_writer_number(&self.app_folder)?;
        let number = replacement.number();
        self.held = replacement;
        return Ok(number);
    }
}

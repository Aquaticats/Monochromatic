//! The display paths of the queue's tracks,
//! relative to the opened folder.

/// Import the queue type these methods extend.
use super::Queue;

/// The display paths of the queue.
impl Queue {
    /// What:
    ///      `pub fn display_paths(&self) -> Vec<String>` returns owned display strings in load order:
    ///  each track's path relative to the queue's common root (e.g.
    ///           `Artist/Album/01.flac`,
    ///  or just `01.flac` when the whole queue is one folder).
    /// Why:
    ///       The UI shows the folder a track lives in,
    ///  not just its filename,
    ///  so pagination can group by folder;
    ///  the absolute prefix is stripped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// displayPaths(): string[] { return relativeDisplayPaths(this.tracks); }
    /// ```
    pub fn display_paths(&self) -> Vec<String> {
        // What:     `crate::relpath::relative_display_paths(&self.tracks)`. Call the pure
        //           path helper. `crate::` means "from this package's root"; `&self.tracks`
        //           lends the `Vec<PathBuf>` (which coerces to the `&[PathBuf]` slice the
        //           helper takes) read-only. Tail expression -> return.
        // Why:      One source of truth for the common-prefix stripping, reused and
        //           unit-tested in the `relpath` module.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return relativeDisplayPaths(this.tracks);
        // ```
        if self.index.names_are_file_names {
            let mut names: Vec<String> = Vec::with_capacity(self.tracks.len());
            for path in self.tracks.iter() {
                names.push(crate::relpath::song_file_name(path));
            }
            return names;
        }
        return crate::relpath::relative_display_paths_in(
            &self.tracks,
            self.display_root.as_deref(),
        );
    }
}

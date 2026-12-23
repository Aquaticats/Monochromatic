//! The questions the refresh planner asks the disk,
//! behind a trait so a test can answer them without a real library.
//!
//! What:
//! `Disk` answers what one path is,
//! what a folder holds directly,
//! and which tracks a whole subtree holds in queue order;
//! `RealDisk` answers from the file system with the same rules as the folder walk.
//! Why:
//! the planner must be tested with a million tracks,
//! and a million files on disk are too slow to create in the normal suite;
//! the trait lets the large test answer from memory while the small tests use real files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface Disk { kind(path: string): EntryKind; entries(folder: string): [string, EntryKind][]; walk(folder: string): string[]; }
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports two path types:
/// `Path`,
/// a borrowed read-only view of a path,
/// and `PathBuf`,
/// an owned and growable path.
/// Siblings:
/// `&str` and `String` are the text-only counterparts,
/// which cannot hold file names that are not valid UTF-8.
/// Why:
/// the trait methods look at paths they are given (`&Path`) and hand back paths they found (`PathBuf`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are plain strings in TypeScript; there is no Path or PathBuf to import.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import interior mutability and the map that records each file's size and time as the disk read it.
use std::cell::RefCell;
/// Import the hash map that stores the observed file stamps by path.
use std::collections::HashMap;

/// What:
/// `use crate::playback::is_audio_file;` imports the audio-extension test from `src/playback.rs`.
/// `crate::` means "from the root of this crate".
/// Why:
/// a file is a track only if its extension is in the audio allowlist,
/// which the folder walk also uses,
/// so both agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAudioFile } from "./playback";
/// ```
use crate::playback::is_audio_file;

/// What:
/// `pub(crate) enum EntryKind { Missing, Folder, Track, Other }` is a fixed set of four named cases,
/// a tagged union
/// whose cases carry no data.
/// `pub(crate)` makes it visible inside this crate only (siblings:
/// plain `pub` reaches other crates;
/// no keyword is private to the file).
/// `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` asks the compiler to write five standard abilities:
/// `Clone` and `Copy` (a value is duplicated by copying bits,
/// so passing it never uses it up),
/// `Debug` (printing with `{:?}`),
/// and `PartialEq` and `Eq` (comparing with `==`).
/// Why:
/// the queue lists audio files;
/// a folder leads to more of them,
/// and anything else (a missing path,
/// a text file,
/// a sidecar) is not listed.
/// Deriving `Copy` makes the value behave like a number:
/// the callers compare and pass it freely.
/// Gotcha:
/// without `PartialEq`,
/// `kind == EntryKind::Other` would not compile;
/// Rust never gives `==` to a type for free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryKind = "Missing" | "Folder" | "Track" | "Other";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntryKind {
    /// What:
    /// `Missing,` is the case with nothing at the path.
    /// A bare name with a comma is a case that carries no data.
    /// Why:
    /// a path the watcher named that is gone is a removal for the queue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Missing"
    /// ```
    Missing,
    /// What:
    /// `Folder,` is the case of a folder.
    /// Why:
    /// a folder leads to more tracks,
    /// so the queue reads inside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Folder"
    /// ```
    Folder,
    /// What:
    /// `Track,` is the case of an audio file the queue lists.
    /// Why:
    /// it is the only case that becomes a row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Track"
    /// ```
    Track,
    /// What:
    /// `Other,` is the case of anything the queue does not list (a text file,
    /// a cover image,
    /// a socket).
    /// Why:
    /// such entries are ignored instead of being treated as errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Other"
    /// ```
    Other,
}

/// What:
/// `pub(crate) trait Disk { kind, entries, walk }` declares an interface:
/// a list of method signatures that any type may implement.
/// A `trait` is the closest thing Rust has to a TypeScript `interface`,
/// and a type opts in with a separate `impl Trait for Type` block.
/// Why:
/// see the module description;
/// the planner takes any `Disk`,
/// so a test can pass an in-memory one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Disk { kind(path: string): EntryKind; entries(folder: string): [string, EntryKind][]; walk(folder: string): string[]; }
/// ```
pub(crate) trait Disk {
    /// What:
    /// `fn kind(&self, path: &Path) -> EntryKind;` is a method signature with no body (the `;` ends it).
    /// `&self` is a read-only borrow of the object the method is called on;
    /// `&Path` is a read-only borrow of the argument;
    /// `-> EntryKind` is the return type.
    /// Why:
    /// what a path is right now decides whether the queue removes,
    /// adds or looks at it again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind(path: string): EntryKind;
    /// ```
    fn kind(
        &self,
        path: &Path,
    ) -> EntryKind;
    /// What:
    /// `fn entries(&self, folder: &Path) -> Vec<(PathBuf, EntryKind)>;` is a signature that answers a growable list of
    /// pairs.
    /// `Vec<T>` is an owned,
    /// growable list (siblings:
    /// `&[T]` is a borrowed view of one,
    /// and `[T; N]` is a fixed-size array);
    /// `(PathBuf, EntryKind)` is a tuple,
    /// a fixed pair like TypeScript's `[string, EntryKind]`.
    /// Why:
    /// a folder event is answered by the folder's own entries;
    /// a `Vec` is returned,
    /// not a slice,
    /// because the list is built here and the caller keeps it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entries(folder: string): [string, EntryKind][];
    /// ```
    fn entries(
        &self,
        folder: &Path,
    ) -> Vec<(PathBuf, EntryKind)>;
    /// What:
    /// `fn walk(&self, folder: &Path) -> Vec<PathBuf>;` is a signature that answers an owned list of paths.
    /// Why:
    /// every track under a new or recreated folder,
    /// in queue order,
    /// so it can be compared with nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(folder: string): string[];
    /// ```
    fn walk(
        &self,
        folder: &Path,
    ) -> Vec<PathBuf>;
}

/// What:
/// `fn collect_entries(listing, folder, disk) -> Vec<(PathBuf, EntryKind)>`
/// visits the entries of one folder listing and keeps its tracks and folders.
/// An entry the iterator reports as an error,
/// or whose type cannot be read,
/// is logged at warn and skipped.
/// Why:
/// the planner compares a folder's readable entries with the queue,
/// and a dropped entry with no log line would make a refresh look correct while it silently lost a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectEntries(listing, folder, disk) {
///   const found = [];
///   for (const result of listing) {
///     if (result.error) { logger.warn({ dir: folder, error: result.error }, "cannot read an entry of a changed folder"); continue; }
///     const path = result.value.path();
///     const kind = entryKindFor(disk, path, result.value.fileType);
///     if (kind === "Track" || kind === "Folder") found.push([path, kind]);
///   }
///   return found;
/// }
/// ```
fn collect_entries(
    listing: impl Iterator<Item = std::io::Result<std::fs::DirEntry>>,
    folder: &Path,
    disk: &dyn Disk,
) -> Vec<(PathBuf, EntryKind)> {
    let mut found: Vec<(PathBuf, EntryKind)> = Vec::new();
    for result in listing {
        // What:     `let entry = match result { Ok(entry) => entry, Err(error) => { ...; continue; } };`.
        //           A listing entry that failed is logged with the folder and error, then skipped.
        // Why:      a refresh must not lose an entry without a warning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result.error) { logger.warn({ dir: folder, error: result.error }, "cannot read an entry of a changed folder"); continue; }
        // ```
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                tracing::warn!(
                    dir = %folder.display(),
                    error = %error,
                    "cannot read an entry of a changed folder"
                );
                continue;
            }
        };
        let path: PathBuf = entry.path();
        let kind: EntryKind = entry_kind_for(disk, &path, entry.file_type());
        // What:     `if matches!(kind, EntryKind::Track | EntryKind::Folder) { found.push((path, kind)); }`.
        //           Keep only tracks and folders; other entries are not part of the queue.
        // Why:      the planner compares only those two kinds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === "Track" || kind === "Folder") found.push([path, kind]);
        // ```
        if matches!(kind, EntryKind::Track | EntryKind::Folder) {
            found.push((path, kind));
        }
    }
    return found;
}

/// What:
/// `fn entry_kind_for(disk, path, file_type) -> EntryKind` classifies one entry,
/// logging a failed type read and asking `disk.kind(path)` instead.
/// Why:
/// a transient type-read failure must not silently drop a listed track from a refresh;
/// the direct lookup still classifies the path when its metadata is readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryKindFor(disk, path, fileType) {
///   if (fileType.ok) return kindOf(path, fileType.value);
///   logger.warn({ path, error: fileType.error }, "cannot read the type of an entry in a changed folder; checking the path directly");
///   return disk.kind(path);
/// }
/// ```
fn entry_kind_for(
    disk: &dyn Disk,
    path: &Path,
    file_type: std::io::Result<std::fs::FileType>,
) -> EntryKind {
    return match file_type {
        Ok(kind) => kind_of(path, kind),
        Err(error) => {
            tracing::warn!(
                path = %path.display(),
                error = %error,
                "cannot read the type of an entry in a changed folder; checking the path directly"
            );
            disk.kind(path)
        }
    };
}

/// `pub(crate) struct RealDisk` is the file-system implementation of the disk questions.
/// What:
///     It records each audio file's size and time as it reads them.
/// Why:
///     the refresh's one look also supplies the facts record without a second stat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealDisk { observed = new Map<string, [bigint, bigint]>(); }
/// ```
pub(crate) struct RealDisk {
    /// Each audio file's size and modification time as this disk read them.
    observed: RefCell<HashMap<PathBuf, (u64, i128)>>,
}

/// Methods of the real disk.
impl RealDisk {
    /// Build a real disk with an empty observed-file record.
    /// Why:
    /// one look fills the record and the controller reads it after planning.
    pub(crate) fn new() -> RealDisk {
        return RealDisk {
            observed: RefCell::new(HashMap::new()),
        };
    }

    /// Record one audio file's size and time from metadata already read.
    /// Why:
    /// the refresh's look and the facts share one stat.
    fn record(&self, path: &Path, metadata: &std::fs::Metadata) {
        let Ok(modified) = metadata.modified() else {
            return;
        };
        if let Ok(mut entries) = self.observed.try_borrow_mut() {
            entries.insert(path.to_path_buf(), (metadata.len(), crate::peakcache::system_time_ns(modified)));
        }
    }

    /// Clone the observed file stamps collected during this look.
    /// Why:
    /// the controller turns them into facts records without touching the disk.
    pub(crate) fn observed(&self) -> HashMap<PathBuf, (u64, i128)> {
        return self.observed.borrow().clone();
    }
}

/// What:
/// `fn kind_of(path: &Path, file_type: std::fs::FileType) -> EntryKind` classifies one entry by its type,
/// the way the folder walk does.
/// `std::fs::FileType` is the standard library's answer to "folder,
/// file or symlink",
/// spelled with its full path because it was not imported.
/// It is taken by value;
/// it is a small value that the library lets you copy.
/// Why:
/// a folder entry says whether it is a folder;
/// a symlink needs one more look to see whether it leads to a file,
/// and a symlink to a folder is not followed,
/// so the planner and the walk list the same tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kindOf = (path: string, type: FileType): EntryKind => type.isDir() ? "Folder" : isAudio(path) && ... ? "Track" : "Other";
/// ```
fn kind_of(
    path: &Path,
    file_type: std::fs::FileType,
) -> EntryKind {
    // What:     `if file_type.is_dir() { return EntryKind::Folder; }` checks the type and leaves early. `EntryKind::Folder`
    //           names one case of the enum; `::` joins the enum's name and the case.
    // Why:      A directory is a folder whatever its name looks like.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileType.isDirectory()) return "Folder";
    // ```
    if file_type.is_dir() {
        return EntryKind::Folder;
    }
    // What:     `if is_audio_file(path) && (file_type.is_file() || (file_type.is_symlink() && path.is_file())) { ... }` is one
    //           condition: the extension must be audio, and the entry must be a plain file, or a symlink that leads to a
    //           file (`path.is_file()` follows the link). `&&` is "and" and `||` is "or", as in TypeScript.
    // Why:      The folder walk lists a symlinked file but never follows a symlinked folder, and the planner must agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isAudioFile(path) && (type.isFile() || (type.isSymbolicLink() && statSync(path).isFile()))) return "Track";
    // ```
    if is_audio_file(path) && (file_type.is_file() || (file_type.is_symlink() && path.is_file())) {
        return EntryKind::Track;
    }
    // What:     `return EntryKind::Other;` ends the function with the case for entries the queue does not list.
    // Why:      Everything that is not a folder and not a playable file falls here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "Other";
    // ```
    return EntryKind::Other;
}

/// What:
/// `impl Disk for RealDisk { ... }` says that `RealDisk` implements the `Disk` trait and holds the bodies of its three
/// methods.
/// The signatures must match the trait's.
/// Why:
/// this is the file-system answer the running player uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealDisk implements Disk { kind(...) {...} entries(...) {...} walk(...) {...} }
/// ```
impl Disk for RealDisk {
    /// What:
    /// `fn kind(&self, path: &Path) -> EntryKind` does one `lstat` of the path (a file-system query that does not
    /// follow a symlink).
    /// Why:
    /// a missing path is a removal;
    /// a path that exists is looked at by its type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind(path: string): EntryKind { try { return kindOf(path, lstatSync(path)); } catch (e) { return "Missing"; } }
    /// ```
    fn kind(
        &self,
        path: &Path,
    ) -> EntryKind {
        // What:     `return match std::fs::symlink_metadata(path) { ... };` asks the file system for the path's metadata and
        //           takes the answer apart. `symlink_metadata` answers a `Result`: `Ok(metadata)` on success and `Err(error)`
        //           on failure, Rust's stand-in for a call that may throw. `match` has one arm per case. The `;` after the
        //           closing brace ends the `return` statement.
        // Why:      The three arms separate "it exists", "it is not there" and "something else went wrong".
        // Gotcha:   `match` must cover every case; leaving out the final `Err(error)` arm would not compile.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const metadata = lstatSync(path); return kindOf(path, metadata); }
        // catch (error) { if (error.code === "ENOENT") return "Missing"; logger.warn(...); return "Missing"; }
        // ```
        return match std::fs::symlink_metadata(path) {
            // What:     `Ok(metadata) => kind_of(path, metadata.file_type()),` is the success arm: it names the metadata
            //           and the arm's value is the classification of its file type. `.file_type()` reads the type out of
            //           the metadata.
            // Why:      A path that exists is classified by its type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kindOf(path, metadata.fileType());
            // ```
            Ok(metadata) => {
                let kind = kind_of(path, metadata.file_type());
                if kind == EntryKind::Track {
                    match std::fs::metadata(path) {
                        Ok(target) => self.record(path, &target),
                        Err(_) => self.record(path, &metadata),
                    }
                }
                kind
            }
            // What:     `Err(error) if error.kind() == std::io::ErrorKind::NotFound => EntryKind::Missing,` is a failure arm
            //           with a guard: it matches only when the `if` condition also holds. `error.kind()` is the category of
            //           the failure and `std::io::ErrorKind::NotFound` is the category "no such file".
            // Why:      A path that is gone is an ordinary answer ("Missing"), not an error worth a warning.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === "ENOENT") return "Missing";
            // ```
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => EntryKind::Missing,
            // What:     `Err(error) => { ... }` is the remaining failure arm: any other error (for example a permission
            //           problem). Its block logs a warning and its last expression, `EntryKind::Missing`, has no `;`, so it
            //           is the value of the arm.
            // Why:      The planner needs some answer, and a path that cannot be looked at is safest to treat as gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // logger.warn({ path, error }, "cannot look at a changed path; treated as missing"); return "Missing";
            // ```
            Err(error) => {
                // What:     `tracing::warn!(path = %path.display(), error = %error, "...");` writes a warning log line.
                //           `tracing::warn!` is a macro (the `!` marks code that expands at compile time). A field written
                //           `name = %value` adds a named field using the human-readable (`Display`) form; `.display()`
                //           gives a path such a form.
                // Why:      The repo logs every error path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // logger.warn({ path, error }, "cannot look at a changed path; treated as missing");
                // ```
                tracing::warn!(path = %path.display(), error = %error, "cannot look at a changed path; treated as missing");
                // What:     `EntryKind::Missing` with no `;` is the arm's value: a block's last expression is what the
                //           block produces.
                // Why:      Answer "missing" for a path that cannot be looked at.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return "Missing";
                // ```
                EntryKind::Missing
            }
        };
    }

    /// What:
    /// `fn entries(&self, folder: &Path) -> Vec<(PathBuf, EntryKind)>` makes one read of the folder and answers its
    /// direct folders and tracks as owned pairs.
    /// Why:
    /// a folder event is answered by the folder's own entries,
    /// not by a walk of what is below.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entries(folder: string): [string, EntryKind][] { return readdirSync(folder).map(...).filter(...); }
    /// ```
    fn entries(
        &self,
        folder: &Path,
    ) -> Vec<(PathBuf, EntryKind)> {
        // What:     `let listing = match std::fs::read_dir(folder) { Ok(listing) => listing, Err(error) => { ...; return Vec::new(); } };`
        //           opens the folder for reading. `read_dir` answers a `Result`; the success arm hands the listing out (it
        //           becomes the value of the `match` and so of `listing`), and the failure arm logs and leaves the method
        //           with an empty list.
        // Why:      A folder that cannot be read has no entries to compare, and the refresh must go on without it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let listing; try { listing = opendirSync(folder); } catch (error) { logger.warn(...); return []; }
        // ```
        let listing = match std::fs::read_dir(folder) {
            Ok(listing) => listing,
            Err(error) => {
                // What:     `tracing::warn!(dir = %folder.display(), error = %error, "...");` is the same kind of warning
                //           log line as in `kind`, with the folder as the `dir` field.
                // Why:      The failure is logged, never swallowed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // logger.warn({ dir: folder, error }, "cannot read a changed folder");
                // ```
                tracing::warn!(dir = %folder.display(), error = %error, "cannot read a changed folder");
                // What:     `return Vec::new();` leaves with a new empty `Vec`. `Vec::new()` is a constructor that makes an
                //           empty growable list and allocates nothing until the first push.
                // Why:      An unreadable folder reports no entries.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [];
                // ```
                return Vec::new();
            }
        };
        // What:     `return collect_entries(listing, folder, self);`. Hand the listing to the collector that logs
        //           each unreadable entry and keeps the tracks and folders.
        // Why:      One pass over the folder produces exactly the pairs the planner needs, and no failure is
        //           dropped without a warning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return collectEntries(listing, folder, this);
        // ```
        let found = collect_entries(listing, folder, self);
        for (path, kind) in &found {
            if *kind == EntryKind::Track
                && let Ok(metadata) = std::fs::metadata(path)
            {
                self.record(path, &metadata);
            }
        }
        return found;
    }

    /// What:
    /// `fn walk(&self, folder: &Path) -> Vec<PathBuf>` is the folder walk of one subtree.
    /// Why:
    /// a new or recreated folder has no queue entries to compare with,
    /// so everything in it is read once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(folder: string): string[] { return scanStreaming(folder, Infinity, () => {}); }
    /// ```
    fn walk(
        &self,
        folder: &Path,
    ) -> Vec<PathBuf> {
        // What:     `return crate::scan_stream::scan_streaming(folder, usize::MAX, &mut
        //           crate::scan_stream::ignore_batch);` runs the same walk the first scan uses. `usize::MAX` is a
        //           batch size so large that no batch is ever reported, and `ignore_batch` is the named function
        //           that takes the batches this caller does not want.
        // Why:      Reusing the walk keeps the planner and the first scan listing exactly the same tracks; the empty
        //           callback is there because this caller wants no progress reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return scanStreaming(folder, Number.MAX_SAFE_INTEGER, () => {});
        // ```
        /// Walk listener that records each folder entry's size and time.
        struct WalkRecorder<'a> {
            /// Observed file metadata by path.
            observed: &'a RefCell<HashMap<PathBuf, (u64, i128)>>,
        }
        /// Batch listener recording every complete folder's entry metadata.
        impl crate::scan_stream::BatchListener for WalkRecorder<'_> {
            /// Accept one batch without recording files it only names.
            fn on_batch(&mut self, _batch: &[PathBuf]) {}
            /// Record each entry's size and time once its folder is complete.
            fn on_folder_complete(
                &mut self,
                _folder: &Path,
                entries: &[crate::scan_stream::FolderEntry],
            ) {
                if let Ok(mut observed) = self.observed.try_borrow_mut() {
                    for entry in entries {
                        observed.insert(entry.path.clone(), (entry.size, entry.mtime_ns));
                    }
                }
            }
        }
        let mut recorder = WalkRecorder {
            observed: &self.observed,
        };
        return crate::scan_stream::scan_streaming(folder, usize::MAX, &mut recorder);
    }
}

/// Unit tests in `disk_view_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "disk_view_tests.rs"]
mod tests;

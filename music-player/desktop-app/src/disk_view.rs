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
//! interface Disk { kind(path: string): EntryKind; entries(folder: string): Entries; walk(folder: string): Walked; }
//! ```

/// Import interior mutability and the map that records each file's size and time as the disk read it.
use std::cell::RefCell;
/// Import the hash map that stores the observed file stamps by path.
use std::collections::HashMap;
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

/// Imports the one decision of what a failure from a drive means.
/// What:
///     `failure_means_nothing_there` comes from the crate `monochromatic-drive-answer`.
/// Why:
///     The planner's three questions must read a failure the way the walk does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failureMeansNothingThere } from 'monochromatic-drive-answer';
/// ```
use monochromatic_drive_answer::failure_means_nothing_there;

/// What:
/// `pub(crate) enum EntryKind { Missing, Folder, Track, Other, Unanswered }` is a fixed set of five named cases,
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
/// type EntryKind = "Missing" | "Folder" | "Track" | "Other" | "Unanswered";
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
    /// What:
    ///     `Unanswered,` is the case of a path the drive gave no answer about.
    /// Why:
    ///     it is neither there nor gone,
    ///     so what the list holds there stays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "Unanswered"
    /// ```
    Unanswered,
}

/// What one folder held when a changed folder was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entries = { found: [string, EntryKind][]; unanswered: string[]; heldSomething: boolean };
/// ```
#[derive(Debug, Default)]
pub(crate) struct Entries {
    /// The tracks and folders,
    /// each with its kind.
    pub(crate) found: Vec<(PathBuf, EntryKind)>,
    /// The paths nothing is known below.
    pub(crate) unanswered: Vec<PathBuf>,
    /// Whether the listing held anything at all,
    /// a file that is no track included.
    pub(crate) held_something: bool,
}

/// Every track below a folder,
/// and the paths that gave no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Walked = { tracks: string[]; unanswered: string[] };
/// ```
#[derive(Debug, Default)]
pub(crate) struct Walked {
    /// The tracks found,
    /// in queue order.
    pub(crate) tracks: Vec<PathBuf>,
    /// The paths nothing is known below.
    pub(crate) unanswered: Vec<PathBuf>,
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
/// interface Disk { kind(path: string): EntryKind; entries(folder: string): Entries; walk(folder: string): Walked; }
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
    /// `fn entries(&self, folder: &Path) -> Entries;` is a signature that answers the folder's direct tracks and
    /// folders,
    /// each as a pair of path and kind,
    /// with the paths that gave no answer.
    /// `Entries` is this file's own struct and owns its lists,
    /// where a borrowed slice `&[T]` would need somebody else to keep them.
    /// Why:
    /// a folder event is answered by the folder's own entries,
    /// and the lists are built here for the caller to keep.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entries(folder: string): Entries;
    /// ```
    fn entries(
        &self,
        folder: &Path,
    ) -> Entries;
    /// What:
    /// `fn walk(&self, folder: &Path) -> Vec<PathBuf>;` is a signature that answers an owned list of paths.
    /// Why:
    /// every track under a new or recreated folder,
    /// in queue order,
    /// so it can be compared with nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(folder: string): Walked;
    /// ```
    fn walk(
        &self,
        folder: &Path,
    ) -> Walked;
}

/// What:
///     `fn collect_entries(listing, folder, opened, disk) -> Entries`
///     visits the entries of one folder listing and keeps its tracks and folders.
///     An entry the iterator reports as an error is logged,
///     skipped and makes the whole folder unanswered.
///     An entry that gives no answer is remembered as unanswered itself.
/// Why:
///     the planner compares a folder's entries with the queue,
///     and a listing that breaks off must not pass for a whole one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectEntries(listing, folder, opened, disk): Entries
/// ```
fn collect_entries(
    listing: impl Iterator<Item = std::io::Result<std::fs::DirEntry>>,
    folder: &Path,
    opened: &Path,
    disk: &dyn Disk,
) -> Entries {
    // `Entries::default()` is the struct with empty lists and `false`.
    let mut read: Entries = Entries::default();
    let mut broke_off: bool = false;
    for result in listing {
        // What:     `let entry = match result { Ok(entry) => entry, Err(error) => { ...; continue; } };`.
        //           A listing entry that failed is logged with the folder and error, then skipped.
        // Why:      a refresh must not lose an entry without a warning, nor call the folder whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result.error) { logger.warn({ dir: folder, error: result.error }, "cannot read an entry of a changed folder"); brokeOff = true; continue; }
        // ```
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                tracing::warn!(
                    dir = %folder.display(),
                    error = %error,
                    "cannot read an entry of a changed folder"
                );
                broke_off = true;
                continue;
            }
        };
        read.held_something = true;
        let path: PathBuf = entry.path();
        let kind: EntryKind = entry_kind_for(disk, &path, opened, entry.file_type());
        // What:     `match kind { A | B => ..., EntryKind::Unanswered => ..., _ => {} }` branches on the kind; `|` means
        //           either, `_` every other, and `{}` does nothing.
        // Why:      the planner compares tracks and folders, and keeps what gave no answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === "Track" || kind === "Folder") found.push([path, kind]); else if (kind === "Unanswered") unanswered.push(path);
        // ```
        match kind {
            EntryKind::Track | EntryKind::Folder => read.found.push((path, kind)),
            EntryKind::Unanswered => read.unanswered.push(path),
            _ => {}
        }
    }
    if broke_off {
        // `.to_path_buf()` copies the lent folder path into the list.
        read.unanswered.push(folder.to_path_buf());
    }
    return read;
}

/// What:
///     `fn entry_kind_for(disk, path, opened, file_type) -> EntryKind` classifies one entry,
///     logging a failed type read and asking `disk.kind(path)` instead.
/// Why:
///     a transient type-read failure must not silently drop a listed track from a refresh;
///     the direct lookup still classifies the path when its metadata is readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryKindFor(disk, path, opened, fileType) {
///   if (fileType.ok) return kindOf(path, opened, fileType.value);
///   logger.warn({ path, error: fileType.error }, "cannot read the type of an entry in a changed folder; checking the path directly");
///   return disk.kind(path);
/// }
/// ```
fn entry_kind_for(
    disk: &dyn Disk,
    path: &Path,
    opened: &Path,
    file_type: std::io::Result<std::fs::FileType>,
) -> EntryKind {
    return match file_type {
        Ok(kind) => kind_of(path, opened, kind),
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
/// class RealDisk { observed = new Map<string, [bigint, bigint]>(); constructor(opened: string) {} }
/// ```
pub(crate) struct RealDisk {
    /// The folder the person opened,
    /// which decides what a failure below it means.
    opened: PathBuf,
    /// Each audio file's size and modification time as this disk read them.
    observed: RefCell<HashMap<PathBuf, (u64, i128)>>,
}

/// Methods of the real disk.
impl RealDisk {
    /// Build a real disk with an empty observed-file record.
    /// Why:
    /// one look fills the record and the controller reads it after planning.
    pub(crate) fn new(opened: &Path) -> RealDisk {
        return RealDisk {
            // `.to_path_buf()` copies the lent path, because the disk keeps it.
            opened: opened.to_path_buf(),
            observed: RefCell::new(HashMap::new()),
        };
    }

    /// Record one audio file's size and time from metadata already read.
    /// Why:
    /// the refresh's look and the facts share one stat.
    fn record(
        &self,
        path: &Path,
        metadata: &std::fs::Metadata,
    ) {
        let Ok(modified) = metadata.modified() else {
            return;
        };
        if let Ok(mut entries) = self.observed.try_borrow_mut() {
            entries.insert(
                path.to_path_buf(),
                (metadata.len(), crate::peakcache::system_time_ns(modified)),
            );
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
/// `fn kind_of(path: &Path, opened: &Path, file_type: std::fs::FileType) -> EntryKind` classifies one entry by its type,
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
    opened: &Path,
    file_type: std::fs::FileType,
) -> EntryKind {
    // What:     `if crate::trash_folders::lies_in_a_trash_folder(path, opened) { return EntryKind::Other; }` asks
    //           whether the path is a trash folder below the opened one, or lies in one.
    // Why:      Nothing there is a track or a folder of tracks, the same answer the walk gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (liesInATrashFolder(path, opened)) return "Other";
    // ```
    if crate::trash_folders::lies_in_a_trash_folder(path, opened) {
        return EntryKind::Other;
    }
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
    if !is_audio_file(path) {
        return EntryKind::Other;
    }
    if file_type.is_file() {
        return EntryKind::Track;
    }
    if !file_type.is_symlink() {
        return EntryKind::Other;
    }
    // What:     `match std::fs::metadata(path) { Ok(target) if target.is_file() => ..., ... }` follows the link: `Ok`
    //           carries what it leads to and `Err` the failure. The `if` after a pattern is one more condition on it.
    //           `&error` and `path` are only lent to the decision.
    // Why:      A link that leads nowhere is no track; a link whose target gives no answer is neither there nor gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return statSync(path).isFile() ? "Track" : "Other"; }
    // catch (error) { return failureMeansNothingThere(error, path, opened) ? "Other" : "Unanswered"; }
    // ```
    return match std::fs::metadata(path) {
        Ok(target) if target.is_file() => EntryKind::Track,
        Ok(_) => EntryKind::Other,
        Err(error) if failure_means_nothing_there(&error, path, opened) => EntryKind::Other,
        Err(error) => {
            tracing::warn!(path = %path.display(), error = %error, "a link's target does not answer");
            EntryKind::Unanswered
        }
    };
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
    /// kind(path: string): EntryKind { try { return kindOf(path, lstatSync(path)); } catch (e) { return answerOrSilence(e); } }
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
        // A path in a trash folder is nothing to the player, whether or not it could be asked about.
        if crate::trash_folders::lies_in_a_trash_folder(path, &self.opened) {
            return EntryKind::Other;
        }
        // What: count this look and treat a refused look as unanswered.
        // Why: a called-off eject must not read a refusal as the path being gone.
        let Ok(_open_while_looking) =
            crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp()
        else {
            return EntryKind::Unanswered;
        };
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
                let kind = kind_of(path, &self.opened, metadata.file_type());
                if kind == EntryKind::Track {
                    match std::fs::metadata(path) {
                        Ok(target) => self.record(path, &target),
                        Err(_) => self.record(path, &metadata),
                    }
                }
                kind
            }
            // What:     The first failure arm asks the shared decision whether this failure says nothing is there; every
            //           other failure falls to the second.
            // Why:      Only an answer may take a track off the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch (error) { return failureMeansNothingThere(error, path, opened) ? "Missing" : "Unanswered"; }
            // ```
            Err(error) if failure_means_nothing_there(&error, path, &self.opened) => {
                EntryKind::Missing
            }
            Err(error) => {
                tracing::warn!(path = %path.display(), error = %error, "a changed path does not answer");
                EntryKind::Unanswered
            }
        };
    }

    /// What:
    /// `fn entries(&self, folder: &Path) -> Entries` makes one read of the folder and answers its
    /// direct folders and tracks as owned pairs.
    /// Why:
    /// a folder event is answered by the folder's own entries,
    /// not by a walk of what is below.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entries(folder: string): Entries { return collectEntries(readdirSync(folder)); }
    /// ```
    fn entries(
        &self,
        folder: &Path,
    ) -> Entries {
        // What: count this listing and remember the folder as unanswered when it is refused.
        // Why: a changed folder on a leaving drive must not look empty or gone.
        let Some(_listing_open) =
            crate::files_on_the_drive::OpenOnTheDrive::unless_held_still(folder)
        else {
            return Entries {
                found: Vec::new(),
                unanswered: vec![folder.to_path_buf()],
                held_something: false,
            };
        };
        // What:     `match std::fs::read_dir(folder) { Ok(listing) => listing, Err(error) => { ...; return read; } }`
        //           takes the listing out of a successful read; a failed one ends the method early.
        // Why:      A folder that is gone is empty; a silent or a denied one is remembered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let listing; try { listing = readdirSync(folder); }
        // catch (error) { return { found: [], unanswered: failureMeansNothingThere(error, folder, opened) ? [] : [folder] }; }
        // ```
        let listing = match std::fs::read_dir(folder) {
            Ok(listing) => listing,
            Err(error) => {
                tracing::warn!(dir = %folder.display(), error = %error, "cannot read a changed folder");
                let mut read: Entries = Entries::default();
                if !failure_means_nothing_there(&error, folder, &self.opened) {
                    read.unanswered.push(folder.to_path_buf());
                }
                return read;
            }
        };
        let mut read: Entries = collect_entries(listing, folder, &self.opened, self);
        // An opened folder with nothing at all in it is what a mount point looks like after its drive went.
        if folder == self.opened && !read.held_something {
            read.unanswered.push(folder.to_path_buf());
        }
        for (path, kind) in &read.found {
            if *kind == EntryKind::Track
                && let Ok(metadata) = std::fs::metadata(path)
            {
                self.record(path, &metadata);
            }
        }
        return read;
    }

    /// What:
    /// `fn walk(&self, folder: &Path) -> Vec<PathBuf>` is the folder walk of one subtree.
    /// Why:
    /// a new or recreated folder has no queue entries to compare with,
    /// so everything in it is read once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(folder: string): Walked { return scanStreamingBelow(opened, folder, Infinity, recorder); }
    /// ```
    fn walk(
        &self,
        folder: &Path,
    ) -> Walked {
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
            /// The paths that gave no answer during the walk.
            unanswered: Vec<PathBuf>,
        }
        /// Batch listener recording every complete folder's entry metadata.
        impl crate::scan_stream::BatchListener for WalkRecorder<'_> {
            /// Accept one batch without recording files it only names.
            fn on_batch(
                &mut self,
                _batch: &[PathBuf],
            ) {
            }
            /// Remember a path that gave no answer.
            fn on_unanswered(
                &mut self,
                path: &Path,
            ) {
                // `.to_path_buf()` copies the lent path, because the recorder keeps it.
                self.unanswered.push(path.to_path_buf());
            }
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
            unanswered: Vec::new(),
        };
        let tracks: Vec<PathBuf> = crate::scan_stream::scan_streaming_below(
            &self.opened,
            folder,
            usize::MAX,
            &mut recorder,
        );
        return Walked {
            tracks,
            unanswered: recorder.unanswered,
        };
    }
}

/// Unit tests in `disk_view_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "disk_view_tests.rs"]
mod tests;

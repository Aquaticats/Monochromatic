//! What the opening of a library asks and answers before the cache is looked through
/// Imports the test callbacks.
/// What:
///     `DesktopTestHooks` is the record of callbacks a test hands the worker.
/// Why:
///     The question call runs one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DesktopTestHooks } from "./service_types";
/// ```
#[cfg(test)]
use super::DesktopTestHooks;
/// Imports the answer type the early message carries.
/// What:
///     `super::OpenAnswer` is what an opening tells the controller.
/// Why:
///     A folder without a cache gets one with nothing in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenAnswer } from "../music_folder_library_service";
/// ```
use super::OpenAnswer;
/// Imports the request whose saved and opened folders are compared.
/// What:
///     `super::OpenRequest` is the type from the file that declares this one.
/// Why:
///     The comparison reads two of its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenRequest } from "../music_folder_library_service";
/// ```
use super::OpenRequest;
/// Imports the empty prepared library.
/// What:
///     `PreparedLibrary` holds the list,
/// the levels and the facts made ready for the window.
/// Why:
///     The early answer carries an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedLibrary } from "./service_types";
/// ```
use super::PreparedLibrary;
/// Imports the path conversion the controller uses too.
/// What:
///     `super::path_below_root` gives a path's bytes below a root.
/// Why:
///     The prefix of the opened folder is made with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathBelowRoot } from "./worker_paths";
/// ```
use super::path_below_root;
/// Imports the borrowed and owned path types.
/// What:
///     `Path` is a borrowed view of a path and `PathBuf` owns one.
/// Why:
///     The functions read lent paths and the answer keeps its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared-ownership pointer the hooks are held by.
/// What:
///     `Arc<T>` is one value several threads hold (sibling `Rc<T>`,
/// for one thread only).
/// Why:
///     The worker and its listing thread call the same hooks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
#[cfg(test)]
use std::sync::Arc;

/// What:
///     `fn saved_folder_is(request: &OpenRequest, opened_canonical: &Path) -> bool` says whether the folder the
///     session saved is the one being opened.
///     Both `&` arguments are lent read-only.
/// Why:
///     A place kept by hash counts in that folder alone.
///     Both sides are resolved here,
///     on the worker,
///     because resolving asks the drive;
///     a saved folder spelled as the opened one is the same folder,
///     and nobody is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function savedFolderIs(request: OpenRequest, openedCanonical: string): boolean {
///   const saved = request.savedFolder;
///   return saved !== undefined
///     && (saved === request.openedFolder || saved === openedCanonical || tryRealpath(saved) === openedCanonical);
/// }
/// ```
pub(super) fn saved_folder_is(
    request: &OpenRequest,
    opened_canonical: &Path,
) -> bool {
    // What:     `match` on the optional saved folder; `matches!` is true when the value fits the pattern,
    //           here a successful resolve whose path equals the opened one.
    // Why:      A saved folder that does not resolve is another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (saved === undefined) return false;
    // ```
    match request.saved_folder.as_ref() {
        Some(saved) => {
            return *saved == request.opened_folder
                || *saved == opened_canonical
                || matches!(std::fs::canonicalize(saved), Ok(resolved) if resolved == opened_canonical);
        }
        None => return false,
    }
}

/// What:
///     `fn answer_without_a_cache(saved_folder_is_opened: bool, cache_folder: PathBuf, writer_number: u64) -> OpenAnswer`
///     is the opening answer of a folder that has no cache folder:
///     no list,
///     no levels,
///     no listening state.
///     `u64` (not `u32` or `i64`) is the unsigned 64-bit writer number.
/// Why:
///     The walk of the folder begins on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerWithoutACache = (savedFolderIsOpened, cacheFolder, writerNumber): OpenAnswer => ({ ...empty });
/// ```
pub(super) fn answer_without_a_cache(
    saved_folder_is_opened: bool,
    cache_folder: PathBuf,
    writer_number: u64,
) -> OpenAnswer {
    // `PreparedLibrary::default()` is the empty library and `None` no listening state.
    return OpenAnswer {
        saved_folder_is_opened,
        cache_folder,
        library: PreparedLibrary::default(),
        last_listening_state: None,
        writer_number,
        damaged_start: false,
        newer_format: false,
    };
}

/// What:
///     `fn holds_an_entry(folder: &Path) -> bool` asks for the first entry of a folder.
/// Why:
///     Only a folder with something in it is given a mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAnEntry = (folder: string): boolean => opendirSync(folder).readSync() !== null;
/// ```
fn holds_an_entry(folder: &std::path::Path) -> bool {
    // What:     `match` picks by the outcome of listing; `Ok` carries the entries and `Err` the failure.
    //           `next().is_some()` asks for one entry.
    // Why:      A folder that cannot be listed gets no mark.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return opendirSync(folder).readSync() !== null; } catch { return false; }
    // ```
    match std::fs::read_dir(folder) {
        Ok(mut entries) => return entries.next().is_some(),
        Err(_) => return false,
    }
}

/// What:
///     `fn question_of_the_drive(hooks: &Option<Arc<DesktopTestHooks>>, question: &str)` calls a test's
///     folder callback with the name of the question the worker is about to ask.
///     `#[cfg(test)]` compiles it into test builds alone.
/// Why:
///     A test holds or delays one question of a slow drive by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questionOfTheDrive = (hooks: Hooks | undefined, question: string) => hooks?.onCacheOperation?.(question);
/// ```
#[cfg(test)]
pub(super) fn question_of_the_drive(
    hooks: &Option<Arc<DesktopTestHooks>>,
    question: &str,
) {
    // Both `Some` patterns must hold before the callback, lent by `&`, is called.
    if let Some(present) = hooks
        && let Some(callback) = &present.on_cache_operation
    {
        callback(question);
    }
}

/// What:
///     `fn mark_of_the_library(cache_folder: &Path, opened_folder: &Path) -> Option<String>` gives the library's mark,
///     writing it when the folder has none and can be written.
///     `Option<String>` is a mark or none.
/// Why:
///     An empty folder is left empty:
///     it is no library yet,
///     and it may be what an unplugged drive left at its mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markOfTheLibrary = (cacheFolder: string, openedFolder: string) =>
///   isDirectory(cacheFolder) || holdsAnEntry(openedFolder) ? ensureMark(cacheFolder) : undefined;
/// ```
pub(super) fn mark_of_the_library(
    cache_folder: &Path,
    opened_folder: &Path,
) -> Option<String> {
    // What:     `||` asks the second question only when the first answers false; `Some`/`None` is a mark or none,
    //           and each `return` gives one of them back.
    // Why:      A folder with a cache or with something in it is a library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isDirectory(cacheFolder) || holdsAnEntry(openedFolder)) return ensureMark(cacheFolder);
    // return undefined;
    // ```
    if cache_folder.is_dir() || holds_an_entry(opened_folder) {
        return crate::drive_of_the_folder::ensure_mark(cache_folder);
    }
    return None;
}

/// What:
///     `fn prefix_below_the_library(cache_folder: &Path, opened_canonical: &Path) -> Vec<u8>` gives the opened
///     folder's path below the folder that holds the cache,
///     as bytes (`Vec<u8>`,
///     not `String`,
///     because a file name need not be text).
///     Both `&` arguments are lent read-only.
/// Why:
///     The cache's records name files below the library's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefixBelowTheLibrary = (cacheFolder: string, opened: string): Uint8Array => relative(dirname(cacheFolder), opened);
/// ```
pub(super) fn prefix_below_the_library(
    cache_folder: &Path,
    opened_canonical: &Path,
) -> Vec<u8> {
    // What:     `match` on the optional parent; `PathBuf::from` and `to_path_buf` copy the borrowed path into an owned one.
    // Why:      A cache folder without a parent leaves the opened folder as the root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = dirname(cacheFolder) ?? opened;
    // ```
    let cache_root: PathBuf = match cache_folder.parent() {
        Some(parent) => PathBuf::from(parent),
        None => opened_canonical.to_path_buf(),
    };
    // What:     `unwrap_or_default` takes the answer, or empty bytes when there is none.
    // Why:      An opened folder that is the root has no prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathBelowRoot(root, opened) ?? new Uint8Array();
    // ```
    return path_below_root(&cache_root, opened_canonical).unwrap_or_default();
}

/// What:
///     `fn library_key_of(mark: Option<String>, cache_folder: &Path) -> PathBuf` is the name under which this
///     computer keeps what it last wrote into the library.
///     `Option<String>` is a mark or none.
/// Why:
///     A drive under another path stays the same library,
///     so its writer number and facts file stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libraryKeyOf = (mark: string | undefined, cacheFolder: string) => mark ? `library-mark-${mark}` : cacheFolder;
/// ```
pub(super) fn library_key_of(
    mark: Option<String>,
    cache_folder: &Path,
) -> PathBuf {
    // What:     `match` picks the mark when there is one; `format!` builds text, `PathBuf::from` makes it a path,
    //           and `to_path_buf` copies the borrowed folder.
    // Why:      A folder without a mark is known by its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mark ? `library-mark-${mark}` : cacheFolder;
    // ```
    match mark {
        Some(text) => return PathBuf::from(format!("library-mark-{text}")),
        None => return cache_folder.to_path_buf(),
    }
}

//! What:
//!  A fixture root moved outside every folder marked as a cache by `CACHEDIR.TAG`.
//! Why:
//!  A build folder such as Cargo's `target` carries that marker,
//!  and the Git wrapper's guard then treats a repository below it as a cache when chromapm cannot answer;
//!  fixtures must not fall under that rule because their build folder happens to sit there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture-root-outside-marked-cache.ts: fixtureRootOutsideMarkedFolders(base)
//! ```

/// What:
///  `OpenOptions` opens a file with the flags this module names.
/// Why:
///  The marker must be opened as a regular file without following a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.openSync with O_NOFOLLOW.
/// ```
use std::fs::OpenOptions;
/// What:
///  `Read` lets this module read at most the marker's first bytes.
/// Why:
///  Only the fixed signature counts,
///  and the rest of a large file is never read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.readSync with a fixed buffer.
/// ```
use std::io::Read;
/// What:
///  `OpenOptionsExt` adds the Unix `O_NOFOLLOW` flag to `OpenOptions`.
/// Why:
///  A CACHEDIR.TAG that is a symbolic link must not exempt the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.constants.O_NOFOLLOW.
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` is the owned one.
/// Why:
///  The ancestors are only looked at,
///  and the root handed back is owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string there.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The file that marks a folder as a cache (<https://bford.info/cachedir/>).
const CACHEDIR_TAG_NAME: &str = "CACHEDIR.TAG";

/// The first and only bytes a cache folder marker must carry.
const CACHEDIR_TAG_SIGNATURE: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

/// What:
///  Whether one folder itself carries a regular `CACHEDIR.TAG` with the standard signature.
/// Why:
///  The Git wrapper's guard uses the same rule when chromapm cannot answer,
///  so the fixture maker reads the marker as the guard does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderHasCachedirTag = (folder: string): boolean => { try { const fd = fs.openSync(join(folder, 'CACHEDIR.TAG'), fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW); const b = Buffer.alloc(43); return fs.fstatSync(fd).isFile() && fs.readSync(fd, b, 0, 43, 0) === 43 && b.toString('latin1') === SIGNATURE; } catch { return false; } };
/// ```
fn folder_has_cachedir_tag(folder: &Path) -> bool {
    let tag: PathBuf = folder.join(CACHEDIR_TAG_NAME);
    let mut options: OpenOptions = OpenOptions::new();
    options.read(true).custom_flags(libc::O_NOFOLLOW);
    let Ok(file) = options.open(tag.as_path()) else {
        return false;
    };
    let Ok(metadata) = file.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut limited = file.take(CACHEDIR_TAG_SIGNATURE.len() as u64);
    if limited.read_to_end(&mut bytes).is_err() {
        return false;
    }
    return bytes.as_slice() == CACHEDIR_TAG_SIGNATURE;
}

/// What:
///  The nearest ancestor of `path`,
///  itself included,
///  that carries a cache marker.
/// Why:
///  A fixture root below a marked folder would be exempted from the guard by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markedFolderAbove = (path: string): string | undefined => [...ancestors(path)].find(folderHasCachedirTag);
/// ```
fn marked_folder_above(path: &Path) -> Option<PathBuf> {
    for ancestor in path.ancestors() {
        if folder_has_cachedir_tag(ancestor) {
            return Some(ancestor.to_path_buf());
        }
    }
    return None;
}

/// What:
///  Move `base` beside the marked ancestor when it lies below one,
///  repeating until no marked folder stands above it.
/// Why:
///  All test fixtures take their root here,
///  so they stay outside every `CACHEDIR.TAG` folder wherever the build folder sits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = (base: string): string => { while (markedFolderAbove(base)) base = join(dirname(marked), 'test-fixtures'); return base; };
/// ```
pub(super) fn fixture_root_outside_marked_folders(mut base: PathBuf) -> PathBuf {
    loop {
        let Some(marked) = marked_folder_above(base.as_path()) else {
            return base;
        };
        let Some(parent) = marked.parent() else {
            return base;
        };
        let next: PathBuf = parent.join("test-fixtures");
        if next == base {
            return base;
        }
        base = next;
    }
}

#[cfg(test)]
#[path = "fixture_root_outside_marked_cache_tests.rs"]
mod tests;

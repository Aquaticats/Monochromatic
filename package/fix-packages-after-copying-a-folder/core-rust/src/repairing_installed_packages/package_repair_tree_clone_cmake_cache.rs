//! What:
//!  Removing from a cloned build directory a CMake cache that names another folder:
//!  the file name CMake writes,
//!  the key inside it that records where it was made,
//!  and what the clone does with a cache that names its own folder,
//!  another folder,
//!  is no cache at all,
//!  or cannot be read or removed.
//! Why:
//!   CMake refuses to configure a build tree when `CMakeCache.txt` names a directory other than the one holding it,
//!   and a cloned build directory is named differently from the source it was copied from.
//!   The clone already reads every file it places,
//!   so the check runs there and costs no separate walk.
//!   A file that cannot be read or removed stays and gets one line in the job's log,
//!   because a cache left behind is the state a later build reports
//!   while failing the filling would discard a copy the filling could still publish.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = removeACmakeCacheThatNamesAnotherFolder(path);
//! // answer is one of: notACache, namedItsOwnFolder, removed, leftBecauseUnreadable, leftBecauseNotRemoved
//! ```

/// Import the name of the file CMake writes into a build directory.
use std::ffi::OsStr;
/// Import the bytes-to-path conversion for the directory CMake recorded.
use std::os::unix::ffi::OsStringExt;
/// Import the borrowed and owned filesystem paths one cache is named by.
use std::path::{
    Path,
    PathBuf,
};

/// The file name CMake writes at the top of every build tree it configures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CMAKE_CACHE_FILE_NAME = 'CMakeCache.txt';
/// ```
const CMAKE_CACHE_FILE_NAME: &str = "CMakeCache.txt";

/// The prefix of the cache entry that records the directory the cache was written in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CMAKE_CACHE_DIRECTORY_PREFIX = 'CMAKE_CACHEFILE_DIR:';
/// ```
const CMAKE_CACHE_DIRECTORY_PREFIX: &[u8] = b"CMAKE_CACHEFILE_DIR:";

/// What removing a CMake cache from a clone came to.
/// Why:
///   The clone's control and its log distinguish a file that is no cache,
///   a cache already naming its own folder,
///   a cache removed,
///   and a cache left because this process could not read or remove it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CacheAnswer {
    /// The file's name is not `CMakeCache.txt`,
    /// so nothing was read.
    NotACache,
    /// The cache's recorded directory is the folder it lies in,
    /// so it stays.
    NamedItsOwnFolder,
    /// The cache named another folder and was removed.
    Removed,
    /// The cache could not be read,
    /// so it stays and the job's log says so.
    LeftBecauseUnreadable,
    /// The cache could not be removed,
    /// so it stays and the job's log says so.
    LeftBecauseNotRemoved,
}

/// What:
///  Whether two paths name the same directory,
///  by the path itself or by what each resolves to.
/// Why:
///   CMake compares the file paths with `SameFile`,
///   so two spellings of one directory through a link name the same folder,
///   and a cache that names its own folder must stay in a clone whose path has another spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameFolder = (left, right) => left === right || canonicalize(left) === canonicalize(right);
/// ```
fn names_the_same_folder(
    left: &Path,
    right: &Path,
) -> bool {
    if left == right {
        return true;
    }
    return match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(left_resolved), Ok(right_resolved)) => left_resolved == right_resolved,
        _ => false,
    };
}

/// What:
///  The directory the cache's `CMAKE_CACHEFILE_DIR` entry records,
///  or nothing when the bytes hold no such entry.
/// Why:
///   Only the key's own line says where CMake made the cache;
///  a file of that name without the key is no cache this process should remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedDirectory = (bytes) => bytes.split('\n').find(line => line.startsWith('CMAKE_CACHEFILE_DIR:'))?.split('=').slice(1).join('=');
/// ```
fn recorded_directory(bytes: &[u8]) -> Option<PathBuf> {
    for line in bytes.split(|byte| return *byte == b'\n') {
        let trimmed: &[u8] = line.strip_suffix(b"\r").unwrap_or(line);
        if !trimmed.starts_with(CMAKE_CACHE_DIRECTORY_PREFIX) {
            continue;
        }
        let equals: Option<usize> = trimmed.iter().position(|byte| return *byte == b'=');
        let at: usize = equals?;
        let value: &[u8] = trimmed.get(at + 1..).unwrap_or(&[]);
        if value.is_empty() {
            return None;
        }
        let owned: Vec<u8> = value.to_vec();
        return Some(PathBuf::from(std::ffi::OsString::from_vec(owned)));
    }
    return None;
}

/// What:
///  Remove `path` when it is a CMake cache that records a directory other than the folder holding it.
/// Why:
///   CMake starts anew only when `CMakeCache.txt` is gone,
///  while `CMakeFiles` and the built library can stay so the linker still finds the artifact,
///  and a file that cannot be read or removed stays with one warning in the job's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeACmakeCacheThatNamesAnotherFolder(path) {
///   if (basename(path) !== 'CMakeCache.txt') return 'notACache';
///   let bytes; try { bytes = readFileSync(path) } catch (e) { warn(log, e); return 'leftBecauseUnreadable'; }
///   const named = recordedDirectory(bytes);
///   if (!named) return 'notACache';
///   if (!isAbsolute(named) || !sameFolder(dirname(path), named)) { try { unlinkSync(path); return 'removed'; } catch (e) { warn(log, e); return 'leftBecauseNotRemoved'; } }
///   return 'namedItsOwnFolder';
/// }
/// ```
pub(super) fn remove_a_cmake_cache_that_names_another_folder(path: &Path) -> CacheAnswer {
    let named_cache: bool = path
        .file_name()
        .is_some_and(|name: &OsStr| return name == OsStr::new(CMAKE_CACHE_FILE_NAME));
    if !named_cache {
        return CacheAnswer::NotACache;
    }
    let bytes: Vec<u8> = match std::fs::read(path) {
        Ok(read_bytes) => read_bytes,
        Err(error) => {
            tracing::warn!(
                tag = crate::repairing_installed_packages::package_repair_prewarm_job_names::TAG,
                message = format!(
                    "{} could not be read, so a CMake cache stays in the copy ({error})",
                    path.display()
                )
                .as_str(),
            );
            return CacheAnswer::LeftBecauseUnreadable;
        }
    };
    let Some(recorded) = recorded_directory(bytes.as_slice()) else {
        return CacheAnswer::NotACache;
    };
    let Some(folder) = path.parent() else {
        return CacheAnswer::NotACache;
    };
    let absolute: bool = recorded.is_absolute();
    let same: bool = absolute && names_the_same_folder(folder, recorded.as_path());
    if same {
        return CacheAnswer::NamedItsOwnFolder;
    }
    return match std::fs::remove_file(path) {
        Ok(()) => CacheAnswer::Removed,
        Err(error) => {
            tracing::warn!(
                tag = crate::repairing_installed_packages::package_repair_prewarm_job_names::TAG,
                message = format!(
                    "{} could not be removed, so a CMake cache stays in the copy ({error})",
                    path.display()
                )
                .as_str(),
            );
            CacheAnswer::LeftBecauseNotRemoved
        }
    };
}

/// The controls of this file stay out of the release library.
#[cfg(test)]
#[path = "package_repair_tree_clone_cmake_cache_tests.rs"]
mod tests;

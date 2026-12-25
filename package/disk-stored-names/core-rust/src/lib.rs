//! Gives each named path the spelling its folders store on disk.
//! A path comes in and the same path with each part named as the folder lists it goes out.
//! Symbolic links keep the names they were named with.

/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The caller's path is read and not taken from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// Import the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The answer is built part by part and outlives the borrows it was made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// The macOS reader of one stored name.
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod macos;

/// The Windows reader of one stored name.
#[cfg(windows)]
#[path = "windows.rs"]
mod windows;

/// What:
///     `pub fn stored_names(path: &Path) -> PathBuf` gives `path` with every part named as its folder
///     stores the entry.
/// Why:
///     Finder and a terminal may spell a name in another normalization or another case,
///     while a folder listing and the player compare names byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedNames(path: string): string
/// ```
pub fn stored_names(path: &Path) -> PathBuf {
    // The system's own stored spelling is asked only where it can differ from the named one.
    #[cfg(target_os = "macos")]
    {
        return macos::stored_names(path);
    }
    #[cfg(windows)]
    {
        return windows::stored_names(path);
    }
    // On Linux and the other systems the path itself is the stored spelling.
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        return path.to_path_buf();
    }
}

/// Tests of the stored spelling on real folders.
/// What:
///     `#[cfg(test)]` compiles this module into test builds only;
///     `#[path]` names the file it lives in.
/// Why:
///     Tests stay apart from the small rule they prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './tests';
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

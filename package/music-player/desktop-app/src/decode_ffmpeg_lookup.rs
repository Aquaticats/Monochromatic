//! Finding the `ffmpeg` executable installed on this computer.
//! Relative PATH entries and the media folder are never searched implicitly.

/// Import the path types of the search directories and executable.
use std::path::{
    Path,
    PathBuf,
};

/// Extra directories checked after `PATH` on macOS,
/// where Finder launches usually have a shorter `PATH` than a terminal.
#[cfg(target_os = "macos")]
fn fallback_directories() -> Vec<PathBuf> {
    return vec![
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ];
}

/// No extra directories on systems without the macOS Finder launch gap.
#[cfg(not(target_os = "macos"))]
fn fallback_directories() -> Vec<PathBuf> {
    return Vec::new();
}

/// Directories searched for the installed `ffmpeg` executable.
fn search_directories() -> Vec<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut directories: Vec<PathBuf> = std::env::split_paths(&path)
        .filter(|directory| return directory.is_absolute())
        .collect();
    directories.extend(fallback_directories());
    return directories;
}

/// The executable path in one directory.
fn program_path(directory: &Path) -> PathBuf {
    return directory.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
}

/// Whether the path names an executable file.
fn is_usable_executable(program: &Path) -> bool {
    let Ok(metadata) = program.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        /// Permission bits needed to tell whether the file is executable.
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    return true;
}

/// Every executable path the search tries,
/// in order,
/// whether it exists or not.
pub(super) fn candidate_paths() -> Vec<PathBuf> {
    return search_directories()
        .into_iter()
        .map(|directory| return program_path(&directory))
        .collect();
}

/// The first usable `ffmpeg` executable in the search path.
pub(super) fn installed_ffmpeg() -> Option<PathBuf> {
    return candidate_paths()
        .into_iter()
        .find(|program| return is_usable_executable(program));
}

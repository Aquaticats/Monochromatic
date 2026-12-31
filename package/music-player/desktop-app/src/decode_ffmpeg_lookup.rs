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
    let mut directories: Vec<PathBuf> = Vec::new();
    for directory in std::env::split_paths(&path) {
        if directory.is_absolute() {
            directories.push(directory);
        }
    }
    directories.extend(fallback_directories());
    return directories;
}

/// The executable path of one program in one directory.
fn program_path(
    directory: &Path,
    name: &str,
) -> PathBuf {
    return directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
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

/// Every executable path of one program the search tries,
/// in order,
/// whether it exists or not.
fn candidate_paths_of(name: &str) -> Vec<PathBuf> {
    let mut programs: Vec<PathBuf> = Vec::new();
    for directory in search_directories() {
        programs.push(program_path(&directory, name));
    }
    return programs;
}

/// Every executable path the search tries for `ffmpeg`,
/// in order,
/// whether it exists or not.
#[cfg(test)]
pub(crate) fn candidate_paths() -> Vec<PathBuf> {
    return candidate_paths_of("ffmpeg");
}

/// The first usable executable of one program in the search path.
fn installed_program(name: &str) -> Option<PathBuf> {
    for program in candidate_paths_of(name) {
        if is_usable_executable(&program) {
            return Some(program);
        }
    }
    return None;
}

/// The first usable `ffmpeg` executable in the search path.
#[cfg(test)]
pub(super) fn installed_ffmpeg() -> Option<PathBuf> {
    return installed_program("ffmpeg");
}

/// The first usable `ffprobe` executable in the search path.
pub(crate) fn installed_ffprobe() -> Option<PathBuf> {
    return installed_program("ffprobe");
}

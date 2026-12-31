//! What:
//!  The per-user scratch folder this tool uses on each system.
//! Why:
//!  Linux and macOS keep an absolute `XDG_CACHE_HOME` or `.cache` in the home folder,
//!  while Windows keeps caches in `%LOCALAPPDATA%\monochromatic-dev\monochromatic-lint`
//!  and takes an absolute XDG value too.
//!  The system and the environment values are inputs,
//!  so tests on Linux can check the Windows rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CachePlatform = 'xdg-unix' | 'macos' | 'windows';
//! function scratchDirectoryFrom(
//!   platform: CachePlatform,
//!   xdgCacheHome?: string,
//!   home?: string,
//!   localAppData?: string,
//! ): string | undefined;
//! ```

/// Import the borrowed operating-system text of environment values and the home folder.
/// What:
///  `OsStr` is a borrowed path or environment value in the operating system's own encoding,
///  which need not be valid UTF-8;
///  its siblings `OsString` own the bytes and `str` is always UTF-8 text.
/// Why:
///  Environment values and the home folder are compared and joined without assuming UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsStr;
/// Import the native paths the folder names are joined into.
/// What:
///  `Path` is a borrowed file path and `PathBuf` owns one;
///  their sibling `String` would lose the path type's methods.
/// Why:
///  The folder is built by joining platform folder names under a base path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The folder name of this tool's scratch files below its cache folder.
/// Why:
///  Both the Unix cache folder and the Windows publisher folder put the scratch files in this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_DIRECTORY_NAME = 'monochromatic-lint';
/// ```
const SCRATCH_DIRECTORY_NAME: &str = "monochromatic-lint";

/// What:
///  The folder that holds every tool of this publisher below a Windows cache root.
/// Why:
///  Windows programs keep their files below the publisher's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_PUBLISHER_DIRECTORY = 'monochromatic-dev';
/// ```
const WINDOWS_PUBLISHER_DIRECTORY: &str = "monochromatic-dev";

/// What:
///  Which system's folder rule names the per-user cache directory.
/// Why:
///  Linux and macOS keep an absolute `XDG_CACHE_HOME` or `.cache` in the home folder,
///  while Windows uses `%LOCALAPPDATA%` below the publisher's folder;
///  the system is an input so tests on Linux can check the Windows rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachePlatform = 'xdg-unix' | 'macos' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CachePlatform {
    /// What:
    /// Linux and other XDG Unix systems.
    /// Why:
    /// They keep `.cache` in the home folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'xdg-unix';
    /// ```
    XdgUnix,
    /// What:
    /// macOS.
    /// Why:
    /// It keeps the same `.cache` folder under the home directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'macos';
    /// ```
    Macos,
    /// What:
    /// Windows.
    /// Why:
    /// It keeps caches under `%LOCALAPPDATA%` below the publisher's folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'windows';
    /// ```
    Windows,
}

/// What:
///  Names the system this binary was built for.
/// Why:
///  Production reads the folder rule for its own system,
///  while tests pass the system directly without changing process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentCachePlatform(): CachePlatform {
///   if (process.platform === 'darwin') return 'macos';
///   if (process.platform === 'win32') return 'windows';
///   return 'xdg-unix';
/// }
/// ```
pub(crate) fn current_cache_platform() -> CachePlatform {
    // What: `cfg!(target_os = "macos")` is a compile-time test turned into a boolean.
    // Why: macOS selects its own variant even though it shares the `.cache` rule with Linux.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'darwin') return 'macos';
    // ```
    if cfg!(target_os = "macos") {
        return CachePlatform::Macos;
    }
    // What: `cfg!(target_os = "windows")` selects the Windows folder rule.
    // Why: Windows uses `LOCALAPPDATA` and only an absolute XDG variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'win32') return 'windows';
    // ```
    if cfg!(target_os = "windows") {
        return CachePlatform::Windows;
    }
    // What: `CachePlatform::XdgUnix` is the remaining Unix rule.
    // Why: Linux and the other Unix systems read XDG and the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'xdg-unix';
    // ```
    return CachePlatform::XdgUnix;
}

/// What:
///  The `.cache` folder in a home directory.
/// Why:
///  A named function can stand in for the closure that `Option::map` would run over the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheDirectory(home: Path): Path;
/// ```
fn cache_directory(home: &Path) -> PathBuf {
    return home.join(".cache");
}

/// What:
///  This tool's scratch folder in a cache folder.
/// Why:
///  A named function can stand in for the closure that `Option::map` would run over the cache folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchDirectory(cache: Path): Path;
/// ```
fn scratch_directory(cache: &Path) -> PathBuf {
    return cache.join(SCRATCH_DIRECTORY_NAME);
}

/// What:
///  The scratch folder for one system and its environment values.
/// Why:
///  The folder rule takes the system and variables as inputs,
///  so tests on Linux can check the Windows folder without changing process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchDirectoryFrom(
///   platform: CachePlatform,
///   xdgCacheHome?: string,
///   home?: string,
///   localAppData?: string,
/// ): string | undefined
/// ```
pub(crate) fn scratch_directory_from(
    platform: CachePlatform,
    xdg_cache_home: Option<&OsStr>,
    home: Option<&OsStr>,
    local_app_data: Option<&OsStr>,
) -> Option<PathBuf> {
    // What: Windows chooses an absolute XDG or local application-data root below the publisher's folder.
    // Why: Windows uses `%LOCALAPPDATA%` by default and an absolute XDG variable wins there too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (platform === 'windows') {
    //   const root = absoluteWindowsPath(xdgCacheHome) ?? absoluteWindowsPath(localAppData);
    //   return root ? joinWindows(root, 'monochromatic-dev', 'monochromatic-lint') : undefined;
    // }
    // ```
    if platform == CachePlatform::Windows {
        // What: The root chosen by an absolute XDG variable, or else by an absolute `LOCALAPPDATA`.
        // Why: A relative root would put the cache in an unknown current folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = absoluteWindowsPath(xdgCacheHome) ?? absoluteWindowsPath(localAppData);
        // ```
        let root: PathBuf = if let Some(xdg) = xdg_cache_home
            && let Some(path) = platform_absolute_path(xdg, platform)
        {
            // `path` is the absolute Windows path the XDG variable names.
            path
        } else if let Some(local) = local_app_data
            && let Some(path) = platform_absolute_path(local, platform)
        {
            // `path` is the absolute Windows path `LOCALAPPDATA` names.
            path
        } else {
            // `return None` says no absolute Windows cache root is known.
            return None;
        };
        // What: The joined `<root>\monochromatic-dev\monochromatic-lint` path.
        // Why: Windows programs keep their files below the publisher's name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return joinWindows(root, 'monochromatic-dev', 'monochromatic-lint');
        // ```
        return Some(windows_folder_under(
            root.as_os_str(),
            &[WINDOWS_PUBLISHER_DIRECTORY, SCRATCH_DIRECTORY_NAME],
        ));
    }
    // What: On Linux and macOS an absolute XDG cache folder wins over the home `.cache` folder.
    // Why: The existing folder must not change there, while a relative XDG value is not a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (xdgCacheHome && isAbsolute(xdgCacheHome)) return join(xdgCacheHome, 'monochromatic-lint');
    // ```
    if let Some(xdg) = xdg_cache_home
        && let Some(path) = platform_absolute_path(xdg, platform)
    {
        // `scratch_directory(path.as_path())` appends this tool's folder to the XDG cache folder.
        return Some(scratch_directory(path.as_path()));
    }
    // What: The home folder the fallback cache folder lives in.
    // Why: Without one there is no folder to put scratch files in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homeFolder = home;
    // if (!homeFolder) return undefined;
    // ```
    // What: `home?` takes the folder out of the option, or returns `None` from this function when it is absent.
    // Why: Clippy asks for `?` instead of a match returning `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homeFolder = home!
    // if (!homeFolder) return undefined;
    // ```
    let home_folder: &Path = Path::new(home?);
    // What: The fallback `.cache` folder in the home directory.
    // Why: Linux and macOS keep their cache there when no absolute XDG variable is set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = join(homeFolder, '.cache');
    // ```
    let cache: PathBuf = cache_directory(home_folder);
    // `scratch_directory(cache.as_path())` appends this tool's folder.
    // Why: The caller gets the tool's scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(cache, 'monochromatic-lint');
    // ```
    return Some(scratch_directory(cache.as_path()));
}

/// What:
///  A path from an environment value when that value is absolute under the given system's rules,
///  or nothing when it is not.
/// Why:
///  Windows accepts a drive root or a UNC path as absolute,
///  which the host's `Path::is_absolute` cannot answer on a Linux test machine,
///  and a relative XDG value is not a cache folder by the specification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function platformAbsolutePath(value: string, platform: CachePlatform): string | undefined {
///   if (platform !== 'windows') return isAbsolute(value) ? value : undefined;
///   return /^[A-Za-z]:[\\/]/.test(value) || value.startsWith('\\\\') || value.startsWith('//') ? value : undefined;
/// }
/// ```
fn platform_absolute_path(
    value: &OsStr,
    platform: CachePlatform,
) -> Option<PathBuf> {
    // What: A path in the host's own absolute-path rule.
    // Why: Linux and macOS test and production use their own path rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = value;
    // ```
    let path: PathBuf = PathBuf::from(value);
    if platform != CachePlatform::Windows {
        if path.is_absolute() {
            return Some(path);
        }
        return None;
    }
    // What: The text Windows path prefixes are read from.
    // Why: Drive and UNC prefixes are plain ASCII characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rendered = value;
    // ```
    let rendered = value.to_string_lossy();
    // What: The bytes of the rendered path.
    // Why: The prefix checks read single ASCII characters by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new TextEncoder().encode(rendered);
    // ```
    let bytes: &[u8] = rendered.as_bytes();
    // What: Whether the path starts with a drive letter, a colon and a separator.
    // Why: `C:\cache` and `C:/cache` are absolute Windows paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasDriveRoot = bytes.length >= 3
    //   && /[A-Za-z]/.test(String.fromCharCode(bytes[0]))
    //   && bytes[1] === 58
    //   && (bytes[2] === 92 || bytes[2] === 47);
    // ```
    let has_drive_root: bool = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/');
    // What: Whether the path starts with two Windows or Unix separators.
    // Why: `\\server\share` and `//server/share` are absolute UNC paths on Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasUncRoot = rendered.startsWith('\\\\') || rendered.startsWith('//');
    // ```
    let has_unc_root: bool = rendered.starts_with("\\\\") || rendered.starts_with("//");
    // What: Whether one of the two Windows absolute forms matched.
    // Why: Only then is the environment value a usable cache root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hasDriveRoot || hasUncRoot) return path;
    // return undefined;
    // ```
    if has_drive_root || has_unc_root {
        return Some(path);
    }
    return None;
}

/// What:
///  Joins folder names below a Windows base path with backslashes.
/// Why:
///  A Linux test machine would spell `PathBuf::join` with `/`,
///  while the folder Windows uses has backslashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsFolderUnder(base: string, folderNames: string[]): string {
///   let joined = base.replace(/[\\/]+$/, '');
///   for (const name of folderNames) joined += '\\' + name;
///   return joined;
/// }
/// ```
fn windows_folder_under(
    base: &OsStr,
    folder_names: &[&str],
) -> PathBuf {
    // What: The base text without trailing Windows or Unix separators.
    // Why: A base ending in a separator must not gain a second one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let joined = base.replace(/[\\/]+$/, '');
    // ```
    let mut joined: String = base
        .to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_string();
    for folder_name in folder_names {
        // What: One backslash and the next folder name.
        // Why: Windows spells each level with a backslash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // joined += '\\' + folderName;
        // ```
        joined.push('\\');
        joined.push_str(*folder_name);
    }
    return PathBuf::from(joined);
}

/// Controls of the scratch folder rule stay outside release artifacts.
#[cfg(test)]
#[path = "closure_scratch_directory_tests.rs"]
mod tests;

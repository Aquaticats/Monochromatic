//! What:
//! The cache,
//! store and build folders of the package managers for one environment and folder.
//! Why:
//! The Git wrapper's worktree guard and the doctor's coverage check ask chromapm for them,
//! so those programs name uv's,
//! Cargo's and pnpm's folders nowhere themselves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folders = cacheFolders(environment, platform, folder);
//! process.stdout.write(renderCacheFolders(folders));
//! ```

/// Imports the owned operating-system text type,
/// whose value keeps bytes that are no UTF-8.
use std::ffi::OsString;
/// Imports the traits that read and build operating-system text from bytes.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// The pnpm store rules.
#[path = "cache_folders_pnpm.rs"]
mod pnpm;

/// What:
/// The platform whose conventions a manager follows.
/// Why:
/// uv and pnpm each keep an older macOS folder,
/// and naming the platform lets one control ask for either answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Platform = 'unix' | 'macos';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    /// Linux and every other Unix system but macOS.
    Unix,
    /// macOS.
    MacOs,
}

/// What:
/// One folder,
/// its owner and its kind.
/// Why:
/// A program reading the answer compares folders and names which manager owns one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheFolder = { owner: string; kind: string; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheFolder {
    /// The package manager that owns the folder (`uv`,
    /// `cargo` or `pnpm`).
    pub owner: &'static str,
    /// What the folder holds (`cache`,
    /// `store`,
    /// `build`,
    /// `build-script-output` or `registry`).
    pub kind: &'static str,
    /// The folder's path as the environment and folder named it.
    pub path: PathBuf,
}

/// What:
/// The lookup of one environment variable,
/// able to return bytes that are no UTF-8.
/// Why:
/// A path in the environment may hold any byte,
/// and `EnvMap` keeps only text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variable = (name: string) => Buffer | undefined;
/// ```
pub type Variable<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// The value of one variable when it is set and not empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonEmpty = (variable: Variable, name: string): Buffer | undefined => {
///   const value = variable(name); return value && value.length > 0 ? value : undefined;
/// };
/// ```
fn non_empty(
    variable: Variable,
    name: &str,
) -> Option<OsString> {
    let value: OsString = variable(name)?;
    if value.is_empty() {
        return None;
    }
    return Some(value);
}

/// One value resolved against the folder,
/// as Cargo and pnpm resolve relative paths against the current folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolvedAgainst = (base: string | undefined, value: Buffer): string => {
///   const path = value.toString(); return isAbsolute(path) || !base ? path : join(base, path);
/// };
/// ```
fn resolved_against(
    base: Option<&Path>,
    value: OsString,
) -> PathBuf {
    let path: PathBuf = PathBuf::from(value);
    if path.is_absolute() {
        return path;
    }
    return match base {
        Some(directory) => directory.join(path),
        None => path,
    };
}

/// uv's cache folder in uv's own order:
/// `UV_CACHE_DIR`,
/// then on macOS `HOME/Library/Caches/uv` when that directory already exists,
/// then `XDG_CACHE_HOME/uv` for an absolute value,
/// then `HOME/.cache/uv`;
/// an empty value counts as unset.
/// Why:
/// uv's `Cache::from_settings` and `uv_dirs` set this order
/// (`doc/troubleshooting/uv-cache-directory-per-platform.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uvCache(variable: Variable, platform: Platform, home?: string): string | undefined;
/// ```
fn uv_cache(
    variable: Variable,
    platform: Platform,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(explicit) = non_empty(variable, "UV_CACHE_DIR") {
        return Some(PathBuf::from(explicit));
    }
    if platform == Platform::MacOs
        && let Some(home_directory) = home
    {
        let library: PathBuf = home_directory.join("Library").join("Caches").join("uv");
        if library.exists() {
            return Some(library);
        }
    }
    if let Some(cache_home) = non_empty(variable, "XDG_CACHE_HOME") {
        let path: PathBuf = PathBuf::from(cache_home);
        if path.is_absolute() {
            return Some(path.join("uv"));
        }
    }
    return match home {
        Some(home_directory) => Some(home_directory.join(".cache").join("uv")),
        None => None,
    };
}

/// Cargo's build directory:
/// `CARGO_BUILD_BUILD_DIR`,
/// then the target directory `CARGO_TARGET_DIR`
/// and its configuration variable `CARGO_BUILD_TARGET_DIR`;
/// `build.build-dir` defaults to `build.target-dir`,
/// and `CARGO_TARGET_DIR` wins over `CARGO_BUILD_TARGET_DIR`
/// (Cargo `src/context/mod.rs`,
/// `target_dir`,
/// and the config reference,
/// `build.target-dir` and `build.build-dir`).
/// A relative value is resolved against the folder,
/// as Cargo resolves it against its working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoBuildDir(variable: Variable, base?: string): string | undefined;
/// ```
fn cargo_build_dir(
    variable: Variable,
    base: Option<&Path>,
) -> Option<PathBuf> {
    for name in [
        "CARGO_BUILD_BUILD_DIR",
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
    ] {
        if let Some(value) = non_empty(variable, name) {
            return Some(resolved_against(base, value));
        }
    }
    return None;
}

/// Cargo's registry cache:
/// `<CARGO_HOME>/registry`,
/// with `CARGO_HOME` defaulting to `HOME/.cargo`
/// (Cargo's environment variables page,
/// `CARGO_HOME`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoRegistry(variable: Variable, base?: string, home?: string): string | undefined;
/// ```
fn cargo_registry(
    variable: Variable,
    base: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let cargo_home: PathBuf = match non_empty(variable, "CARGO_HOME") {
        Some(value) => resolved_against(base, value),
        None => home?.join(".cargo"),
    };
    return Some(cargo_home.join("registry"));
}

/// What:
/// The folders uv,
/// Cargo and pnpm use for `variable`,
/// `platform` and `folder`.
/// Why:
/// Both callers read one answer,
/// so neither names a manager's folder rule itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cacheFolders(variable: Variable, platform: Platform, folder?: string): CacheFolder[];
/// ```
pub fn cache_folders(
    variable: Variable,
    platform: Platform,
    folder: Option<&Path>,
) -> Vec<CacheFolder> {
    let home: Option<PathBuf> = non_empty(variable, "HOME").map(PathBuf::from);
    let base: Option<PathBuf> = match folder {
        Some(directory) => Some(directory.to_path_buf()),
        None => std::env::current_dir().ok(),
    };
    let base_directory: Option<&Path> = base.as_deref();
    let mut folders: Vec<CacheFolder> = Vec::new();
    if let Some(path) = uv_cache(variable, platform, home.as_deref()) {
        folders.push(CacheFolder {
            owner: "uv",
            kind: "cache",
            path,
        });
    }
    if let Some(output) = non_empty(variable, "OUT_DIR") {
        folders.push(CacheFolder {
            owner: "cargo",
            kind: "build-script-output",
            path: PathBuf::from(output),
        });
    }
    if let Some(path) = cargo_build_dir(variable, base_directory) {
        folders.push(CacheFolder {
            owner: "cargo",
            kind: "build",
            path,
        });
    }
    if let Some(path) = cargo_registry(variable, base_directory, home.as_deref()) {
        folders.push(CacheFolder {
            owner: "cargo",
            kind: "registry",
            path,
        });
    }
    if let Some(path) = pnpm::pnpm_store(variable, platform, base_directory, home.as_deref()) {
        folders.push(CacheFolder {
            owner: "pnpm",
            kind: "store",
            path,
        });
    }
    return folders;
}

/// Whether one path byte is written as itself in the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = (byte: number): boolean => /[A-Za-z0-9._~\-\/]/.test(String.fromCharCode(byte));
/// ```
fn is_kept_in_the_report(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte);
}

/// One path's bytes written percent-encoded on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushEncoded = (text: string[], bytes: Buffer): void => { for (const byte of bytes) text.push(kept(byte) ? String.fromCharCode(byte) : `%${byte.toString(16).padStart(2, '0').toUpperCase()}`); };
/// ```
fn push_percent_encoded(
    text: &mut String,
    bytes: &[u8],
) {
    let hex: &[u8; 16] = b"0123456789ABCDEF";
    for byte in bytes {
        if is_kept_in_the_report(*byte) {
            text.push(char::from(*byte));
        } else {
            text.push('%');
            text.push(char::from(hex[usize::from(*byte >> 4)]));
            text.push(char::from(hex[usize::from(*byte & 0x0f)]));
        }
    }
}

/// What:
/// The report text:
/// one tab-separated line per folder with its path percent-encoded.
/// Why:
/// A space,
/// a line break or a byte that is no UTF-8 stays unambiguous on the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function renderCacheFolders(folders: CacheFolder[]): string;
/// ```
pub fn render_cache_folders(folders: &[CacheFolder]) -> String {
    let mut text: String = String::new();
    for folder in folders {
        text.push_str(folder.owner);
        text.push('\t');
        text.push_str(folder.kind);
        text.push('\t');
        push_percent_encoded(&mut text, folder.path.as_os_str().as_bytes());
        text.push('\n');
    }
    return text;
}

/// What:
/// The platform this build runs on.
/// Why:
/// The command answers for its own platform while a control asks for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function platformThisBuildRunsOn(): Platform;
/// ```
pub fn platform_this_build_runs_on() -> Platform {
    if cfg!(target_os = "macos") {
        return Platform::MacOs;
    }
    return Platform::Unix;
}

/// The controls of the manager rules.
#[cfg(test)]
#[path = "cache_folders_tests.rs"]
mod tests;

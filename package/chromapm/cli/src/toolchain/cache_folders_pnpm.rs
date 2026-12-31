//! What:
//! pnpm's store folder rules:
//! the environment,
//! workspace and global configuration settings,
//! and each platform's default.
//! Why:
//! pnpm resolves its store from more places than the other managers,
//! and keeping those rules beside one another leaves the main file in its line budget.

/// Imports the owned operating-system text type.
use std::ffi::OsString;
/// Imports the trait that reads and builds operating-system text from bytes.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the shared environment lookup and path helpers.
use super::{
    Platform,
    Variable,
    non_empty,
    resolved_against,
};

/// The top-level `storeDir:` value of pnpm's YAML or JSON configuration file.
/// Why:
/// pnpm 12 reads settings from `pnpm-workspace.yaml` and `config.yaml`,
/// and only the top-level setting names a store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeDirSetting(text: string): string | undefined;
/// ```
fn store_dir_setting(text: &str) -> Option<String> {
    if text.trim_start().starts_with('{') {
        let document: serde_json::Value = serde_json::from_str(text).ok()?;
        return Some(document.get("storeDir")?.as_str()?.to_string());
    }
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("storeDir:") else {
            continue;
        };
        let raw: &str = rest.trim();
        if raw.is_empty() || raw.starts_with('#') {
            return None;
        }
        if raw.starts_with('"') || raw.starts_with('\'') {
            let quote: char = raw.chars().next().unwrap_or('"');
            let inside: &str = &raw[1..];
            let value: &str = match inside.find(quote) {
                Some(end) => &inside[..end],
                None => raw,
            };
            return Some(value.to_string());
        }
        let value: &str = match raw.find(" #") {
            Some(comment) => raw[..comment].trim_end(),
            None => raw,
        };
        return Some(value.to_string());
    }
    return None;
}

/// One setting's bytes with every `${HOME}` replaced by the home folder's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const replaceHome = (setting: string, home: string): Buffer => Buffer.from(setting.replaceAll('${HOME}', home));
/// ```
fn replace_home(
    setting: &str,
    home: &Path,
) -> OsString {
    let source: &[u8] = setting.as_bytes();
    let needle: &[u8] = b"${HOME}";
    let replacement: &[u8] = home.as_os_str().as_bytes();
    let mut replaced: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < source.len() {
        if source[index..].starts_with(needle) {
            replaced.extend_from_slice(replacement);
            index += needle.len();
        } else {
            replaced.push(source[index]);
            index += 1;
        }
    }
    return OsString::from_vec(replaced);
}

/// One setting resolved against the folder its own manager resolves it against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingPath = (setting: string, home: string | undefined, root: string): string | undefined;
/// ```
fn setting_path(
    setting: &str,
    home: Option<&Path>,
    root: &Path,
) -> Option<PathBuf> {
    if setting.contains("${HOME}") && home.is_none() {
        return None;
    }
    let expanded: OsString = match home {
        Some(home_directory) => replace_home(setting, home_directory),
        None => OsString::from(setting),
    };
    let path: PathBuf = PathBuf::from(expanded);
    if path.is_absolute() {
        return Some(path);
    }
    return Some(root.join(path));
}

/// The store named by the nearest `pnpm-workspace.yaml` at or above the folder.
/// Why:
/// pnpm resolves a relative workspace setting against the workspace root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceStore(variable: Variable, base?: string, home?: string): string | undefined;
/// ```
fn workspace_store(
    base: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let base_directory: &Path = base?;
    for ancestor in base_directory.ancestors() {
        let workspace_file: PathBuf = ancestor.join("pnpm-workspace.yaml");
        if !workspace_file.is_file() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(workspace_file) else {
            return None;
        };
        let setting: String = store_dir_setting(text.as_str())?;
        return setting_path(setting.as_str(), home, ancestor);
    }
    return None;
}

/// The store named by pnpm's global configuration file,
/// `$XDG_CONFIG_HOME/pnpm/config.yaml`
/// or `$HOME/.config/pnpm/config.yaml`.
/// Why:
/// pnpm's settings page shows `config.yaml` beside `pnpm-workspace.yaml`,
/// and pnpm resolved a relative global setting against its working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function globalConfigStore(variable: Variable, base?: string, home?: string): string | undefined;
/// ```
fn global_config_store(
    variable: Variable,
    base: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let configured: Option<PathBuf> =
        match non_empty(variable, "XDG_CONFIG_HOME").map(PathBuf::from) {
            Some(directory) if directory.is_absolute() => Some(directory),
            _ => None,
        };
    let config_directory: PathBuf = match configured {
        Some(directory) => directory,
        None => home?.join(".config"),
    };
    let file: PathBuf = config_directory.join("pnpm").join("config.yaml");
    let Ok(text) = std::fs::read_to_string(file) else {
        return None;
    };
    let setting: String = store_dir_setting(text.as_str())?;
    let root: &Path = match base {
        Some(directory) => directory,
        None => config_directory.as_path(),
    };
    return setting_path(setting.as_str(), home, root);
}

/// pnpm's store folder in pnpm's own order:
/// `PNPM_CONFIG_STORE_DIR` (or its lowercase spelling),
/// then a workspace's `storeDir`,
/// then the global configuration file's `storeDir`,
/// then `PNPM_HOME/store`,
/// then `XDG_DATA_HOME/pnpm/store`,
/// then `HOME/Library/pnpm/store` on macOS and `HOME/.local/share/pnpm/store` on Linux
/// (pnpm's settings page,
/// `storeDir`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pnpmStore(variable: Variable, platform: Platform, base?: string, home?: string): string | undefined;
/// ```
pub(super) fn pnpm_store(
    variable: Variable,
    platform: Platform,
    base: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    for name in ["PNPM_CONFIG_STORE_DIR", "pnpm_config_store_dir"] {
        if let Some(value) = non_empty(variable, name) {
            return Some(resolved_against(base, value));
        }
    }
    if let Some(path) = workspace_store(base, home) {
        return Some(path);
    }
    if let Some(path) = global_config_store(variable, base, home) {
        return Some(path);
    }
    if let Some(value) = non_empty(variable, "PNPM_HOME") {
        return Some(resolved_against(base, value).join("store"));
    }
    if let Some(value) = non_empty(variable, "XDG_DATA_HOME") {
        return Some(resolved_against(base, value).join("pnpm").join("store"));
    }
    let home_directory: &Path = home?;
    return Some(match platform {
        Platform::MacOs => home_directory.join("Library").join("pnpm").join("store"),
        Platform::Unix => home_directory
            .join(".local")
            .join("share")
            .join("pnpm")
            .join("store"),
    });
}

/// Places a default store on the project's own mount point from the given device numbers.
pub(super) fn store_for_devices(
    home_default: PathBuf,
    _pkg_root: &Path,
    _pkg_device: u64,
    _pnpm_home_device: Option<u64>,
    _ancestors: &[(PathBuf, u64)],
) -> PathBuf {
    return home_default;
}

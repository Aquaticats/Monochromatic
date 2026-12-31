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
/// Imports the trait that reads a file system device number.
use std::os::unix::fs::MetadataExt;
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

/// The nearest folder at or above `base` that holds a `pnpm-workspace.yaml`.
/// Why:
/// pnpm finds its workspace root by walking up to the first such file.
fn workspace_directory(base: &Path) -> Option<PathBuf> {
    for ancestor in base.ancestors() {
        if ancestor.join("pnpm-workspace.yaml").is_file() {
            return Some(ancestor.to_path_buf());
        }
    }
    return None;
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
    let directory: PathBuf = workspace_directory(base?)?;
    let Ok(text) = std::fs::read_to_string(directory.join("pnpm-workspace.yaml")) else {
        return None;
    };
    let setting: String = store_dir_setting(text.as_str())?;
    return setting_path(setting.as_str(), home, &directory);
}

/// The store named by pnpm's global configuration file,
/// `$XDG_CONFIG_HOME/pnpm/config.yaml`,
/// `$HOME/Library/Preferences/pnpm/config.yaml` on macOS
/// or `$HOME/.config/pnpm/config.yaml` elsewhere.
/// Why:
/// pnpm takes a set `XDG_CONFIG_HOME` as it stands,
/// also when it is relative,
/// and its macOS preferences folder replaces `~/.config`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function globalConfigStore(variable: Variable, platform: Platform, base?: string, home?: string): string | undefined;
/// ```
fn global_config_store(
    variable: Variable,
    platform: Platform,
    base: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let configured: PathBuf = match non_empty(variable, "XDG_CONFIG_HOME") {
        Some(directory) => PathBuf::from(directory).join("pnpm"),
        None => match platform {
            Platform::MacOs => home?.join("Library").join("Preferences").join("pnpm"),
            Platform::Unix => home?.join(".config").join("pnpm"),
        },
    };
    let config_directory: PathBuf = if configured.is_absolute() {
        configured
    } else {
        match base {
            Some(directory) => directory.join(configured),
            None => configured,
        }
    };
    let Ok(text) = std::fs::read_to_string(config_directory.join("config.yaml")) else {
        return None;
    };
    let setting: String = store_dir_setting(text.as_str())?;
    let root: &Path = match base {
        Some(directory) => directory,
        None => config_directory.as_path(),
    };
    return setting_path(setting.as_str(), home, root);
}

/// Places a default store on the project's own mount point from the given device numbers.
pub(super) fn store_for_devices(
    home_default: PathBuf,
    pkg_root: &Path,
    pkg_device: u64,
    pnpm_home_device: Option<u64>,
    ancestors: &[(PathBuf, u64)],
) -> PathBuf {
    if pnpm_home_device == Some(pkg_device) {
        return home_default;
    }
    let mut found: Option<usize> = None;
    for (index, (_, device)) in ancestors.iter().enumerate() {
        if *device == pkg_device {
            found = Some(index);
            break;
        }
    }
    let Some(index) = found else {
        return home_default;
    };
    let mount_point: &Path = ancestors[index].0.as_path();
    let chosen: &Path = match index.checked_sub(1) {
        Some(parent_index) if parent_index > 0 && ancestors[parent_index].1 == pkg_device => {
            ancestors[parent_index].0.as_path()
        }
        _ => mount_point,
    };
    if chosen == pkg_root {
        return pkg_root.join("node_modules").join(".pnpm-store");
    }
    return chosen.join(".pnpm-store");
}

/// The device number of a path,
/// following links.
fn device_of(path: &Path) -> Option<u64> {
    let Ok(metadata) = std::fs::metadata(path) else {
        return None;
    };
    return Some(metadata.dev());
}

/// The device number where a directory will be created.
fn existing_device(path: &Path) -> Option<u64> {
    for ancestor in path.ancestors() {
        if let Some(device) = device_of(ancestor) {
            return Some(device);
        }
    }
    return None;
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
    if let Some(path) = global_config_store(variable, platform, base, home) {
        return Some(path);
    }
    let home_default: PathBuf = if let Some(value) = non_empty(variable, "PNPM_HOME") {
        resolved_against(base, value).join("store")
    } else if let Some(value) = non_empty(variable, "XDG_DATA_HOME") {
        resolved_against(base, value).join("pnpm").join("store")
    } else {
        let home_directory: &Path = home?;
        match platform {
            Platform::MacOs => home_directory.join("Library").join("pnpm").join("store"),
            Platform::Unix => home_directory
                .join(".local")
                .join("share")
                .join("pnpm")
                .join("store"),
        }
    };
    let Some(home_directory) = home else {
        return Some(home_default);
    };
    let Some(base_directory) = base else {
        return Some(home_default);
    };
    let candidate: PathBuf = match workspace_directory(base_directory) {
        Some(directory) => directory,
        None => base_directory.to_path_buf(),
    };
    let Ok(project_root) = std::fs::canonicalize(candidate) else {
        return Some(home_default);
    };
    let Some(pkg_device) = device_of(project_root.as_path()) else {
        return Some(home_default);
    };
    let pnpm_home_device: Option<u64> =
        existing_device(home_default.parent().unwrap_or(home_directory));
    let mut ancestors: Vec<(PathBuf, u64)> = Vec::new();
    for ancestor in project_root.ancestors() {
        if let Some(device) = device_of(ancestor) {
            ancestors.push((ancestor.to_path_buf(), device));
        }
    }
    ancestors.reverse();
    return Some(store_for_devices(
        home_default,
        project_root.as_path(),
        pkg_device,
        pnpm_home_device,
        ancestors.as_slice(),
    ));
}

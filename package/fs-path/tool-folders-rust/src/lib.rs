//! Says where one tool of this repository keeps its configuration,
//! state,
//! data and cache on Linux,
//! macOS and Windows.
//! It reads no disk,
//! and the system,
//! the environment and the home folder are inputs,
//! so every system is tested on Linux.

/// Import the borrowed operating-system text of tools,
/// environment values and the home folder.
/// What:
///  `OsStr` is borrowed text in the operating system's own encoding;
///  its siblings `OsString` own those bytes and `str` is always UTF-8 text.
/// Why:
///  Environment values and home folders need not be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: paths are plain strings in TS.
/// ```
use std::ffi::OsStr;
/// Import the owned operating-system text of the environment values.
/// What:
///  `OsString` owns text in the operating system's own encoding;
///  its siblings `OsStr` borrow those bytes and `String` is always UTF-8 text.
/// Why:
///  The environment variables are kept as the process returned them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;
/// Import the native paths the folder names are joined into.
/// What:
///  `Path` is a borrowed file path and `PathBuf` owns one;
///  their sibling `String` would lose the path type's methods.
/// Why:
///  The four folders are returned as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Folder that holds every tool of this repository below each base folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUBLISHER_FOLDER = 'monochromatic-dev';
/// ```
const PUBLISHER_FOLDER: &str = "monochromatic-dev";

/// Where one kind of file lies on each system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderRule = {
///   xdgVariable: string;
///   unixDefault: string;
///   windowsVariable: string;
///   windowsDefault: string;
/// };
/// ```
struct FolderRule {
    /// Variable that wins on every system when it holds an absolute path.
    xdg_variable: &'static str,
    /// Folder below the home folder on Linux and macOS.
    unix_default: &'static str,
    /// Variable in which Windows names the folder.
    windows_variable: &'static str,
    /// Folder below the home folder that this variable names on a Windows nobody changed.
    windows_default: &'static str,
}

/// Rule for configuration,
/// which follows a person to another Windows computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG = { xdgVariable: 'XDG_CONFIG_HOME', unixDefault: '.config', ... };
/// ```
const CONFIG: FolderRule = FolderRule {
    xdg_variable: "XDG_CONFIG_HOME",
    unix_default: ".config",
    windows_variable: "APPDATA",
    windows_default: "AppData\\Roaming",
};

/// Rule for state,
/// such as a record of earlier calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE = { xdgVariable: 'XDG_STATE_HOME', unixDefault: '.local/state', ... };
/// ```
const STATE: FolderRule = FolderRule {
    xdg_variable: "XDG_STATE_HOME",
    unix_default: ".local/state",
    windows_variable: "LOCALAPPDATA",
    windows_default: "AppData\\Local",
};

/// Rule for data,
/// such as programs a tool installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA = { xdgVariable: 'XDG_DATA_HOME', unixDefault: '.local/share', ... };
/// ```
const DATA: FolderRule = FolderRule {
    xdg_variable: "XDG_DATA_HOME",
    unix_default: ".local/share",
    windows_variable: "LOCALAPPDATA",
    windows_default: "AppData\\Local",
};

/// Rule for caches,
/// which may be deleted at any time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE = { xdgVariable: 'XDG_CACHE_HOME', unixDefault: '.cache', ... };
/// ```
const CACHE: FolderRule = FolderRule {
    xdg_variable: "XDG_CACHE_HOME",
    unix_default: ".cache",
    windows_variable: "LOCALAPPDATA",
    windows_default: "AppData\\Local",
};

/// Which system's folder rule names the folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type System = 'xdg-unix' | 'macos' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum System {
    /// Linux and other XDG Unix systems.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'xdg-unix';
    /// ```
    XdgUnix,
    /// macOS,
    /// which has the folders of Linux.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'macos';
    /// ```
    Macos,
    /// Windows,
    /// which uses its own variables and home folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'windows';
    /// ```
    Windows,
}

/// Where the publisher folder lies around the tool folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PublisherPlacement = 'everywhere' | 'windows-only';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublisherPlacement {
    /// `monochromatic-dev/<tool>` on every system,
    /// as the TypeScript twin does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'everywhere';
    /// ```
    Everywhere,
    /// `monochromatic-dev/<tool>` on Windows alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'windows-only';
    /// ```
    WindowsOnly,
}

/// The environment values that may name the base folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = {
///   xdgConfigHome?: string;
///   xdgStateHome?: string;
///   xdgDataHome?: string;
///   xdgCacheHome?: string;
///   appdata?: string;
///   localAppdata?: string;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Environment {
    /// `XDG_CONFIG_HOME`.
    pub xdg_config_home: Option<OsString>,
    /// `XDG_STATE_HOME`.
    pub xdg_state_home: Option<OsString>,
    /// `XDG_DATA_HOME`.
    pub xdg_data_home: Option<OsString>,
    /// `XDG_CACHE_HOME`.
    pub xdg_cache_home: Option<OsString>,
    /// `APPDATA`.
    pub appdata: Option<OsString>,
    /// `LOCALAPPDATA`.
    pub local_appdata: Option<OsString>,
}

/// Reads one variable by its name,
/// as the TypeScript twin reads its environment object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = (environment, variable: string): string | undefined => environment[variable];
/// ```
impl Environment {
    /// Reads one named variable from this environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// environment[variable];
    /// ```
    fn value(
        &self,
        variable: &str,
    ) -> Option<&OsStr> {
        let value: Option<&OsString> = match variable {
            "XDG_CONFIG_HOME" => self.xdg_config_home.as_ref(),
            "XDG_STATE_HOME" => self.xdg_state_home.as_ref(),
            "XDG_DATA_HOME" => self.xdg_data_home.as_ref(),
            "XDG_CACHE_HOME" => self.xdg_cache_home.as_ref(),
            "APPDATA" => self.appdata.as_ref(),
            "LOCALAPPDATA" => self.local_appdata.as_ref(),
            _ => None,
        };
        // `.map(OsString::as_os_str)` borrows the owned text as the borrowed kind.
        return value.map(OsString::as_os_str);
    }
}

/// The four folders of one tool,
/// each absent when its system names no root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolFolders = {
///   config?: string;
///   state?: string;
///   data?: string;
///   cache?: string;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ToolFolders {
    /// Folder of what a person sets.
    pub config: Option<PathBuf>,
    /// Folder of what the tool remembers.
    pub state: Option<PathBuf>,
    /// Folder of what the tool installs or keeps for a person.
    pub data: Option<PathBuf>,
    /// Folder of what the tool can make again.
    pub cache: Option<PathBuf>,
}

/// Says where one tool keeps its configuration,
/// state,
/// data and cache,
/// with `monochromatic-dev/<tool>` on every system as the TypeScript twin does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolFolders(tool: string, platform: System, environment: Environment, home?: string): ToolFolders;
/// ```
pub fn tool_folders(
    tool: &OsStr,
    system: System,
    environment: &Environment,
    home: Option<&OsStr>,
) -> ToolFolders {
    return tool_folders_with_placement(
        tool,
        PublisherPlacement::Everywhere,
        system,
        environment,
        home,
    );
}

/// Says where one tool keeps its configuration,
/// state,
/// data and cache,
/// with the publisher folder placed where the caller chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolFoldersWithPlacement(
///   tool: string,
///   placement: PublisherPlacement,
///   platform: System,
///   environment: Environment,
///   home?: string,
/// ): ToolFolders;
/// ```
pub fn tool_folders_with_placement(
    tool: &OsStr,
    placement: PublisherPlacement,
    system: System,
    environment: &Environment,
    home: Option<&OsStr>,
) -> ToolFolders {
    return ToolFolders {
        config: folder(
            &CONFIG,
            tool,
            placement,
            system,
            environment,
            home,
        ),
        state: folder(
            &STATE,
            tool,
            placement,
            system,
            environment,
            home,
        ),
        data: folder(
            &DATA,
            tool,
            placement,
            system,
            environment,
            home,
        ),
        cache: folder(
            &CACHE,
            tool,
            placement,
            system,
            environment,
            home,
        ),
    };
}

/// Reads this process's system,
/// environment and home folder and answers the four folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolFoldersOfThisProcess(tool: string, placement: PublisherPlacement): ToolFolders;
/// ```
pub fn tool_folders_of_this_process(
    tool: &OsStr,
    placement: PublisherPlacement,
) -> ToolFolders {
    let system: System = current_system();
    let environment: Environment = Environment {
        xdg_config_home: std::env::var_os("XDG_CONFIG_HOME"),
        xdg_state_home: std::env::var_os("XDG_STATE_HOME"),
        xdg_data_home: std::env::var_os("XDG_DATA_HOME"),
        xdg_cache_home: std::env::var_os("XDG_CACHE_HOME"),
        appdata: std::env::var_os("APPDATA"),
        local_appdata: std::env::var_os("LOCALAPPDATA"),
    };
    let home: Option<PathBuf> = std::env::home_dir();
    return tool_folders_with_placement(
        tool,
        placement,
        system,
        &environment,
        home.as_deref().map(Path::as_os_str),
    );
}

/// Names the system this binary was built for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentSystem(): System {
///   if (process.platform === 'darwin') return 'macos';
///   if (process.platform === 'win32') return 'windows';
///   return 'xdg-unix';
/// }
/// ```
fn current_system() -> System {
    if cfg!(target_os = "macos") {
        return System::Macos;
    }
    if cfg!(target_os = "windows") {
        return System::Windows;
    }
    return System::XdgUnix;
}

/// One folder kind's base folder,
/// chosen by the system's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseFolder(rule: FolderRule, system: System, environment: Environment, home?: string): string | undefined;
/// ```
fn base_folder(
    rule: &FolderRule,
    system: System,
    environment: &Environment,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    if system == System::Windows {
        if let Some(xdg) = environment.value(rule.xdg_variable)
            && let Some(path) = windows_absolute_path(xdg)
        {
            return Some(path);
        }
        if let Some(windows) = environment.value(rule.windows_variable)
            && let Some(path) = windows_absolute_path(windows)
        {
            return Some(path);
        }
        let home_folder: &OsStr = match home {
            Some(value) => value,
            None => return None,
        };
        return Some(join_windows(
            home_folder,
            &[OsStr::new(rule.windows_default)],
        ));
    }
    if let Some(xdg) = environment.value(rule.xdg_variable)
        && let Some(path) = posix_absolute_path(xdg)
    {
        return Some(path);
    }
    let home_folder: &OsStr = match home {
        Some(value) => value,
        None => return None,
    };
    return Some(join_posix(home_folder, &[OsStr::new(rule.unix_default)]));
}

/// One tool folder below its kind's base folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folder(rule, tool, placement, system, environment, home): string | undefined {
///   const base = baseFolder(rule, system, environment, home);
///   if (!base) return undefined;
///   const names = hasPublisher(placement, system) ? ['monochromatic-dev', tool] : [tool];
///   return (system === 'windows' ? win32 : posix).join(base, ...names);
/// }
/// ```
fn folder(
    rule: &FolderRule,
    tool: &OsStr,
    placement: PublisherPlacement,
    system: System,
    environment: &Environment,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    let base: PathBuf = match base_folder(rule, system, environment, home) {
        Some(path) => path,
        None => return None,
    };
    let has_publisher: bool = placement == PublisherPlacement::Everywhere
        || (placement == PublisherPlacement::WindowsOnly && system == System::Windows);
    if has_publisher {
        let names: [&OsStr; 2] = [OsStr::new(PUBLISHER_FOLDER), tool];
        if system == System::Windows {
            return Some(join_windows(base.as_os_str(), &names));
        }
        return Some(join_posix(base.as_os_str(), &names));
    }
    let names: [&OsStr; 1] = [tool];
    if system == System::Windows {
        return Some(join_windows(base.as_os_str(), &names));
    }
    return Some(join_posix(base.as_os_str(), &names));
}

/// A path when an environment value names an absolute Unix path,
/// or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function posixAbsolutePath(value: string): string | undefined {
///   return value.startsWith('/') ? value : undefined;
/// }
/// ```
fn posix_absolute_path(value: &OsStr) -> Option<PathBuf> {
    let text = value.to_string_lossy();
    if !text.starts_with('/') {
        return None;
    }
    return Some(PathBuf::from(value));
}

/// A path when an environment value names an absolute Windows path,
/// or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsAbsolutePath(value: string): string | undefined {
///   const { root } = win32.parse(value);
///   return win32.isAbsolute(value) && root !== '/' && root !== '\\' ? value : undefined;
/// }
/// ```
fn windows_absolute_path(value: &OsStr) -> Option<PathBuf> {
    let rendered = value.to_string_lossy();
    let bytes: &[u8] = rendered.as_bytes();
    if has_drive_root(bytes) {
        return Some(PathBuf::from(value));
    }
    if bytes.len() >= 2 && is_windows_separator(bytes[0]) && is_windows_separator(bytes[1]) {
        let rest: &[u8] = &bytes[2..];
        if rest.len() >= 2
            && (rest[0] == b'?' || rest[0] == b'.')
            && is_windows_separator(rest[1])
        {
            let after_device: &[u8] = &rest[2..];
            if has_drive_root(after_device) {
                return Some(PathBuf::from(value));
            }
            if after_device.len() >= 4
                && after_device[0].eq_ignore_ascii_case(&b'U')
                && after_device[1].eq_ignore_ascii_case(&b'N')
                && after_device[2].eq_ignore_ascii_case(&b'C')
                && is_windows_separator(after_device[3])
                && has_unc_server_and_share(&after_device[4..])
            {
                return Some(PathBuf::from(value));
            }
            return None;
        }
        if has_unc_server_and_share(rest) {
            return Some(PathBuf::from(value));
        }
    }
    return None;
}

/// Whether bytes start with an ASCII drive letter,
/// a colon and a Windows separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasDriveRoot = (b: Uint8Array) =>
///   b.length >= 3 && /[A-Za-z]/.test(String.fromCharCode(b[0])) && b[1] === 58
///   && (b[2] === 92 || b[2] === 47);
/// ```
fn has_drive_root(bytes: &[u8]) -> bool {
    return bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && is_windows_separator(bytes[2]);
}

/// Whether one byte is a Windows path separator,
/// `\` or `/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWindowsSeparator = (byte: number) => byte === 92 || byte === 47;
/// ```
fn is_windows_separator(byte: u8) -> bool {
    return byte == b'\\' || byte == b'/';
}

/// Whether bytes after a UNC prefix hold a nonempty server and share name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasUncServerAndShare(bytes: Uint8Array): boolean {
///   const serverEnd = bytes.indexOf(92);
///   if (serverEnd <= 0) return false;
///   const rest = bytes.slice(serverEnd + 1);
///   const shareEnd = rest.indexOf(92);
///   return shareEnd === -1 ? rest.length > 0 : shareEnd > 0;
/// }
/// ```
fn has_unc_server_and_share(bytes: &[u8]) -> bool {
    let mut server_end: Option<usize> = None;
    for (index, byte) in bytes.iter().enumerate() {
        if is_windows_separator(*byte) {
            server_end = Some(index);
            break;
        }
    }
    let Some(server_end) = server_end else {
        return false;
    };
    if server_end == 0 {
        return false;
    }
    let after_server: &[u8] = &bytes[server_end + 1..];
    for (index, byte) in after_server.iter().enumerate() {
        if is_windows_separator(*byte) {
            return index > 0;
        }
    }
    return !after_server.is_empty();
}

/// Joins folder names below a Unix base path with `/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinPosix(base: string, names: string[]): string {
///   let joined = base.replace(/\/+$/, '') || base;
///   for (const name of names) joined += (joined === '' || joined.endsWith('/') ? '' : '/') + name;
///   return joined;
/// }
/// ```
fn join_posix(
    base: &OsStr,
    names: &[&OsStr],
) -> PathBuf {
    let mut joined: String = base.to_string_lossy().into_owned();
    while joined.len() > 1 && joined.ends_with('/') {
        joined.pop();
    }
    for name in names {
        if !joined.is_empty() && !joined.ends_with('/') {
            joined.push('/');
        }
        let name_text = name.to_string_lossy();
        joined.push_str(name_text.as_ref());
    }
    return PathBuf::from(joined);
}

/// Joins folder names below a Windows base path with `\`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinWindows(base: string, names: string[]): string {
///   let joined = base.replace(/\//g, '\\').replace(/\\+$/, '');
///   for (const name of names) joined += '\\' + name;
///   return joined;
/// }
/// ```
fn join_windows(
    base: &OsStr,
    names: &[&OsStr],
) -> PathBuf {
    let converted: String = base.to_string_lossy().replace('/', "\\");
    let mut joined: String = converted.trim_end_matches('\\').to_string();
    for name in names {
        joined.push('\\');
        let name_text = name.to_string_lossy();
        joined.push_str(&name_text.replace('/', "\\"));
    }
    return PathBuf::from(joined);
}

/// Controls of this crate's folder rule stay outside release artifacts.
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

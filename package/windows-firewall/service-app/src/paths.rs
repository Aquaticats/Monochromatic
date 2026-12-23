//! What:
//!     Folder paths the service watches for folder answers and program updates,
//!     and how a folder notice points at a watch root.
//! Why:
//!     Folders and the place where a program's version folders appear must be watched,
//!     while a path that does not exist keeps its rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parentFolder(path: WindowsPath): WindowsPath | undefined
//! export function versionRoots(path: WindowsPath): WindowsPath[]
//! export function watchRootsForRule(rule: Rule): WindowsPath[]
//! export function allWatchRoots(rules: Rule[]): WindowsPath[]
//! export function rootCoveringPath(roots: WindowsPath[], path: WindowsPath): WindowsPath | undefined
//! ```

/// What:
///     `wfwc_rule_core::is_windows_itself` recognizes `System`,
///     which has no folder path.
/// Why:
///     A rule for Windows itself watches no folder,
///     and that one classifier says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::is_windows_itself;
/// What:
///     `wfwc_rule_core::{ Rule, Target, WindowsPath }` are the stored rule and path values.
/// Why:
///     Watch roots come from folder targets and program target paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
    WindowsPath,
};

/// What:
///     `path_segments` splits Windows path text at either separator and drops empty pieces.
///     `Vec<String>` is growable owned text,
///     where `&[&str]` would borrow the temporary pieces.
/// Why:
///     Parent folders and version folder positions are found on path parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathSegments(path: string): string[]
/// ```
fn path_segments(path: &str) -> Vec<String> {
    // `Vec::new()` starts the segment list empty.
    let mut parts: Vec<String> = Vec::new();
    for piece in path.split(['\\', '/']) {
        if !piece.is_empty() {
            parts.push(piece.to_string());
        }
    }
    return parts;
}

/// What:
///     `join_segments` joins path parts back with backslashes.
/// Why:
///     Watch roots are ordinary Windows paths without repeated separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinSegments(parts: string[]): string { return parts.join('\\'); }
/// ```
fn join_segments(parts: &[String]) -> String {
    return parts.join("\\");
}

/// What:
///     `parent_folder` returns the folder that holds `path`,
///     or `None` at a drive root.
///     `Option<WindowsPath>` is a path or nothing;
///     its sibling `WindowsPath` would need an impossible empty sentinel.
/// Why:
///     A file's watcher watches its containing folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentFolder(path: WindowsPath): WindowsPath | undefined
/// ```
pub fn parent_folder(path: &WindowsPath) -> Option<WindowsPath> {
    let parts: Vec<String> = path_segments(path.as_str());
    if parts.len() <= 1 {
        return None;
    }
    let parent: String = join_segments(&parts[..parts.len() - 1]);
    // `Some(...)` wraps the parent path as a present optional value.
    return Some(WindowsPath::new(parent.as_str()));
}

/// What:
///     `is_plain_version` says whether a folder name is one dot-separated all-digit version.
/// Why:
///     Only version-shaped folder names mark the place where program versions appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPlainVersion(name: string): boolean
/// ```
fn is_plain_version(name: &str) -> bool {
    if !name.contains('.') {
        return false;
    }
    for group in name.split('.') {
        if group.is_empty() {
            return false;
        }
        for character in group.chars() {
            if !character.is_ascii_digit() {
                return false;
            }
        }
    }
    return true;
}

/// What:
///     `is_version_folder` says whether a folder name is a version,
///     an `app-` version,
///     or a package folder directly under `WindowsApps`.
/// Why:
///     Finding that folder lets the service watch where the next version will appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isVersionFolder(name: string, underWindowsApps: boolean): boolean
/// ```
fn is_version_folder(
    name: &str,
    under_windows_apps: bool,
) -> bool {
    if is_plain_version(name) {
        return true;
    }
    if let Some(rest) = name.strip_prefix("app-")
        && is_plain_version(rest)
    {
        return true;
    }
    return under_windows_apps;
}

/// What:
///     `version_roots` returns every folder that holds one version folder of `path`,
///     so a watcher catches a program moving to another version folder.
/// Why:
///     A blocked program where outbound traffic is allowed by default is never refused,
///     so the place where its version folders appear must be watched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionRoots(path: WindowsPath): WindowsPath[]
/// ```
pub fn version_roots(path: &WindowsPath) -> Vec<WindowsPath> {
    let parts: Vec<String> = path_segments(path.as_str());
    // `Vec::new()` starts the root list empty.
    let mut roots: Vec<WindowsPath> = Vec::new();
    if parts.len() < 2 {
        return roots;
    }
    // The last part is the file name; only earlier parts are folders.
    let folder_count: usize = parts.len() - 1;
    for index in 0..folder_count {
        if index == 0 {
            continue;
        }
        let under_windows_apps: bool = parts[index - 1].eq_ignore_ascii_case("windowsapps");
        if !is_version_folder(parts[index].as_str(), under_windows_apps) {
            continue;
        }
        let root_text: String = join_segments(&parts[..index]);
        let root: WindowsPath = WindowsPath::new(root_text.as_str());
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    return roots;
}

/// What:
///     `watch_roots_for_rule` returns the folders one stored rule needs watched:
///     its folder for a folder answer,
///     its containing folder and version roots for a program answer,
///     and none for a port answer.
/// Why:
///     Folder answers cover new files,
///     while program answers must follow updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchRootsForRule(rule: Rule): WindowsPath[]
/// ```
pub fn watch_roots_for_rule(rule: &Rule) -> Vec<WindowsPath> {
    // `Vec::new()` starts the root list empty.
    let mut roots: Vec<WindowsPath> = Vec::new();
    match &rule.target {
        Target::Folder {
            path,
        } => {
            roots.push(path.clone());
        }
        Target::Program {
            path,
            ..
        } => {
            // What: `is_windows_itself(path)` checks the one classifier for `System`.
            // Why: Windows itself has no file folder to watch.
            if is_windows_itself(path) {
                return roots;
            }
            if let Some(folder) = parent_folder(path) {
                roots.push(folder);
            }
            for root in version_roots(path) {
                if !roots.contains(&root) {
                    roots.push(root);
                }
            }
        }
        Target::Port {
            ..
        } => {}
    }
    return roots;
}

/// What:
///     `all_watch_roots` returns every watched folder from every stored rule,
///     once each,
///     in stable order.
/// Why:
///     The service arms one watcher over this set and schedules full checks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allWatchRoots(rules: Rule[]): WindowsPath[]
/// ```
pub fn all_watch_roots(rules: &[Rule]) -> Vec<WindowsPath> {
    // `Vec::new()` starts the unique root list empty.
    let mut roots: Vec<WindowsPath> = Vec::new();
    for rule in rules {
        for root in watch_roots_for_rule(rule) {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
    }
    roots.sort();
    return roots;
}

/// What:
///     `root_covering_path` returns the deepest watch root that contains `path` or equals it.
/// Why:
///     A Windows folder notice names a file or folder and only hints which watch root to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootCoveringPath(roots: WindowsPath[], path: WindowsPath): WindowsPath | undefined
/// ```
pub fn root_covering_path(
    roots: &[WindowsPath],
    path: &WindowsPath,
) -> Option<WindowsPath> {
    // `Option<WindowsPath>` starts empty; the deepest matching root replaces it.
    let mut best: Option<WindowsPath> = None;
    let mut best_parts: usize = 0;
    for root in roots {
        let covers: bool = path == root || path.is_in_folder(root);
        if !covers {
            continue;
        }
        let parts: Vec<String> = path_segments(root.as_str());
        if best.is_none() || parts.len() > best_parts {
            // `Some(root.clone())` keeps an owned copy of the deepest covering root.
            best = Some(root.clone());
            best_parts = parts.len();
        }
    }
    return best;
}

/// What:
///     `mod tests` declares the sidecar test file `paths_tests.rs` beside `paths.rs`,
///     where the path controls live.
/// Why:
///     The path checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `paths_tests.rs` beside `paths.rs`.
/// ```
#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;

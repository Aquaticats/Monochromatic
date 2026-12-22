//! What:
//!     Whether a program rule still covers a file after an update moved it.
//! Why:
//!     A person answers once,
//!     and an update that changes only a version folder and keeps the same company's valid signature
//!     must not ask again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function followsUpdate(oldPath: WindowsPath, oldSigner: string | undefined,
//!   newPath: WindowsPath, newSigner: string | undefined): boolean
//! ```

/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     An update comparison looks at path parts and the file name,
///     not at a filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `follows_update` says whether a stored program rule for `old_path` and `old_signer`
///     covers the present file `new_path` with `new_signer`.
/// Why:
///     The service keeps one Windows rule matched to a moved program only when both the
///     path shape and the valid signer agree;
///     without a valid signature on either side there is no following.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function followsUpdate(oldPath: WindowsPath, oldSigner: string | undefined,
///   newPath: WindowsPath, newSigner: string | undefined): boolean
/// ```
pub fn follows_update(
    old_path: &WindowsPath,
    old_signer: Option<&str>,
    new_path: &WindowsPath,
    new_signer: Option<&str>,
) -> bool {
    // `let ... else` runs the `else` block and returns when the option is empty;
    // `Some(company)` is the present variant of `Option`, here returned by `signer_company`.
    let Some(old_company) = signer_company(old_signer) else {
        return false;
    };
    let Some(new_company) = signer_company(new_signer) else {
        return false;
    };
    if old_company != new_company {
        return false;
    }
    return paths_match_across_update(old_path, new_path);
}

/// What:
///     `signer_company` turns a signer company text into a trimmed lowercase key,
///     or `None` when there is no valid signature.
/// Why:
///     `None` must never match another `None`,
///     because a file without a valid signature is never followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signerCompany(signer: string | undefined): string | undefined
/// ```
fn signer_company(signer: Option<&str>) -> Option<String> {
    // `?` on an empty option returns `None` from this function at once.
    // `Option` has no error value; its sibling `Result` would carry why a value is missing.
    let text: &str = signer?;
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    return Some(trimmed.to_lowercase());
}

/// What:
///     `paths_match_across_update` compares two file paths part by part.
/// Why:
///     Every folder except version-named ones must compare equal,
///     and the file name must compare equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsMatchAcrossUpdate(oldPath: WindowsPath, newPath: WindowsPath): boolean
/// ```
fn paths_match_across_update(
    old_path: &WindowsPath,
    new_path: &WindowsPath,
) -> bool {
    // Both paths become lowercase part lists so every comparison below ignores case.
    let old_segments: Vec<String> = old_path.compared_segments();
    // The new path is lowered by the same rule.
    let new_segments: Vec<String> = new_path.compared_segments();
    if old_segments.len() != new_segments.len() || old_segments.is_empty() {
        return false;
    }
    // The list is known non-empty here, so the final entry is read by index;
    // `[len - 1]` borrows the file name without making a new list.
    let old_file: &String = &old_segments[old_segments.len() - 1];
    // The new path's last part is read the same way.
    let new_file: &String = &new_segments[new_segments.len() - 1];
    if old_file != new_file {
        return false;
    }
    // Slicing `[..len]` makes a borrowed list view without copying entries.
    let old_folders: &[String] = &old_segments[..old_segments.len() - 1];
    // The new side is sliced the same way, dropping its file name.
    let new_folders: &[String] = &new_segments[..new_segments.len() - 1];
    for index in 0..old_folders.len() {
        let old_folder: &String = &old_folders[index];
        let new_folder: &String = &new_folders[index];
        if old_folder == new_folder {
            continue;
        }
        // A package folder counts only when the folder before it is `WindowsApps`;
        // index zero has no folder before it, so it is never under WindowsApps.
        let directly_under_windows_apps: bool = index > 0
            && old_folders[index - 1] == "windowsapps"
            && new_folders[index - 1] == "windowsapps";
        if !folder_names_match_update(old_folder, new_folder, directly_under_windows_apps) {
            return false;
        }
    }
    return true;
}

/// What:
///     `folder_names_match_update` says whether two differing folder names are the same once a version is ignored.
/// Why:
///     A plain version folder,
///     an `app-` version folder and a WindowsApps package folder directly under WindowsApps
///     are the three forms the owner allows to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderNamesMatchUpdate(oldName: string, newName: string,
///   directlyUnderWindowsApps: boolean): boolean
/// ```
fn folder_names_match_update(
    old_name: &str,
    new_name: &str,
    directly_under_windows_apps: bool,
) -> bool {
    let old_family: Option<&'static str> = version_folder_family(old_name);
    let new_family: Option<&'static str> = version_folder_family(new_name);
    // `match` on a pair of options picks the arm for each shape, like an exhaustive switch.
    match (old_family, new_family) {
        (Some(old_form), Some(new_form)) => return old_form == new_form,
        (None, None) => {
            if !directly_under_windows_apps {
                return false;
            }
            return package_folders_match(old_name, new_name);
        }
        _ => return false,
    }
}

/// What:
///     `version_folder_family` names the version shape of one folder name,
///     or `None` when the name is not a version folder.
/// Why:
///     `app-1.2` must not match `2.0` as if an update rewrote both the prefix and the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionFolderFamily(name: string): '' | 'app-' | undefined
/// ```
fn version_folder_family(name: &str) -> Option<&'static str> {
    if is_plain_version(name) {
        return Some("");
    }
    // `strip_prefix` returns the text after the prefix, or `None` when it is absent;
    // `&&` in a let chain runs the next condition only when the first one matched.
    if let Some(rest) = name.strip_prefix("app-")
        && is_plain_version(rest)
    {
        return Some("app-");
    }
    return None;
}

/// What:
///     `is_plain_version` says whether a name has at least one dot and every dot-separated group holds digits only.
/// Why:
///     `123` alone is a build number or an ordinary name,
///     not a version folder,
///     and `..`,
///     `.` and `1.` have empty groups that are not versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPlainVersion(name: string): boolean
/// ```
fn is_plain_version(name: &str) -> bool {
    if !name.contains('.') {
        return false;
    }
    // `.split('.')` gives every group between dots, including empty edge groups.
    for group in name.split('.') {
        if group.is_empty() {
            return false;
        }
        // `chars()` walks whole Unicode characters, so no byte is mistaken for a character.
        for character in group.chars() {
            if !character.is_ascii_digit() {
                return false;
            }
        }
    }
    return true;
}

/// What:
///     `package_folders_match` compares two WindowsApps package folder names,
///     allowing only their version field to differ.
/// Why:
///     A Store package folder is `Name_Version_Architecture_ResourceId_PublisherId`,
///     and `1.2.3.4` is its second underscore-separated field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageFoldersMatch(oldName: string, newName: string): boolean
/// ```
fn package_folders_match(
    old_name: &str,
    new_name: &str,
) -> bool {
    // `.collect()` gathers the iterator into a growable list of borrowed text pieces.
    let old_parts: Vec<&str> = old_name.split('_').collect();
    let new_parts: Vec<&str> = new_name.split('_').collect();
    if old_parts.len() != 5 || new_parts.len() != 5 {
        return false;
    }
    if old_parts[0].is_empty() || old_parts[2].is_empty() || old_parts[4].is_empty() {
        return false;
    }
    if !is_plain_version(old_parts[1]) || !is_plain_version(new_parts[1]) {
        return false;
    }
    return old_parts[0] == new_parts[0]
        && old_parts[2] == new_parts[2]
        && old_parts[3] == new_parts[3]
        && old_parts[4] == new_parts[4];
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "update_following_tests.rs"]
mod tests;

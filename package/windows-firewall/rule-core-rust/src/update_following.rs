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
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     `follows_update` and `compare_version_paths` split the old and new paths into parts
///     and compare their folder names and file name as text,
///     not against a filesystem.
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
///     `folder_follows_update` says whether `new_name` can be the folder `old_name` in another version,
///     such as `2.0` for `1.0`.
/// Why:
///     Whoever looks for the new version of a program lists the folders beside the old one
///     and goes into these only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderFollowsUpdate(oldName: string, newName: string, directlyUnderWindowsApps: boolean): boolean
/// ```
pub fn folder_follows_update(
    old_name: &str,
    new_name: &str,
    directly_under_windows_apps: bool,
) -> bool {
    return folder_names_match_update(
        old_name.to_lowercase().as_str(),
        new_name.to_lowercase().as_str(),
        directly_under_windows_apps,
    );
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

/// What:
///     `compare_version_paths` orders two paths that follow one another by their version folders compared as numbers.
/// Why:
///     Lookup chooses the newest version's path by numeric version order,
///     so `4327.10` is newer than `4231.2` and `5.10` is newer than `5.9`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareVersionPaths(first: WindowsPath, second: WindowsPath): -1 | 0 | 1
/// ```
pub(crate) fn compare_version_paths(
    first: &WindowsPath,
    second: &WindowsPath,
) -> std::cmp::Ordering {
    let first_segments: Vec<String> = first.compared_segments();
    let second_segments: Vec<String> = second.compared_segments();
    if first_segments.len() != second_segments.len() || first_segments.is_empty() {
        return first.cmp(second);
    }
    // The final entry is the file name, not a folder;
    // only the folders before it can hold a version.
    let folder_count: usize = first_segments.len() - 1;
    for index in 0..folder_count {
        let first_name: &String = &first_segments[index];
        let second_name: &String = &second_segments[index];
        if first_name == second_name {
            continue;
        }
        // A package folder counts only when the folder before it is WindowsApps;
        // index zero has no folder before it, so it is never under WindowsApps.
        let directly_under_windows_apps: bool = index > 0
            && first_segments[index - 1] == "windowsapps"
            && second_segments[index - 1] == "windowsapps";
        let first_version: Option<Vec<&str>> =
            folder_version_parts(first_name, directly_under_windows_apps);
        let second_version: Option<Vec<&str>> =
            folder_version_parts(second_name, directly_under_windows_apps);
        // `match` on the pair of options extracts both version parts when both parse.
        match (first_version, second_version) {
            (Some(first_parts), Some(second_parts)) => {
                let order: std::cmp::Ordering = compare_version_parts(&first_parts, &second_parts);
                if order != std::cmp::Ordering::Equal {
                    return order;
                }
            }
            _ => {
                // A difference that is not a version folder cannot say which path is newer,
                // so fall back to comparing the path text.
                return first.cmp(second);
            }
        }
    }
    // Equal numeric versions leave the choice to the path text.
    return first.cmp(second);
}

/// What:
///     `folder_version_parts` breaks one folder name into the dot-separated number groups of its version field.
/// Why:
///     Plain versions,
///     `app-` versions and WindowsApps package folders each put the version in a different place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderVersionParts(name: string, directlyUnderWindowsApps: boolean): string[] | undefined
/// ```
fn folder_version_parts<'a>(
    name: &'a str,
    directly_under_windows_apps: bool,
) -> Option<Vec<&'a str>> {
    // `strip_prefix` returns the text after the prefix, or `None` when it is absent.
    if let Some(rest) = name.strip_prefix("app-")
        && is_plain_version(rest)
    {
        // `split('.')` and `.collect()` build the list of dot-separated groups.
        return Some(rest.split('.').collect());
    }
    if is_plain_version(name) {
        return Some(name.split('.').collect());
    }
    if !directly_under_windows_apps {
        return None;
    }
    let parts: Vec<&str> = name.split('_').collect();
    if parts.len() != 5 || !is_plain_version(parts[1]) {
        return None;
    }
    return Some(parts[1].split('.').collect());
}

/// What:
///     `compare_version_parts` compares two version number group lists left to right as numbers.
/// Why:
///     A missing trailing group counts as zero,
///     and each group compares numerically rather than as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareVersionParts(first: string[], second: string[]): -1 | 0 | 1
/// ```
fn compare_version_parts(
    first: &[&str],
    second: &[&str],
) -> std::cmp::Ordering {
    let length: usize = first.len().max(second.len());
    for index in 0..length {
        let first_group: &str = if index < first.len() {
            first[index]
        } else {
            "0"
        };
        let second_group: &str = if index < second.len() {
            second[index]
        } else {
            "0"
        };
        let order: std::cmp::Ordering = compare_version_group(first_group, second_group);
        if order != std::cmp::Ordering::Equal {
            return order;
        }
    }
    return std::cmp::Ordering::Equal;
}

/// What:
///     `compare_version_group` compares two digit groups as numbers without overflow.
/// Why:
///     A short group with more digits is larger,
///     and leading zeros do not change a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareVersionGroup(first: string, second: string): -1 | 0 | 1
/// ```
fn compare_version_group(
    first: &str,
    second: &str,
) -> std::cmp::Ordering {
    // `.trim_start_matches('0')` drops leading zeros so lengths show the bigger number.
    let first_trimmed: &str = first.trim_start_matches('0');
    let second_trimmed: &str = second.trim_start_matches('0');
    let length_order: std::cmp::Ordering = first_trimmed.len().cmp(&second_trimmed.len());
    if length_order != std::cmp::Ordering::Equal {
        return length_order;
    }
    return first_trimmed.cmp(second_trimmed);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "update_following_tests.rs"]
mod tests;

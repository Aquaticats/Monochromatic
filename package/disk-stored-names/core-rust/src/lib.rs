//! Gives each named path the spelling its folders store on disk.
//! A path comes in and the same path with each part named as the folder lists it goes out.
//! Symbolic links keep the names they were named with.

/// Import the part of a path,
/// the borrowed path type and the owned path type.
/// What:
///     `Component` is one part of a path;
///     `Path` is a borrowed file path;
///     `PathBuf` is an owned file path.
/// Why:
///     The path is built part by part and the answers outlive the borrows they were made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Component = string;
/// type Path = string;
/// type PathBuf = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the part of a path where the system is asked about its parts.
/// What:
///     `Component` is one part of a path.
/// Why:
///     The stored-name loop walks the path part by part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Component = string;
/// ```
#[cfg(any(target_os = "macos", windows))]
use std::path::Component;

/// Import the owned operating-system string where the system asks the drive.
/// What:
///     `OsString` holds one path part as the system returned it.
/// Why:
///     A stored name is chosen from bytes that need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
#[cfg(any(target_os = "macos", windows))]
use std::ffi::OsString;

/// Import the borrowed operating-system string on macOS.
/// What:
///     `OsStr` is a borrowed operating-system string.
/// Why:
///     Matching a folder entry against the wanted name compares both as strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsStr = string;
/// ```
#[cfg(target_os = "macos")]
use std::ffi::OsStr;

/// Import the Unicode normalization iterator on macOS.
/// What:
///     `UnicodeNormalization::nfc` turns decomposed letters into their composed form.
/// Why:
///     An exFAT folder lists decomposed letters while a named path may hold them composed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: 'ü'.normalize('NFC').
/// ```
#[cfg(target_os = "macos")]
use unicode_normalization::UnicodeNormalization;

/// The macOS reader of one stored name.
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod macos;

/// The Windows reader of one stored name.
#[cfg(windows)]
#[path = "windows.rs"]
mod windows;

/// Ask the system for the stored name of one path's last part.
/// `None` when the system does not answer or the path cannot be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedPart(path: string): string | undefined
/// ```
#[cfg(any(target_os = "macos", windows))]
fn stored_part(path: &Path) -> Option<OsString> {
    #[cfg(target_os = "macos")]
    {
        return macos::stored_part(path);
    }
    #[cfg(windows)]
    {
        return windows::stored_part(path);
    }
}

/// Ask each part of `path` for its stored name and put the answers back into one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedNamesUncached(path: string): string {
///   let built = ""; let asked = "";
///   for (const part of parts(path)) { ... }
///   return built;
/// }
/// ```
#[cfg(any(target_os = "macos", windows))]
fn stored_names_uncached(path: &Path) -> PathBuf {
    // The path built so far with stored names.
    let mut stored: PathBuf = PathBuf::new();
    // The same path with stored names, used to ask the next part.
    let mut asked: PathBuf = PathBuf::new();
    for part in path.components() {
        // `match` picks the handling by the kind of path part.
        match part {
            // A root or drive prefix is copied as it is and is not an entry a folder can list.
            Component::Prefix(prefix) => {
                stored.push(prefix.as_os_str());
                asked.push(prefix.as_os_str());
            }
            Component::RootDir => {
                let root: &Path = Path::new(std::path::MAIN_SEPARATOR_STR);
                stored.push(root);
                asked.push(root);
            }
            // A `.` or `..` is kept and the system resolves it while asking about the parts after it.
            Component::CurDir => {
                stored.push(".");
                asked.push(".");
            }
            Component::ParentDir => {
                stored.push("..");
                asked.push("..");
            }
            Component::Normal(name) => {
                asked.push(name);
                // A part the system does not answer keeps the name it was given.
                let found: OsString = match stored_part(&asked) {
                    Some(stored_part) => stored_part,
                    None => name.to_os_string(),
                };
                stored.push(&found);
                // The next question uses the stored name so later parts see the same folder.
                asked.pop();
                asked.push(&found);
            }
        }
    }
    return stored;
}

/// What:
///     `StoredNames` remembers the stored spelling of the last parent folder it asked about,
///     so the songs of one folder ask that folder's parts once.
/// Why:
///     On a distant share every part costs a round trip,
///     and a thousand songs of one folder name the same parent a thousand times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StoredNames { lastParent: string | undefined; lastStoredParent: string | undefined }
/// ```
pub struct StoredNames {
    /// The parent folder asked about last.
    #[cfg(any(target_os = "macos", windows))]
    last_parent: Option<PathBuf>,
    /// That parent folder with every part as the disk stores it.
    #[cfg(any(target_os = "macos", windows))]
    last_parent_stored: Option<PathBuf>,
    /// The folder whose listed entry names were read last on macOS.
    #[cfg(target_os = "macos")]
    last_listed_parent: Option<PathBuf>,
    /// Those listed entry names on macOS,
    /// as the folder listing gives them.
    #[cfg(target_os = "macos")]
    last_listed_entries: Option<Vec<OsString>>,
}

/// What:
///     `Default` makes an empty cache with the same fields as `StoredNames::new`.
/// Why:
///     A public `new` without `Default` is a lint finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const empty = new StoredNames();
/// ```
impl Default for StoredNames {
    /// What:
    ///     `fn default() -> StoredNames` returns an empty cache.
    /// Why:
    ///     Callers that need a default value get an empty cache.
    fn default() -> StoredNames {
        return StoredNames::new();
    }
}

/// Methods of the stored-name cache.
impl StoredNames {
    /// A cache that has asked about no folder yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): StoredNames
    /// ```
    pub fn new() -> StoredNames {
        // The cache starts empty.
        return StoredNames {
            #[cfg(any(target_os = "macos", windows))]
            last_parent: None,
            #[cfg(any(target_os = "macos", windows))]
            last_parent_stored: None,
            #[cfg(target_os = "macos")]
            last_listed_parent: None,
            #[cfg(target_os = "macos")]
            last_listed_entries: None,
        };
    }

    /// Give `path` with every part named as its folder stores the entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedNames(path: string): string
    /// ```
    #[cfg(any(target_os = "macos", windows))]
    pub fn stored_names(
        &mut self,
        path: &Path,
    ) -> PathBuf {
        // A path without a parent such as a root is asked whole.
        let Some(parent) = path.parent() else {
            return stored_names_uncached(path);
        };
        // A path without its own name such as `.` or `..` is asked whole.
        let Some(name) = path.file_name() else {
            return stored_names_uncached(path);
        };
        // A single relative part has no parent folder to remember.
        if parent.as_os_str().is_empty() {
            return stored_names_uncached(path);
        }
        // The parent folder's answer is reused while the songs of one folder are asked.
        let stored_parent: PathBuf =
            if self.last_parent.as_deref() == Some(parent) && self.last_parent_stored.is_some() {
                match self.last_parent_stored.as_ref() {
                    Some(found) => found.clone(),
                    None => parent.to_path_buf(),
                }
            } else {
                let found: PathBuf = stored_names_uncached(parent);
                self.last_parent = Some(parent.to_path_buf());
                self.last_parent_stored = Some(found.clone());
                found
            };
        // Only the entry's own part is asked now.
        let candidate: PathBuf = stored_parent.join(name);
        let found_name: OsString = match stored_part(&candidate) {
            Some(stored_part) => stored_part,
            None => return candidate,
        };
        // On macOS an exFAT folder lists decomposed letters while `getattrlist` may answer composed ones.
        #[cfg(target_os = "macos")]
        if found_name.as_os_str() != name {
            if self.last_listed_parent.as_deref() != Some(stored_parent.as_path()) {
                let mut listed: Vec<OsString> = Vec::new();
                if let Ok(entries) = std::fs::read_dir(&stored_parent) {
                    for entry in entries {
                        if let Ok(entry) = entry {
                            listed.push(entry.file_name());
                        }
                    }
                }
                self.last_listed_parent = Some(stored_parent.clone());
                self.last_listed_entries = Some(listed);
            }
            if let Some(entries) = self.last_listed_entries.as_ref()
                && let Some(listed_name) = listed_name_matching(entries, name)
            {
                return stored_parent.join(listed_name);
            }
        }
        return stored_parent.join(found_name);
    }

    /// Normalize a name so composed and decomposed spellings and letter case compare equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = (name: string): string => name.normalize('NFC').toLowerCase();
/// ```
#[cfg(target_os = "macos")]
fn matching_key(name: &OsStr) -> Option<String> {
    let text: &str = name.to_str()?;
    let composed: String = text.nfc().collect();
    return Some(composed.to_lowercase());
}

/// Find the listed entry of a folder that matches `wanted` up to normalization and case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedNameMatching(entries: string[], wanted: string): string | undefined
/// ```
#[cfg(target_os = "macos")]
fn listed_name_matching(
    entries: &[OsString],
    wanted: &OsStr,
) -> Option<OsString> {
    let wanted_key: String = matching_key(wanted)?;
    for entry in entries {
        let entry_key: Option<String> = matching_key(entry.as_os_str());
        if entry_key.as_deref() == Some(wanted_key.as_str()) {
            return Some(entry.clone());
        }
    }
    return None;
}

/// The path itself is the stored spelling on the usual Linux file systems;
    /// a FAT,
    /// exFAT,
    /// NTFS or share volume mounted here may store another case,
    /// which no caller asks about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedNames(path: string): string { return path; }
    /// ```
    #[cfg(not(any(target_os = "macos", windows)))]
    pub fn stored_names(
        &mut self,
        path: &Path,
    ) -> PathBuf {
        return path.to_path_buf();
    }
}

/// What:
///     `pub fn stored_names(path: &Path) -> PathBuf` gives `path` with every part named as its folder
///     stores the entry.
/// Why:
///     Finder and a terminal may spell a name in another normalization or another case,
///     while a folder listing and the player compare names byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedNames(path: string): string
/// ```
pub fn stored_names(path: &Path) -> PathBuf {
    let mut names: StoredNames = StoredNames::new();
    return names.stored_names(path);
}

/// How many parts the system was asked about so far in a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionsAsked(): number { return questions; }
/// ```
#[cfg(all(test, any(target_os = "macos", windows)))]
pub(crate) fn questions_asked() -> usize {
    #[cfg(target_os = "macos")]
    {
        return macos::questions_asked();
    }
    #[cfg(windows)]
    {
        return windows::questions_asked();
    }
}

/// Forget the parts asked about so far in a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetQuestions(): void {}
/// ```
#[cfg(all(test, any(target_os = "macos", windows)))]
pub(crate) fn forget_questions() {
    #[cfg(target_os = "macos")]
    {
        macos::forget_questions();
    }
    #[cfg(windows)]
    {
        windows::forget_questions();
    }
}

/// Tests of the stored spelling on real folders.
/// What:
///     `#[cfg(test)]` compiles this module into test builds only;
///     `#[path]` names the file it lives in.
/// Why:
///     Tests stay apart from the small rule they prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './tests';
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

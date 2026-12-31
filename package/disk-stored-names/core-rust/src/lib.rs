//! Gives each named path the spelling its folders store on disk.
//! A path comes in and the same path with each part named as the folder lists it goes out.
//! Symbolic links keep the names they were named with.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Resolve Linux Unicode aliases against the names returned by the parent directory.
#[cfg(target_os = "linux")]
mod linux;

/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed file path;
///     `PathBuf` is an owned file path.
/// Why:
///     The passed path is only read and the answer outlives the borrows it was made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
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
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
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
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use std::ffi::{
    OsStr,
    OsString,
};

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

/// Import the map from each normalized name key to the entries of one folder on macOS.
/// What:
///     `HashMap` is the standard library's key-to-value table.
/// Why:
///     A folder's listing is read once and each song looks its key up in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, string[]>().
/// ```
#[cfg(target_os = "macos")]
use std::collections::HashMap;

/// Import the listing counter used by the tests on macOS.
/// What:
///     `AtomicUsize` is a number changed and read from any thread without a lock,
///     and `Ordering` names the memory order of an access.
/// Why:
///     Test threads count the folder listings together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in on the main thread only; a test is single-threaded by default.
/// ```
#[cfg(all(test, target_os = "macos"))]
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// The macOS reader of one stored name.
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod macos;

/// The Windows reader of one stored name.
#[cfg(windows)]
#[path = "windows.rs"]
mod windows;

/// How many folder listings the macOS tests have read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let listings = 0;
/// ```
#[cfg(all(test, target_os = "macos"))]
static LISTINGS: AtomicUsize = AtomicUsize::new(0);

/// How many folder listings the macOS tests read so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listingsRead(): number { return listings; }
/// ```
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn listings_read() -> usize {
    return LISTINGS.load(Ordering::Relaxed);
}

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

/// Pick the listed spelling for `wanted` from one folder's entry map.
/// An exact listed name wins,
/// a single matching entry gives its listed spelling,
/// and several entries with one key leave the decision to `asked_name`.
/// `None` when no listed entry matches,
/// so the caller keeps what the system answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedName(map: Map<string, string[]>, wanted: string, asked?: string): string | undefined
/// ```
#[cfg(target_os = "macos")]
fn listed_name(
    entries: &HashMap<String, Vec<OsString>>,
    wanted: &OsStr,
    asked_name: Option<&OsString>,
) -> Option<OsString> {
    let key: String = matching_key(wanted)?;
    let candidates = entries.get(&key)?;
    for entry in candidates {
        if entry.as_os_str() == wanted {
            return Some(entry.clone());
        }
    }
    if candidates.len() == 1 {
        return Some(candidates[0].clone());
    }
    if let Some(asked) = asked_name {
        return Some(asked.clone());
    }
    return None;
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
    /// Resolve non-ASCII Linux components against a single cached directory listing.
    #[cfg(target_os = "linux")]
    listing: linux::Listing,
    /// The parent folder asked about last.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    last_parent: Option<PathBuf>,
    /// That parent folder with every part as the disk stores it.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    last_parent_stored: Option<PathBuf>,
    /// The folder whose listing was read last on macOS.
    #[cfg(target_os = "macos")]
    last_listed_parent: Option<PathBuf>,
    /// That folder's listed names on macOS,
    /// keyed by their normalized and lowercased spelling.
    #[cfg(target_os = "macos")]
    last_listed_entries: Option<HashMap<String, Vec<OsString>>>,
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
            #[cfg(target_os = "linux")]
            listing: linux::Listing::default(),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            last_parent: None,
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            last_parent_stored: None,
            #[cfg(target_os = "macos")]
            last_listed_parent: None,
            #[cfg(target_os = "macos")]
            last_listed_entries: None,
        };
    }

    /// Read `folder`'s listing once on macOS and keep its entries by normalized key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listedEntriesIn(folder: string): Map<string, string[]>
    /// ```
    #[cfg(target_os = "macos")]
    fn listed_entries_in(
        &mut self,
        folder: &Path,
    ) -> Option<&HashMap<String, Vec<OsString>>> {
        if self.last_listed_parent.as_deref() != Some(folder) {
            #[cfg(test)]
            LISTINGS.fetch_add(1, Ordering::Relaxed);
            let mut entries: HashMap<String, Vec<OsString>> = HashMap::new();
            if let Ok(listing) = std::fs::read_dir(folder) {
                for listed in listing {
                    let Ok(found) = listed else {
                        continue;
                    };
                    let name: OsString = found.file_name();
                    let Some(key) = matching_key(name.as_os_str()) else {
                        continue;
                    };
                    // `entry` gives the list for the key and makes an empty one first when absent.
                    entries.entry(key).or_default().push(name);
                }
            }
            self.last_listed_parent = Some(folder.to_path_buf());
            self.last_listed_entries = Some(entries);
        }
        return self.last_listed_entries.as_ref();
    }

    /// Give one path part the name its folder stores,
    /// asking `getattrlist` for an ASCII name or taking a folder listing entry for a name with another letter on macOS.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedPartName(parentStored: string, name: string): string
    /// ```
    #[cfg(any(target_os = "macos", windows))]
    fn stored_part_name(
        &mut self,
        parent_stored: &Path,
        name: &OsStr,
    ) -> OsString {
        // The path to ask is the stored parent with the name as it was given.
        let candidate: PathBuf = if parent_stored.as_os_str().is_empty() {
            PathBuf::from(name)
        } else {
            parent_stored.join(name)
        };
        let asked_name: Option<OsString> = stored_part(&candidate);
        #[cfg(target_os = "macos")]
        {
            if !name.is_ascii() {
                let folder: &Path = if parent_stored.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    parent_stored
                };
                if let Some(entries) = self.listed_entries_in(folder)
                    && let Some(listed) = listed_name(entries, name, asked_name.as_ref())
                {
                    return listed;
                }
            }
        }
        return match asked_name {
            Some(found) => found,
            None => name.to_os_string(),
        };
    }

    /// Give this whole path every part as the disk stores it,
    /// without the parent cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedNamesWhole(path: string): string
    /// ```
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn stored_names_whole(
        &mut self,
        path: &Path,
    ) -> PathBuf {
        // The path built so far with stored names.
        let mut stored: PathBuf = PathBuf::new();
        for part in path.components() {
            match part {
                // A root or drive prefix is copied as it is and is not an entry a folder can list.
                Component::Prefix(prefix) => {
                    stored.push(prefix.as_os_str());
                }
                Component::RootDir => {
                    let root: &Path = Path::new(std::path::MAIN_SEPARATOR_STR);
                    stored.push(root);
                }
                // A `.` or `..` is kept and the system resolves it while asking about the parts after it.
                Component::CurDir => {
                    stored.push(".");
                }
                Component::ParentDir => {
                    stored.push("..");
                }
                Component::Normal(name) => {
                    let found: OsString = self.stored_part_name(&stored, name);
                    stored.push(&found);
                }
            }
        }
        return stored;
    }

    /// Give `path` with every part named as its folder stores the entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedNames(path: string): string
    /// ```
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub fn stored_names(
        &mut self,
        path: &Path,
    ) -> PathBuf {
        // Linux Unicode aliases only need a listing for non-ASCII names.
        #[cfg(target_os = "linux")]
        if path.as_os_str().is_ascii() {
            return path.to_path_buf();
        }
        // A path without a parent such as a root is asked whole.
        let Some(parent) = path.parent() else {
            return self.stored_names_whole(path);
        };
        // A path without its own name such as `.` or `..` is asked whole.
        let Some(name) = path.file_name() else {
            return self.stored_names_whole(path);
        };
        // A single relative part has no parent folder to remember.
        if parent.as_os_str().is_empty() {
            return self.stored_names_whole(path);
        }
        // The parent folder's answer is reused while the songs of one folder are asked.
        let stored_parent: PathBuf =
            if self.last_parent.as_deref() == Some(parent) && self.last_parent_stored.is_some() {
                match self.last_parent_stored.as_ref() {
                    Some(found) => found.clone(),
                    None => parent.to_path_buf(),
                }
            } else {
                let found: PathBuf = self.stored_names_whole(parent);
                self.last_parent = Some(parent.to_path_buf());
                self.last_parent_stored = Some(found.clone());
                found
            };
        let found_name: OsString = self.stored_part_name(&stored_parent, name);
        return stored_parent.join(found_name);
    }

    /// Keep the original spelling on systems without a stored-name lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storedNames(path: string): string { return path; }
    /// ```
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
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

/// Forget the parts asked about and the listings read so far in a test.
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
        LISTINGS.store(0, Ordering::Relaxed);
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

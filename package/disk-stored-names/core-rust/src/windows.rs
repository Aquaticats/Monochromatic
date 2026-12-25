//! Asking Windows for the name a folder stores for one path part.
//! A folder's listing gives each entry's name as stored,
//! so the entry matching without regard to case gives the stored case back.
//! The entry itself is read,
//! so a symbolic link or junction keeps its own name.

/// Import the owned operating-system string.
/// What:
///     `OsString` holds one path part after it was read from the folder listing.
/// Why:
///     A stored name is moved from the listing into the built path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one,
///     the two path types of the standard library.
/// Why:
///     The function reads the named path and builds the answer part by part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// type PathBuf = string;
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// A name to compare without regard to the case Windows ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldCase = (name: string): string => name.toLowerCase();
/// ```
fn folded_case(name: &OsStr) -> String {
    return name.to_string_lossy().to_lowercase();
}

/// Find the entry of `parent` whose name matches `wanted` without regard to case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedNameUnder(parent: string, wanted: string): string | undefined
/// ```
fn stored_name_under(
    parent: &Path,
    wanted: &OsStr,
) -> Option<OsString> {
    // A relative first part is listed from the current folder.
    let folder: &Path = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    // The system refuses to list the folder or it is gone: the name stays as it was given.
    let entries = std::fs::read_dir(folder).ok()?;
    let wanted_folded: String = folded_case(wanted);
    // A match differing only in case is kept until an exact one is seen.
    let mut folded_match: Option<OsString> = None;
    for entry in entries {
        let Ok(entry) = entry else {
            continue;
        };
        let stored_name: OsString = entry.file_name();
        if stored_name.as_os_str() == wanted {
            return Some(stored_name);
        }
        if folded_match.is_none() && folded_case(&stored_name) == wanted_folded {
            folded_match = Some(stored_name);
        }
    }
    return folded_match;
}

/// Ask each part of `path` for its stored name and put the answers back into one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedNames(path: string): string
/// ```
pub(crate) fn stored_names(path: &Path) -> PathBuf {
    // The path built so far with stored names.
    let mut stored: PathBuf = PathBuf::new();
    // The same path with stored names, used to ask the next folder.
    let mut asked: PathBuf = PathBuf::new();
    for part in path.components() {
        match part {
            // A drive or share prefix is copied as it is and is not an entry a folder lists.
            Component::Prefix(prefix) => {
                stored.push(prefix.as_os_str());
                asked.push(prefix.as_os_str());
            }
            Component::RootDir => {
                let root: &Path = Path::new(std::path::MAIN_SEPARATOR_STR);
                stored.push(root);
                asked.push(root);
            }
            // A `.` or `..` is kept and Windows resolves it while asking about the parts after it.
            Component::CurDir => {
                stored.push(".");
                asked.push(".");
            }
            Component::ParentDir => {
                stored.push("..");
                asked.push("..");
            }
            Component::Normal(name) => {
                let found: OsString = match stored_name_under(&asked, name) {
                    Some(stored_part) => stored_part,
                    None => name.to_os_string(),
                };
                stored.push(&found);
                asked.push(&found);
            }
        }
    }
    return stored;
}

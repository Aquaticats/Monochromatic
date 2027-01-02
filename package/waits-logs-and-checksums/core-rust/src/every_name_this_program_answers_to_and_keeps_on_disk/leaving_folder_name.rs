//! What:
//!  The name a removal gives a folder it renames aside for the commit service to delete.
//! Why:
//!  The scans of removals and of ignored-state copies must recognize that name
//!  without one folder depending on the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // leaving_folder_name.ts: one predicate and the prefix the name starts with.
//! ```

/// The path whose file name is checked for the shape of a leaving folder.
use std::path::Path;

/// What:
///  The prefix every folder a removal renames aside begins its name with.
/// Why:
///  The prefix,
///  with the sixteen lowercase hexadecimal digits after it,
///  is the shape no person gives a worktree folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAVING_FOLDER_PREFIX = 'cli-git-deleting-';
/// ```
pub const LEAVING_FOLDER_PREFIX: &str = "cli-git-deleting-";

/// What:
///  The number of hexadecimal digits after the prefix.
/// Why:
///  `deleting_name` formats a 64-bit id in exactly this many lowercase digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTIFIER_DIGITS = 16;
/// ```
const IDENTIFIER_DIGITS: usize = 16;

/// What:
///  Whether the name of `path` has the shape `cli-git-deleting-<16 lowercase hexadecimal digits>`.
/// Why:
///  Scans skip that name as the wrapper's own leaving folder and never as a person's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mine = /^cli-git-deleting-[0-9a-f]{16}$/.test(path.basename(path));
/// ```
pub fn is_a_leaving_name(path: &Path) -> bool {
    let Some(found) = path.file_name() else {
        return false;
    };
    let Some(name) = found.to_str() else {
        return false;
    };
    let Some(identifier) = name.strip_prefix(LEAVING_FOLDER_PREFIX) else {
        return false;
    };
    if identifier.len() != IDENTIFIER_DIGITS {
        return false;
    }
    for byte in identifier.bytes() {
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return false;
        }
    }
    return true;
}

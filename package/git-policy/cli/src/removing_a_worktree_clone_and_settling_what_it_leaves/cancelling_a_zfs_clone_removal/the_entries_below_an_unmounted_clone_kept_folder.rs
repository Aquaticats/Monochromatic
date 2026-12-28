//! What:
//!  The new kept folder that holds the entries moved out of a bare slot folder,
//!  its fresh name,
//!  and the listing of the entries other than the `.git` pointer.
//! Why:
//!  Creating the folder without replacing an existing name keeps another kept folder whole,
//!  and only the pointer must stay for Git to keep the registration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = entriesExceptThePointer(slotPath);
//! const kept = makeKeptFolder(checkout);
//! ```

use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A fresh forty lowercase hexadecimal digit name for one kept folder.
/// Why:
///  The trash's own names are forty lowercase hexadecimal digits,
///  so a kept folder is told from a plain directory and joins the same place as every trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = freshKeptName(); // forty lowercase hex digits
/// ```
fn fresh_kept_name() -> Result<String, String> {
    let mut digits: String = String::new();
    while digits.len() < 40 {
        let uuid: String = match random_uuid() {
            Ok(made) => made,
            Err(error) => {
                return Err(format!(
                    "a name for the kept folder could not be made: {error:?}"
                ));
            }
        };
        for character in uuid.chars() {
            if character.is_ascii_hexdigit() && digits.len() < 40 {
                digits.push(character.to_ascii_lowercase());
            }
        }
    }
    return Ok(digits);
}

/// What:
///  One new kept folder under `<checkout>/.claude/cli-git-trash`.
/// Why:
///  Creating the folder without replacing an existing name keeps another kept folder whole,
///  and its identity is checked against the slot's filesystem before any entry moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = makeKeptFolder(checkout);
/// ```
pub(super) fn make_kept_folder(checkout: &Path) -> Result<PathBuf, String> {
    let parent: PathBuf = checkout.join(TRASH_PARENT);
    std::fs::create_dir_all(parent.as_path()).map_err(|error| {
        return format!(
            "the trash folder {} could not be made ({error})",
            parent.display()
        );
    })?;
    for _attempt in 0..8 {
        let name: String = fresh_kept_name()?;
        let folder: PathBuf = parent.join(name.as_str());
        match std::fs::create_dir(folder.as_path()) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "the kept folder {} could not be made ({error})",
                    folder.display()
                ));
            }
        }
    }
    return Err(format!(
        "no fresh kept folder name could be made under {}",
        parent.display()
    ));
}

/// What:
///  The entries of the slot folder that are not its `.git` pointer.
/// Why:
///  Only the pointer must stay for Git to keep the registration,
///  and every other entry belongs to a person and is moved aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = listing.filter((name) => name !== '.git');
/// ```
pub(crate) fn entries_except_the_pointer(slot_path: &Path) -> Result<Vec<OsString>, String> {
    let listing = std::fs::read_dir(slot_path).map_err(|error| {
        return format!(
            "the bare slot folder {} could not be read ({error})",
            slot_path.display()
        );
    })?;
    let mut names: Vec<OsString> = Vec::new();
    for listed in listing {
        let entry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the bare slot folder {} stopped being readable while it was listed ({error})",
                    slot_path.display()
                ));
            }
        };
        let name: OsString = entry.file_name();
        if name.as_os_str() != std::ffi::OsStr::new(".git") {
            names.push(name);
        }
    }
    names.sort();
    return Ok(names);
}

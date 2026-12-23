//! What:
//!  Filesystem photographs the sweep takes at one path:
//!  whether an entry stands there and the names one folder holds.
//! Why:
//!  A walk meets folders a sweep already moved and folders the data names
//!  that the tree never held,
//!  so a missing path is an answer rather than a fault,
//!  while every other refusal is returned to the caller.
//!  Captured from `native-move-every-source-folder-what-stands-at-one-path.ts`.

/// Import filesystem reading and error kinds.
use std::fs;
/// Import path values for the injected path.
use std::path::Path;

/// Whether the filesystem holds an entry at one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function standsAt({ path }: { path: string }): Promise<boolean> {
///   try { await stat(path); return true; } catch (error) { if (!isAbsence({ error })) throw error; return false; }
/// }
/// ```
pub fn stands_at(path: &Path) -> Result<bool, std::io::Error> {
    // The metadata answer for the path, where absence is not an error.
    return match fs::metadata(path) {
        Ok(_metadata) => Ok(true),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(false);
            }
            return Err(error);
        }
    };
}

/// The names one folder's entries carry,
/// or none when no folder stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function entriesUnder({ path }: { path: string }): Promise<readonly string[]> {
///   try { return await readdir(path); } catch (error) { if (!isAbsence({ error })) throw error; return []; }
/// }
/// ```
pub fn entries_under(path: &Path) -> Result<Vec<String>, std::io::Error> {
    // The directory entries read from the path, where absence answers an empty list.
    let entries = match fs::read_dir(path) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    // The names of every entry the folder holds.
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let found_entry = entry_result?;
        names.push(found_entry.file_name().to_string_lossy().into_owned());
    }
    return Ok(names);
}

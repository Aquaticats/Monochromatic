//! What:
//!     Walks a recipe folder once and reads every regular file into a map by relative path.
//! Why:
//!     One pass reads each entry and each file once and refuses a link or special file by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // folder-files.ts
//! export function readFolderFiles(folder: string): Map<string, RecipeFile>
//! ```

/// What:
///     `read_regular_file` reads one regular file bounded and hashed.
/// Why:
///     The walk hands every regular file to the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularFile } from './reading_one_file.ts';
/// ```
use crate::reading_one_file::read_regular_file;
/// What:
///     `RecipeFile` is what each entry becomes.
/// Why:
///     The recipe and its digest need the path,
///     bytes,
///     execute bit and digest of every file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecipeFile } from './recipe_file.ts';
/// ```
use crate::recipe_file::RecipeFile;
/// What:
///     `RecipeRefusal` is the error a wrong entry answers.
/// Why:
///     A link,
///     non-UTF-8 name or special file is refused with its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecipeRefusal } from './refusal.ts';
/// ```
use crate::refusal::RecipeRefusal;
/// What:
///     `BTreeMap` keeps files ordered by relative path and looks one up by path.
///     Its siblings are `HashMap`,
///     which has no order,
///     and `Vec`,
///     which has no lookup.
/// Why:
///     Folder order must not change the digest,
///     so the map orders the files by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, RecipeFile>(), sorted by key.
/// ```
use std::collections::BTreeMap;
/// What:
///     `fs::read_dir` lists a folder's entries without following links.
/// Why:
///     Each entry's own type decides whether it is refused,
///     walked or read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` borrows a folder's path and `PathBuf` owns one waiting on the stack.
///     Their siblings are `&str` and `String`,
///     which would lose the path operations.
/// Why:
///     Pending folders move onto the work stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     One folder waiting to be listed.
/// Why:
///     The walk keeps its own work stack rather than recursing without a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingFolder = { fsPath: string; relative: string };
/// ```
struct PendingFolder {
    /// Where the folder lies on disk.
    fs_path: PathBuf,
    /// Its relative path with `/` separators,
    /// empty for the recipe folder itself.
    relative: String,
}

/// What:
///     `fn read_folder_files` walks one folder,
///     reads each regular file once and answers them by relative path.
///     The sibling of `read_regular_file`,
///     which it calls for each file.
/// Why:
///     The manifest check and digest need every folder file in path order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFolderFiles(folder: string): Map<string, RecipeFile>
/// ```
pub(crate) fn read_folder_files(
    folder: &Path
) -> Result<BTreeMap<String, RecipeFile>, RecipeRefusal> {
    let mut pending: Vec<PendingFolder> = Vec::new();
    pending.push(PendingFolder {
        fs_path: folder.to_path_buf(),
        relative: String::new(),
    });
    let mut files: BTreeMap<String, RecipeFile> = BTreeMap::new();
    let mut total: usize = 0;
    while let Some(current) = pending.pop() {
        let entries = match fs::read_dir(current.fs_path.as_path()) {
            Ok(entries) => entries,
            Err(error) => {
                return Err(RecipeRefusal::new(format!(
                    "{}: cannot be read: {error}",
                    current.fs_path.display()
                )));
            }
        };
        for entry_result in entries {
            let entry = match entry_result {
                Ok(entry) => entry,
                Err(error) => {
                    return Err(RecipeRefusal::new(format!(
                        "{}: cannot be read: {error}",
                        current.fs_path.display()
                    )));
                }
            };
            let entry_path: PathBuf = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(error) => {
                    return Err(RecipeRefusal::new(format!(
                        "{}: cannot be read: {error}",
                        entry_path.display()
                    )));
                }
            };
            if file_type.is_symlink() {
                return Err(RecipeRefusal::new(format!(
                    "{} is a link; a recipe holds no links",
                    entry_path.display()
                )));
            }
            let name: String = match entry.file_name().into_string() {
                Ok(name) => name,
                Err(_) => {
                    return Err(RecipeRefusal::new(format!(
                        "{}: the file name is not UTF-8",
                        entry_path.display()
                    )));
                }
            };
            let relative: String = if current.relative.is_empty() {
                name
            } else {
                format!("{}/{}", current.relative, name)
            };
            if file_type.is_dir() {
                pending.push(PendingFolder {
                    fs_path: entry_path,
                    relative,
                });
            } else if file_type.is_file() {
                let file = read_regular_file(entry_path.as_path(), relative, total)?;
                total += file.bytes.len();
                files.insert(file.path.clone(), file);
            } else {
                return Err(RecipeRefusal::new(format!(
                    "{} is not a regular file or a folder",
                    entry_path.display()
                )));
            }
        }
    }
    return Ok(files);
}

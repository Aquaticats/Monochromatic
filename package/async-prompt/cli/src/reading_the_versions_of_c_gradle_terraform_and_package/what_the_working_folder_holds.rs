//! What:
//! Reads the direct entries of one folder the way Starship 1.28.0's `DirContents` reads them:
//! the file names,
//! the folder names,
//! and the extensions a file name carries.
//! Why:
//! Starship checks a manifest's presence through that scan before it reads the file,
//! and a hidden file contributes no extension,
//! so a direct `exists` check would answer differently for a few names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WhatTheWorkingFolderHolds = {
//!   fileNames: Set<string>;
//!   folderNames: Set<string>;
//!   extensions: Set<string>;
//! };
//! function readWhatTheWorkingFolderHolds(folder: string): WhatTheWorkingFolderHolds | undefined;
//! ```

/// Import the set with no fixed order.
/// What:
/// `HashSet` is the standard table of unique values with no promise about their order.
/// Its siblings are `BTreeSet`,
/// which keeps values sorted,
/// and `Vec`,
/// which keeps repeated values in insertion order.
/// Why:
/// Starship scans a folder into sets and only asks whether a name is present,
/// so order is not needed and lookup is the operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = new Set<string>();
/// ```
use std::collections::HashSet;

/// Import the folder reading function.
/// What:
/// `fs::read_dir` returns an iterator over a folder's direct entries,
/// each entry with its name and a method that asks the file system its kind.
/// Why:
/// The scan reads only the current folder and no child folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The folder is lent in,
/// and each direct entry's name is turned into a path for its extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extname } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The direct entries of one folder as Starship's scan classifies them.
/// Why:
/// The package and Gradle readers ask whether a named file,
///
/// a named folder or an extension is present,
/// and this value answers all three from one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheWorkingFolderHolds = {
///   fileNames: Set<string>;
///   folderNames: Set<string>;
///   extensions: Set<string>;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WhatTheWorkingFolderHolds {
    /// What:
    /// The names of direct entries that are not folders.
    /// Why:
    /// `read_file_from_pwd` checks this set before reading a manifest.
    pub file_names: HashSet<String>,
    /// What:
    /// The names of direct entries that are folders,
    /// following symbolic links as Starship's default `follow_symlinks` does.
    /// Why:
    /// Gradle checks for a direct child folder named `gradle`.
    pub folder_names: HashSet<String>,
    /// What:
    /// The last extension and the whole suffix after the first dot of every non-hidden file.
    /// Why:
    /// A Gradle file named `build.gradle.kts` matches both `kts` and `gradle.kts`,
    /// and nimble matches `nimble`.
    pub extensions: HashSet<String>,
}

/// What:
/// Reads one folder's direct entries into the three sets Starship's scan holds.
/// `Option<WhatTheWorkingFolderHolds>` is either the scan or nothing when the folder cannot be read;
/// its siblings are `Result<..., Error>` for a failure with a reason,
/// and a plain value that always exists.
/// Why:
/// Starship's `try_begin_scan` answers nothing when `read_dir` fails,
/// and each caller then treats the segment as not detected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWhatTheWorkingFolderHolds(folder: string): WhatTheWorkingFolderHolds | undefined
/// ```
pub fn read_what_the_working_folder_holds(folder: &Path) -> Option<WhatTheWorkingFolderHolds> {
    // What:
    // `fs::read_dir` returns `Result<ReadDir, io::Error>`;
    // `.ok()` turns it into `Option`, and `?` returns `None` when the folder cannot be listed.
    // Why:
    // Starship's scan gives no answer for an unreadable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries;
    // try { entries = readdirSync(folder); } catch { return undefined; }
    // ```
    let entries = fs::read_dir(folder).ok()?;
    // What:
    // `WhatTheWorkingFolderHolds::default()` builds the three empty sets.
    // Its sibling is a struct literal repeating every field,
    // which says the same thing longer.
    // Why:
    // Each entry adds itself to one or more of the sets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = { fileNames: new Set<string>(), folderNames: new Set<string>(), extensions: new Set<string>() };
    // ```
    let mut contents = WhatTheWorkingFolderHolds::default();
    // What:
    // `for entry_result in entries` walks every direct entry in directory order.
    // Why:
    // Each entry is classified in one pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) {
    // ```
    for entry_result in entries {
        // What:
        // `let Ok(entry) = entry_result else { continue; }` extracts a readable entry
        // or skips a failed one,
        // as Starship's `filter_map(Result::ok)` does.
        // Why:
        // A name that disappeared during the scan does not stop the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry === undefined) continue;
        // ```
        let Ok(entry) = entry_result else {
            continue;
        };
        // What:
        // `entry.file_name()` is the direct child's name as an `OsString`;
        // `PathBuf::from` owns it as a path.
        // Why:
        // Extension checks need a path,
        // and the file name set needs the last component.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entryPath = entry.name;
        // ```
        let entry_path: PathBuf = PathBuf::from(entry.file_name());
        // What:
        // `entry.path().is_dir()` follows symbolic links and asks the file system whether it is a folder.
        // Why:
        // Starship's default `follow_symlinks = true` puts a link to a folder among folders, not files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isFolder = statSync(join(folder, entryPath)).isDirectory();
        // ```
        let is_folder: bool = entry.path().is_dir();
        if is_folder {
            // What:
            // `.to_string_lossy().to_string()` turns the path into an owned text,
            // replacing any invalid UTF-8 bytes with the replacement character,
            // as Starship's scan does.
            // Why:
            // The set stores names as text and a folder entry is a match by name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // contents.folderNames.add(entryPath.toString());
            // ```
            let folder_name: String = entry_path.to_string_lossy().to_string();
            contents.folder_names.insert(folder_name);
        } else {
            // What:
            // `.to_string_lossy()` borrows the path's text for the hidden-file check.
            // Why:
            // Starship skips extensions for a name whose relative path starts with a dot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relativeText = entryPath;
            // ```
            let relative_text = entry_path.to_string_lossy();
            if !relative_text.starts_with('.') {
                // What:
                // `entry_path.extension()` gives the component after the last dot,
                // or `None` when the name has none.
                // Why:
                // A file named `foo.c` matches extension `c`,
                // and `build.gradle.kts` matches `kts`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const lastExtension = extname(entryPath).slice(1);
                // ```
                if let Some(extension) = entry_path.extension() {
                    let extension_text: String = extension.to_string_lossy().to_string();
                    contents.extensions.insert(extension_text);
                }
                // What:
                // `file_name()` gives the last component,
                // `split_once('.')` splits at the first dot into the part before and the part after.
                // Why:
                // A compound extension such as `gradle.kts` is the whole suffix after the first dot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [before, after] = entryName.split('.', 2);
                // ```
                if let Some(file_name) = entry_path.file_name() {
                    let name_text = file_name.to_string_lossy();
                    if let Some((_before, after)) = name_text.split_once('.') {
                        let compound_extension: String = after.to_string();
                        contents.extensions.insert(compound_extension);
                    }
                }
            }
            // What:
            // `file_name()` gives the non-folder entry's name for the file-name set.
            // Why:
            // Every non-folder entry is a file name match, including a hidden one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // contents.fileNames.add(entryName);
            // ```
            if let Some(file_name) = entry_path.file_name() {
                let file_name_text: String = file_name.to_string_lossy().to_string();
                contents.file_names.insert(file_name_text);
            }
        }
    }
    // What:
    // `Some(contents)` wraps the filled scan as the present case of `Option`.
    // Its sibling `None` above stands for an unreadable folder.
    // Why:
    // The caller gets the scan ready to answer each name test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return contents;
    // ```
    return Some(contents);
}

/// What:
/// The methods that answer Starship's scan questions.
/// Why:
/// Callers ask about a file name,
///
/// a folder name or an extension without reaching into the sets themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WhatTheWorkingFolderHolds {
///   hasFileName(name: string): boolean;
///   hasFolderNamed(name: string): boolean;
///   hasExtension(extension: string): boolean;
/// }
/// ```
impl WhatTheWorkingFolderHolds {
    /// What:
    /// Says whether a direct non-folder entry has this exact name.
    /// Why:
    /// `read_file_from_pwd` checks the manifest name through this test before any read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return contents.fileNames.has(name);
    /// ```
    pub fn has_file_named(
        &self,
        name: &str,
    ) -> bool {
        // What:
        // `.contains(name)` asks the set whether the text is present.
        // Why:
        // The scan only needs a yes or no.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self.fileNames.has(name);
        // ```
        return self.file_names.contains(name);
    }

    /// What:
    /// Says whether a direct child folder has this exact name.
    /// Why:
    /// Gradle checks for a child folder named `gradle` before reading the wrapper properties.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return contents.folderNames.has(name);
    /// ```
    pub fn has_folder_named(
        &self,
        name: &str,
    ) -> bool {
        // What:
        // `.contains(name)` asks the folder-name set.
        // Why:
        // The scan only needs a yes or no.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self.folderNames.has(name);
        // ```
        return self.folder_names.contains(name);
    }

    /// What:
    /// Says whether any non-hidden direct file carries this extension or compound suffix.
    /// Why:
    /// Gradle,
    /// C and nimble detection match through the extension set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return contents.extensions.has(extension);
    /// ```
    pub fn has_extension(
        &self,
        extension: &str,
    ) -> bool {
        // What:
        // `.contains(extension)` asks the extension set.
        // Why:
        // A compound suffix and a last extension are stored in the same set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self.extensions.has(extension);
        // ```
        return self.extensions.contains(extension);
    }
}

//! What:
//!  Find the source file of a crate module by the file's own name.
//! Why:
//!  The compiler names a module after its `.rs` file even when a split moves the folder,
//!  so planted controls name a file by its crate and module name instead of a folder.
//!  A name matching no file or several files is refused rather than guessed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { sourceFileOfModule } from './source-file-of-module.ts';
//! ```

/// What:
///  `fmt` supplies `Display` and `Formatter` for the refusal sentences.
/// Why:
///  The fixture pins the error name and the sentence naming count and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  Discovery accepts a borrowed tree root and keeps owned relative paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Ordering` and `HashMap` provide the sort result and the optional crate-file cache.
/// Why:
///  Matches are ordered by JavaScript string comparison and a finder may reuse one walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compare } from 'node:util';
/// ```
use std::cmp::Ordering;
/// Import the hash map that keeps each crate's walked file list.
///
/// What:
///  `HashMap` is an unordered map keyed by a tree root and a crate folder;
///  its sibling `BTreeMap` keeps its keys sorted,
///  which would cost an ordering nothing reads.
/// Why:
///  `FuzzSourceFileFinder` caches one crate walk per key and only looks entries up by key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourceFilesByTree = new Map<string, Map<string, readonly string[]>>();
/// ```
use std::collections::HashMap;
/// What:
///  `path_text` renders a relative path with forward slashes.
/// Why:
///  The returned paths and failure sentences are compared with TypeScript text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathText } from './fuzz_options_paths.rs';
/// ```
use crate::fuzz_options_paths::path_text;

/// What:
///  `SourceFileError` is the typed refusal of module file discovery.
/// Why:
///  Callers can tell an absent or duplicate name from an unreadable source folder,
///  while the displayed message stays the TypeScript sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceFileError =
///   | { kind: 'no-single-file'; crate: string; module: string; matches: string[] }
///   | { kind: 'unreadable'; crate: string; root: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceFileError {
    /// Zero or several files carry the requested module's file name.
    NoSingleFile {
        /// Crate folder named in the refusal.
        crate_name: String,
        /// Requested module file name without the trailing `.rs`.
        module: String,
        /// Matching paths relative to the tree root,
        /// sorted as JavaScript sorts text.
        matches: Vec<String>,
    },
    /// The crate's source folder could not be read.
    Unreadable {
        /// Crate folder named in the refusal.
        crate_name: String,
        /// Tree root named in the refusal.
        root: PathBuf,
        /// Operating system error text.
        reason: String,
    },
}

/// What:
///  `impl SourceFileError` names and explains a failed module file discovery:
///  `name` gives the TypeScript class name and `message` the sentence without it.
/// Why:
///  the captured output prints both,
///  and tests compare the class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl SourceFileError {
    /// What:
    ///  Return the TypeScript error class name for this refusal.
    /// Why:
    ///  Every refusal from this module is a `NativeVerificationError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// What:
///  `impl Display for SourceFileError` writes the exact TypeScript refusal sentence for this error kind.
/// Why:
///  a caller or test comparing the message prints the error with `{}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for SourceFileError {
    /// What:
    ///  Write the exact TypeScript refusal sentence.
    /// Why:
    ///  The fixture pins the message for absent,
    ///  duplicate and unreadable source cases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match the refusal kind to its sentence.
        // Why:  The absent and duplicate case names the count and joined matches;
        //  the unreadable case names the crate and root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'no-single-file') return `The crate ${crate} holds ${matches.length} source files named ${module}.rs, so no one file can be read: ${matches.join(', ')}`;
        // return `Cannot read the sources of the crate ${crate} under ${root}, so the module cannot be found: ${reason}`;
        // ```
        match self {
            SourceFileError::NoSingleFile {
                crate_name,
                module,
                matches,
            } => {
                return write!(
                    formatter,
                    "The crate {crate_name} holds {} source files named {module}.rs, so no one file can be read: {}",
                    matches.len(),
                    matches.join(", ")
                );
            }
            SourceFileError::Unreadable {
                crate_name,
                root,
                reason,
            } => {
                return write!(
                    formatter,
                    "Cannot read the sources of the crate {crate_name} under {}, so the module cannot be found: {reason}",
                    path_text(root)
                );
            }
        }
    }
}

/// What:
///  `impl Error for SourceFileError` makes the discovery refusal a standard Rust error so `?` accepts it.
/// Why:
///  file discovery answers `Result<_, SourceFileError>` and the fuzz command lifts it into its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for SourceFileError {}

/// What:
///  `walk_source_folder` collects every `.rs` file under one folder as paths relative to the tree root.
/// Why:
///  TypeScript `readdir` with `withFileTypes` treats a symlink as a non-directory entry,
///  so a symlink named `*.rs` is collected as a file and not descended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function walk(folder: string, files: string[]): Promise<void> {
///   for (const entry of await readdir(folder, { withFileTypes: true })) {
///     const path = join(folder, entry.name);
///     if (entry.isDirectory()) await walk(path, files);
///     else if (entry.name.endsWith('.rs')) files.push(relative(root, path));
///   }
/// }
/// ```
fn walk_source_folder(
    root: &Path,
    folder: &Path,
    files: &mut Vec<String>,
    crate_name: &str,
) -> Result<(), SourceFileError> {
    // What: `entries` reads this folder's entries from the filesystem.
    // Why:  The walk needs each entry's kind and own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(folder, { withFileTypes: true });
    // ```
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            // What: Wrap the read error with the crate and root it was reading.
            // Why:  The TypeScript error names the crate and root before the system text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`Cannot read the sources of the crate ${crate} under ${root}, so the module cannot be found: ${String(error)}`);
            // ```
            return Err(SourceFileError::Unreadable {
                crate_name: String::from(crate_name),
                root: root.to_path_buf(),
                reason: error.to_string(),
            });
        }
    };
    for entry_result in entries {
        // What: `entry` is one directory entry in this folder.
        // Why:  Its own file type and file name decide recursion and collection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entries[i];
        // ```
        let entry = match entry_result {
            Ok(read_entry) => read_entry,
            Err(error) => {
                return Err(SourceFileError::Unreadable {
                    crate_name: String::from(crate_name),
                    root: root.to_path_buf(),
                    reason: error.to_string(),
                });
            }
        };
        // What: `path` is the entry's joined filesystem path.
        // Why:  Recursion and relative path calculation both use it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(folder, entry.name);
        // ```
        let path: PathBuf = folder.join(entry.file_name());
        // What: `kind` is the entry's own type without following a symlink.
        // Why:  Node's `Dirent.isDirectory()` is false for a symlink to a folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = entry.isDirectory() ? 'directory' : 'other';
        // ```
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => {
                return Err(SourceFileError::Unreadable {
                    crate_name: String::from(crate_name),
                    root: root.to_path_buf(),
                    reason: error.to_string(),
                });
            }
        };
        if kind.is_dir() {
            // What: Propagate a recursive folder read failure with the `?` operator.
            // Why:  One unreadable folder makes the whole crate read fail.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await walkSourceFolder(root, path, files, crateName);
            // ```
            walk_source_folder(root, &path, files, crate_name)?;
            continue;
        }
        // What: `name` is the entry's own file name as text.
        // Why:  Only a name ending in `.rs` is collected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".rs") {
            // What: `relative` is the collected path from the tree root.
            // Why:  The returned path must be stable when the disposable root moves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // files.push(relative(root, path));
            // ```
            let relative: &Path = match path.strip_prefix(root) {
                Ok(relative) => relative,
                Err(_) => path.as_path(),
            };
            files.push(path_text(relative));
        }
    }
    return Ok(());
}

/// What:
///  `javascript_text_order` orders two paths by UTF-16 code units.
/// Why:
///  The TypeScript `toSorted()` uses JavaScript's default string order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptTextOrder(left: string, right: string): number {
///   return left < right ? -1 : left > right ? 1 : 0;
/// }
/// ```
fn javascript_text_order(
    left: &str,
    right: &str,
) -> Ordering {
    // What: Compare the UTF-16 encodings one code unit at a time.
    // Why:  JavaScript string order is by UTF-16 code units, not UTF-8 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return left < right ? -1 : left > right ? 1 : 0;
    // ```
    return left.encode_utf16().cmp(right.encode_utf16());
}

/// What:
///  `source_files_of` reads every `.rs` file of a crate's source folder.
/// Why:
///  The finder needs one file list per crate before it can pick a module file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sourceFilesOf({ root, crate }): Promise<string[]> {
///   const files: string[] = [];
///   await walk(join(root, crate, 'src'), files);
///   return files;
/// }
/// ```
fn source_files_of(
    root: &Path,
    crate_name: &str,
) -> Result<Vec<String>, SourceFileError> {
    // What: `folder` is the crate's `src` directory below the tree root.
    // Why:  Source discovery reads only that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(root, crate, 'src');
    // ```
    let folder: PathBuf = root.join(crate_name).join("src");
    // What: `files` collects paths relative to the tree root.
    // Why:  The caller receives path text independent of the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = [];
    // ```
    let mut files: Vec<String> = Vec::<String>::new();
    walk_source_folder(root, &folder, &mut files, crate_name)?;
    return Ok(files);
}

/// What:
///  `file_of_module` selects the one file whose own name is the module's.
/// Why:
///  A duplicate or absent name is refused with the sorted paths and count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileOfModule({ files, crate, module }): string {
///   const matches = files.filter((path) => basename(path, '.rs') === module).toSorted();
///   const [only, ...others] = matches;
///   if (only === undefined || others.length > 0)
///     throw new NativeVerificationError(`The crate ${crate} holds ${matches.length} source files named ${module}.rs, so no one file can be read: ${matches.join(', ')}`);
///   return only;
/// }
/// ```
fn file_of_module(
    files: &[String],
    crate_name: &str,
    module: &str,
) -> Result<String, SourceFileError> {
    // What: `matches` holds files whose name without `.rs` equals the module.
    // Why:  The folder does not name the module, only the file's own name does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const matches = files.filter((path) => basename(path, '.rs') === module).toSorted();
    // ```
    let mut matches: Vec<String> = Vec::<String>::new();
    for file in files {
        // What: `file_name_owned` holds the last path segment of one collected path.
        // Why:  `basename(path, '.rs')` compares only that segment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file_name = path.split('/').at(-1);
        // ```
        let file_name_owned: String = match Path::new(file).file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => file.clone(),
        };
        let file_name: &str = file_name_owned.as_str();
        // What: `stem` removes one trailing `.rs` from the file name.
        // Why:  Node's `basename(path, '.rs')` removes the exact suffix once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stem = file_name.endsWith('.rs') ? file_name.slice(0, -3) : file_name;
        // ```
        let stem: &str = match file_name.strip_suffix(".rs") {
            Some(stem) => stem,
            None => file_name,
        };
        if stem == module {
            matches.push(file.clone());
        }
    }
    matches.sort_by(|left, right| {
        return javascript_text_order(left.as_str(), right.as_str());
    });
    if matches.len() != 1 {
        // What: Wrap the count and sorted matches in the typed refusal.
        // Why:  The frontend reports one sentence naming every matching path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`The crate ${crate} holds ${matches.length} source files named ${module}.rs, so no one file can be read: ${matches.join(', ')}`);
        // ```
        return Err(SourceFileError::NoSingleFile {
            crate_name: String::from(crate_name),
            module: String::from(module),
            matches,
        });
    }
    // What: `only` is the sole matching path, moved out for the return value.
    // Why:  A successful match returns the file path from the tree root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return matches[0];
    // ```
    let only: String = matches.remove(0);
    return Ok(only);
}

/// What:
///  `source_file_of_module` walks a crate's source folder and returns its module file.
/// Why:
///  Callers name a module by crate and file name and must get the one file or a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sourceFileOfModule({ root, crate, module }): Promise<string> {
///   const files = await sourceFilesOf({ root, crate });
///   return fileOfModule({ files, crate, module });
/// }
/// ```
pub fn source_file_of_module(
    root: &Path,
    crate_name: &str,
    module: &str,
) -> Result<String, SourceFileError> {
    // What: Read the crate's source files and select the one matching module name.
    // Why:  Every call on a fresh tree is answered by the same walk and refusal rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fileOfModule({ files: await sourceFilesOf({ root, crate }), crate, module });
    // ```
    let files: Vec<String> = source_files_of(root, crate_name)?;
    return file_of_module(&files, crate_name, module);
}

/// What:
///  `FuzzSourceFileFinder` keeps each crate's file list for repeated lookups in one tree.
/// Why:
///  A campaign resolves several modules of the same crate,
///  so reusing one walk avoids reading the same folders again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourceFilesByTree = new Map<string, Map<string, readonly string[]>>();
/// ```
#[derive(Debug, Default)]
pub struct FuzzSourceFileFinder {
    /// Collected file lists keyed by tree root text and crate folder.
    files_by_crate: HashMap<(PathBuf, String), Vec<String>>,
}

/// What:
///  `impl FuzzSourceFileFinder` creates an empty finder and answers each module lookup from the cache or a fresh walk.
/// Why:
///  a campaign resolves several modules of one crate,
///  and keeping the first walk's list avoids reading the same folders again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finder = { filesByCrate: new Map() };
/// ```
impl FuzzSourceFileFinder {
    /// What:
    ///  Create an empty finder with no cached crate walks.
    /// Why:
    ///  Callers choose one finder per campaign or test tree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const finder = { filesByCrate: new Map() };
    /// ```
    pub fn new() -> FuzzSourceFileFinder {
        return FuzzSourceFileFinder {
            files_by_crate: HashMap::<(PathBuf, String), Vec<String>>::new(),
        };
    }

    /// What:
    ///  Resolve one module file from the finder's cached or fresh crate walk.
    /// Why:
    ///  Repeated lookups in one crate keep the first walk's file list like the TypeScript cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function sourceFileOfModule({ root, crate, module }): Promise<string> {
    ///   const known = cache.get(root)?.get(crate);
    ///   const files = known ?? await sourceFilesOf({ root, crate });
    ///   cache.set(root, ...);
    ///   return fileOfModule({ files, crate, module });
    /// }
    /// ```
    pub fn source_file_of_module(
        &mut self,
        root: &Path,
        crate_name: &str,
        module: &str,
    ) -> Result<String, SourceFileError> {
        // What: `key` names the tree root and crate folder in the cache.
        // Why:
        //  The TypeScript cache is keyed by root and crate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = [root, crate];
        // ```
        let key: (PathBuf, String) = (root.to_path_buf(), String::from(crate_name));
        // What: `files` is the cached list or the result of one fresh walk.
        // Why:  A later call on the same key reuses the first list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = self.filesByCrate.get(key) ?? await sourceFilesOf({ root, crate });
        // ```
        let files: Vec<String> = match self.files_by_crate.get(&key) {
            Some(known) => known.clone(),
            None => {
                let walked: Vec<String> = source_files_of(root, crate_name)?;
                self.files_by_crate.insert(key, walked.clone());
                walked
            }
        };
        return file_of_module(&files, crate_name, module);
    }
}

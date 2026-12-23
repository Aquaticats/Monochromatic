//! What:
//!  The sources of the libraries the split lifts,
//!  read from their own `package/<job>/core-rust/src` folders.
//! Why:
//!  A lifted library's test files live in its own package after the lift,
//!  and its package is read only when its manifest declares a package.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readLiftedLibrarySources, liftedLibraryFilesOf } from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
//! ```

/// Import ordered maps for file text lookup.
use std::collections::BTreeMap;
/// Import JSON values for the lifts decision file.
use serde_json::Value;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the code-unit ordered source walk.
use crate::source_layout_source_tree::source_tree_files;
/// Import the repair layout failure.
use crate::source_layout_repair_error::RepairLayoutError;

/// What:
///  `LIFTED_LIBRARIES_FILE` is the path of the repository's decision file that lists the crates the split lifts.
///  Its sibling typing the path at each call would let two readers disagree about the file.
/// Why:
///  the reader finds the lifted crate names by joining this path onto the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED_LIBRARIES_FILE = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';
/// ```
const LIFTED_LIBRARIES_FILE: &str = "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json";
/// What:
///  `LIFTED_LIST` is the member name that decision file uses for its lifted crate names.
///  Its sibling the folded list names the crates folded into the program instead.
/// Why:
///  the reader looks up that one member of the parsed decision file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED_LIST = 'lifted, in the order of the lifts';
/// ```
const LIFTED_LIST: &str = "lifted, in the order of the lifts";
/// What:
///  `USES_FOLDER` is the `uses` folder name a crate keeps its use links in.
///  Its sibling `src` would name the sources themselves rather than the links.
/// Why:
///  a file directly under that folder is a use link and not one of the sources the repair reader keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USES_FOLDER = 'uses';
/// ```
const USES_FOLDER: &str = "uses";

/// What:
///  One lifted library's files and texts under its own package.
/// Why:
///  The repair reader filters its test files by library and walks each file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibrarySources = { library: string; packageFolder: string; sourceFolder: string; files: string[]; sources: string[]; texts: Map<string, string> };
/// ```
#[derive(Debug, Clone, Default)]
pub struct LiftedLibrarySources {
    /// The library's job name,
    /// which the repair reader matches against the library a finding names.
    pub library: String,
    /// The folder the library's package stands in,
    /// relative to the repository root.
    pub package_folder: String,
    /// The folder the library's crate sources stand in,
    /// its `core-rust/src` folder.
    pub source_folder: String,
    /// Every file the package holds,
    /// in code-unit order and with links not followed.
    pub files: Vec<String>,
    /// Every Rust source among `files`,
    /// the files a repair reads for moved names.
    pub sources: Vec<String>,
    /// Each source's whole text,
    /// keyed by the file's absolute path so one lookup gives the text beside it.
    pub texts: BTreeMap<String, String>,
}

/// What:
///  One Rust source of one lifted library with its text.
/// Why:
///  The repair reader names the file by library and reads its text beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibraryFile = { library: string; file: string; text: string };
/// ```
#[derive(Debug, Clone)]
pub struct LiftedLibraryFile {
    /// The library the file belongs to,
    /// as its job name spells it.
    pub library: String,
    /// The file's absolute path,
    /// which the repair reader names in its finding.
    pub file: String,
    /// The file's whole text,
    /// read once and carried beside the path.
    pub text: String,
}

/// What:
///  `stands_in_links_folder` says whether one file path lies directly or below the crate's `uses/` folder.
/// Why:
///  use links are rewritten as links and must not be read as the crate's own sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// file.startsWith(`${sourceFolder}/uses/`);
/// ```
fn stands_in_links_folder(
    source_folder: &Path,
    file: &str,
) -> bool {
    let prefix: String = format!(
        "{}/{USES_FOLDER}/",
        source_folder.to_string_lossy()
    );
    return file.starts_with(prefix.as_str());
}

/// What:
///  `lifted_names` reads the lifted crate names from the decision file under the repository root.
/// Why:
///  a decision file that is missing or unreadable answers no names,
///  so the reader simply finds no lifted libraries instead of failing the whole repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = JSON.parse(readFileSync(join(root, LIFTED_LIBRARIES_FILE), 'utf8')); return parsed[LIFTED_LIST] ?? [];
/// ```
fn lifted_names(root: &Path) -> Vec<String> {
    let path: PathBuf = root.join(LIFTED_LIBRARIES_FILE);
    let text: String = match std::fs::read_to_string(&path) {
        Ok(read) => read,
        Err(_) => return Vec::new(),
    };
    let parsed: Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let object = match parsed.as_object() {
        Some(found) => found,
        None => return Vec::new(),
    };
    let entries = match object.get(LIFTED_LIST).and_then(Value::as_array) {
        Some(found) => found,
        None => return Vec::new(),
    };
    // The string names in the list.
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        if let Some(name) = entry.as_str() {
            names.push(name.to_string());
        }
    }
    return names;
}

/// What:
///  Read every lifted library's sources from its own package folder.
/// Why:
///  A package with no manifest declaring `[package]` or no source folder is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLiftedLibrarySources({ root });
/// ```
pub fn read_lifted_library_sources(
    root: &Path
) -> Result<Vec<LiftedLibrarySources>, RepairLayoutError> {
    // One reading per lifted library, in lift order.
    let mut libraries: Vec<LiftedLibrarySources> = Vec::new();
    for library in lifted_names(root) {
        let package_folder: PathBuf = root.join("package").join(library.as_str()).join("core-rust");
        let source_folder: PathBuf = package_folder.join("src");
        let manifest: PathBuf = package_folder.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let manifest_text: String = match std::fs::read_to_string(&manifest) {
            Ok(read) => read,
            Err(error) => {
                return Err(RepairLayoutError::Io {
                    path: manifest.to_string_lossy().into_owned(),
                    reason: error.to_string(),
                });
            }
        };
        if !manifest_text.contains("[package]") || !source_folder.is_dir() {
            continue;
        }
        // Every file of the package's source folder, links not followed.
        let walked = source_tree_files(&source_folder).map_err(|error| {
            return RepairLayoutError::Io {
                path: source_folder.to_string_lossy().into_owned(),
                reason: error.to_string(),
            };
        })?;
        let mut files: Vec<String> = Vec::new();
        for path in walked {
            files.push(path.to_string_lossy().into_owned());
        }
        // The Rust sources and their texts.
        let mut sources: Vec<String> = Vec::new();
        let mut texts: BTreeMap<String, String> = BTreeMap::new();
        for file in &files {
            if !file.ends_with(".rs") {
                continue;
            }
            let text: String = match std::fs::read_to_string(file) {
                Ok(read) => read,
                Err(error) => {
                    return Err(RepairLayoutError::Io {
                        path: file.clone(),
                        reason: error.to_string(),
                    });
                }
            };
            sources.push(file.clone());
            let _ = texts.insert(file.clone(), text);
        }
        libraries.push(LiftedLibrarySources {
            library,
            package_folder: package_folder.to_string_lossy().into_owned(),
            source_folder: source_folder.to_string_lossy().into_owned(),
            files,
            sources,
            texts,
        });
    }
    return Ok(libraries);
}

/// What:
///  Every source of every lifted library whose path is not under its `uses/` folder.
/// Why:
///  A real file under a `uses/` link folder is no source of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// liftedLibraryFilesOf({ libraries });
/// ```
pub fn lifted_library_files_of(libraries: &[LiftedLibrarySources]) -> Vec<LiftedLibraryFile> {
    // The files found so far, in library and walk order.
    let mut found: Vec<LiftedLibraryFile> = Vec::new();
    for library in libraries {
        let source_folder: &Path = Path::new(library.source_folder.as_str());
        for source in &library.sources {
            if stands_in_links_folder(source_folder, source.as_str()) {
                continue;
            }
            let text: String = library
                .texts
                .get(source)
                .cloned()
                .unwrap_or_default();
            found.push(LiftedLibraryFile {
                library: library.library.clone(),
                file: source.clone(),
                text,
            });
        }
    }
    return found;
}

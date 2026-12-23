//! What:
//!  The sources of the libraries the plan lifts,
//!  read from their own `package/<job>/core-rust/src` folders with the shared crate-split readers.
//! Why:
//!  A lifted package is read only when its manifest declares a package and its source folder stands,
//!  and links in a `uses` folder are never followed.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readLiftedLibrarySources, liftedLibraryFilesOf } from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
//! ```

/// Import the lifts decision reader.
use crate::split_lifted_crate_names_lifted_libraries::lifted_libraries_in;
/// Import the shared reading records and reader functions.
use crate::split_placement_inputs::{
    CORE_RUST_FOLDER,
    ReadingContext,
    SOURCE_FOLDER,
    SplitPlacementInputsError,
    is_directory,
    manifest_stands,
    read_text,
    source_tree_files,
};
/// Import the record serializer.
use serde::Serialize;
/// Import the ordered text map keyed by source path.
use std::collections::BTreeMap;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// The folder inside a crate that holds only links to the folders its code uses.
///
/// What:
///     the name of the `uses` folder,
///     the one folder of a crate whose files are links;
///     its sibling a crate's other folders hold the code itself.
/// Why:
///     the walk refuses a file standing under this folder,
///     so a link is never followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usesFolder = 'uses';
/// ```
const USES_FOLDER: &str = "uses";
/// The suffix every Rust source carries.
///
/// What:
///     `.rs`,
///     the ending that marks a file as a Rust source;
///     its siblings `.toml` or no ending name a manifest or another file kind.
/// Why:
///     the reader keeps only files with this ending and drops it from a module name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rustEnding = '.rs';
/// ```
const RUST_ENDING: &str = ".rs";
/// The manifest file every Cargo package publishes itself with.
///
/// What:
///     `Cargo.toml`,
///     the file naming a Cargo package and its targets;
///     its sibling `Cargo.lock` holds the resolved versions,
///     not the package declaration.
/// Why:
///     a lifted package is read only when this file stands in its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manifestFile = 'Cargo.toml';
/// ```
const MANIFEST_FILE: &str = "Cargo.toml";
/// The path separator an absolute tree path is written with.
///
/// What:
///     the `/` character joining the segments of an absolute path;
///     its sibling `std::path::MAIN_SEPARATOR` is the platform's own separator.
/// Why:
///     the `uses` folder check reads the path text the walk already spells with `/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderSeparator = '/';
/// ```
const FOLDER_SEPARATOR: char = '/';

/// What:
///  One lifted library's sources as the split's rounds take them.
/// Why:
///  A package whose folder or manifest does not stand answers empty files and texts rather than a refusal,
///  which is the state of a lift not yet made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibrarySources = { library: string; packageFolder: string; sourceFolder: string; files: string[]; sources: string[]; texts: Map<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedLibrarySources {
    /// The library's job name,
    /// which names its package folder and crate.
    pub library: String,
    /// The folder this library's crate stands in.
    pub package_folder: PathBuf,
    /// The folder its sources stand in.
    pub source_folder: PathBuf,
    /// Every file the package holds,
    /// links not followed.
    pub files: Vec<PathBuf>,
    /// Every Rust source among those files.
    pub sources: Vec<PathBuf>,
    /// Each source's text,
    /// keyed by its absolute path.
    #[serde(skip)]
    pub texts: BTreeMap<PathBuf, String>,
}

/// What:
///  One source of one lifted library with the library it belongs to.
/// Why:
///  Round six names each package file by its library and reads its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibraryFile = { library: string; file: string; text: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiftedLibraryFile {
    /// The library whose package holds the file.
    pub library: String,
    /// Absolute path of the file.
    pub file: PathBuf,
    /// The file's whole text.
    pub text: String,
}

/// Whether one file stands under the direct `uses/` folder of a crate source folder.
///
/// What:
///     answers whether the file's path text starts with the source folder,
///     then `uses`,
///     then `/`;
///     its sibling a check for any `uses` segment would also refuse a nested folder of that name.
/// Why:
///     the walk must skip the links in a crate's direct `uses` folder and read every other file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standsInLinksFolder({ sourceFolder, file }: { sourceFolder: string; file: string }): boolean {
///   return file.startsWith(`${sourceFolder}/uses/`);
/// }
/// ```
fn stands_in_links_folder(
    source_folder: &Path,
    file: &Path,
) -> bool {
    // The prefix every file under the direct uses folder starts with.
    let prefix: String = format!(
        "{}{FOLDER_SEPARATOR}{USES_FOLDER}{FOLDER_SEPARATOR}",
        source_folder.to_string_lossy()
    );
    return file.to_string_lossy().starts_with(prefix.as_str());
}

/// What:
///  Read every lifted library's sources,
///  in the order the plan lifts them.
/// Why:
///  The decision names the libraries,
///  and a package folder that does not stand answers no file rather than a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libraries = await readLiftedLibrarySources(context);
/// ```
// The context is borrowed so callers keep their root across rounds.
pub fn read_lifted_library_sources(
    context: &ReadingContext
) -> Result<Vec<LiftedLibrarySources>, SplitPlacementInputsError> {
    // The libraries the plan lifts, in lift order.
    let lists = lifted_libraries_in(&context.root);
    // One reading per lifted library.
    let mut libraries: Vec<LiftedLibrarySources> = Vec::new();
    for library in lists.lifted {
        // The package folder,
        // source folder and manifest of this library.
        let package_folder: PathBuf = context
            .root
            .join("package")
            .join(library.as_str())
            .join(CORE_RUST_FOLDER);
        let source_folder: PathBuf = package_folder.join(SOURCE_FOLDER);
        let manifest: PathBuf = package_folder.join(MANIFEST_FILE);
        // Whether the package stands at all.
        let stands: bool = manifest_stands(&manifest)? && is_directory(&source_folder);
        // Every file of the package's source folder, links not followed.
        let mut files: Vec<PathBuf> = Vec::new();
        if stands {
            let walked = match source_tree_files(&source_folder) {
                Ok(found) => found,
                Err(error) => {
                    return Err(SplitPlacementInputsError::read(&source_folder, &error));
                }
            };
            files = walked;
        }
        // The Rust sources and their text.
        let mut sources: Vec<PathBuf> = Vec::new();
        let mut texts: BTreeMap<PathBuf, String> = BTreeMap::new();
        for file in &files {
            let path_text: String = file.to_string_lossy().into_owned();
            if !path_text.ends_with(RUST_ENDING) {
                continue;
            }
            let text: String = read_text(file)?;
            sources.push(file.clone());
            let _ = texts.insert(file.clone(), text);
        }
        libraries.push(LiftedLibrarySources {
            library,
            package_folder,
            source_folder,
            files,
            sources,
            texts,
        });
    }
    return Ok(libraries);
}

/// What:
///  Every source of every lifted library with its library and text.
/// Why:
///  A real file under the direct `uses` folder is left out while a nested one stays,
///  as the TypeScript filter does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = liftedLibraryFilesOf({ libraries });
/// ```
pub fn lifted_library_files_of(libraries: &[LiftedLibrarySources]) -> Vec<LiftedLibraryFile> {
    // The files found so far, in library and walk order.
    let mut found: Vec<LiftedLibraryFile> = Vec::new();
    for one in libraries {
        for source in &one.sources {
            if stands_in_links_folder(&one.source_folder, source) {
                continue;
            }
            let text: String = one
                .texts
                .get(source)
                .cloned()
                .unwrap_or_default();
            found.push(LiftedLibraryFile {
                library: one.library.clone(),
                file: source.clone(),
                text,
            });
        }
    }
    return found;
}

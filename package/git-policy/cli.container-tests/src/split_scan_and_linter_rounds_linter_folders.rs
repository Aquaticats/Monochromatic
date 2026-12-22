//! What:
//!  The folders round two hands the repository linter and the count of Rust
//!  sources standing in the lifted packages among them.
//! Why:
//!  A file over the line budget is counted wherever it stands,
//!  so the linter reads the program crate's source root and each lifted
//!  package whose manifest declares a package,
//!  in the plan's lift order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-linter-reading.ts
//! // foldersHandedToTheLinter(context)
//! ```

/// Import the shared reading context and root helper record.
use crate::split_placement_inputs::{
    ReadingContext,
    manifest_stands,
    source_root_of,
    source_tree_files,
};
/// Import the lifted-library folder and manifest names.
use crate::split_lifted_crate_names_library_names::{
    library_manifest_path_of,
    library_package_folder_of,
};
/// Import the plan's lifted library list reader.
use crate::split_lifted_crate_names_lifted_libraries::lifted_libraries_in;
/// Import the shared read refusal for a failed folder walk.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the round error that carries the read refusal.
use crate::split_scan_and_linter_rounds_error::SplitScanAndLinterRoundsError;
/// Import serialization for the captured folder answer.
use serde::Serialize;
/// Import borrowed and owned path types for folder paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The folders handed to one linter run and the lifted source count.
/// Why:
///  Round two prints the folders relative to the root and adds the lifted
///  source count to the crate source count it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoldersHanded = { readonly folders: readonly string[]; readonly liftedSources: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoldersHanded {
    /// The program crate's source root followed by each standing lifted
    /// package folder,
    /// in the plan's lift order.
    pub folders: Vec<PathBuf>,
    /// How many Rust sources stand under the standing lifted packages.
    pub lifted_sources: usize,
}

/// What:
///  One standing lifted package's folder and Rust source count.
/// Why:
///  The linter reads the whole package folder,
///  while the printed count includes only its `.rs` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandingPackage = { readonly folder: string; readonly sources: number };
/// ```
struct StandingPackage {
    /// The package folder the linter is handed.
    folder: PathBuf,
    /// How many Rust sources stand under that folder.
    sources: usize,
}

/// What:
///  Count the Rust sources under one standing package folder.
/// Why:
///  Every file the no-link source walk finds is counted only when its path
///  ends in `.rs`,
///  as the TypeScript reader filters its walked files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sources = files.filter((file) => file.endsWith('.rs'));
/// ```
fn rust_sources_under(folder: &Path) -> Result<usize, SplitScanAndLinterRoundsError> {
    // What: `files` is every regular file under the package folder.
    // Why:  The shared no-link walk ignores symbolic links and other entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = await sourceTreeFiles({ root: folder });
    // ```
    let files: Vec<PathBuf> = match source_tree_files(folder) {
        Ok(found) => found,
        Err(error) => {
            // What: `refusal` keeps the folder path and I/O kind.
            // Why:  A failed walk propagates to the round caller as a tool refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            let refusal: SplitPlacementInputsError =
                SplitPlacementInputsError::read(folder, &error);
            return Err(SplitScanAndLinterRoundsError::from(refusal));
        }
    };
    // The Rust sources found so far.
    let mut sources: usize = 0;
    for file in &files {
        // What: `called` is the walked path as text so the `.rs` suffix test matches.
        // Why:  The TypeScript filter runs on the absolute path string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // file.endsWith('.rs')
        // ```
        let called = file.to_string_lossy();
        if called.ends_with(".rs") {
            sources += 1;
        }
    }
    return Ok(sources);
}

/// What:
///  Read every folder round two hands the linter,
///  and the lifted source count.
/// Why:
///  The program crate's source root always comes first.
///  Each lifted library whose manifest declares `[package]` adds its crate
///  folder in the plan's lift order;
///  a missing or undeclared manifest adds no
///  path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foldersHandedToTheLinter(context: ReadingContext): Promise<FoldersHanded>
/// ```
pub fn folders_handed_to_the_linter(
    context: &ReadingContext
) -> Result<FoldersHanded, SplitScanAndLinterRoundsError> {
    // The plan's lifted libraries; a refusal leaves the list empty as the
    // TypeScript destructuring does.
    let lifted_reading = lifted_libraries_in(context.root.as_path());
    // The standing lifted packages, in lift order.
    let mut standing: Vec<StandingPackage> = Vec::new();
    for library in &lifted_reading.lifted {
        // The manifest this library's package publishes itself with.
        let manifest: PathBuf = library_manifest_path_of(context.root.as_path(), library.as_str());
        if !manifest_stands(manifest.as_path())? {
            continue;
        }
        // The folder this library's crate sits in.
        let folder: PathBuf = library_package_folder_of(context.root.as_path(), library.as_str());
        let sources: usize = rust_sources_under(folder.as_path())?;
        standing.push(StandingPackage {
            folder,
            sources,
        });
    }
    // The crate's own source root, followed by every standing package folder.
    let mut folders: Vec<PathBuf> = vec![source_root_of(context)];
    // How many Rust sources the standing lifted packages hold together.
    let mut lifted_sources: usize = 0;
    for package in &standing {
        folders.push(package.folder.clone());
        lifted_sources += package.sources;
    }
    return Ok(FoldersHanded {
        folders,
        lifted_sources,
    });
}

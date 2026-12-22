//! What:
//!  The program-manifest dependency check and the program files naming one
//!  library crate.
//! Why:
//!  Both read the program crate's manifest or source text for one library,
//!  keeping the combined reading file within its size.
//!  Captured from
//!  `the-crate-split-rounds-left-whether-a-library-has-left-the-library-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manifestNames and programFilesNaming in liftedLibraryReadingsOf
//! ```

/// Import the manifest dependency reader.
use crate::split_manifest_syntax::dependency_on;
/// Import the lifted library crate path spelling.
use crate::split_lifted_crate_names_library_names::crate_path_of;
/// Import the shared source walk record.
use crate::split_placement_inputs::CrateSources;
/// Import this group's crate-under map.
use crate::split_lifted_path_claims_types::CrateUnderOf;
/// Import owned path type.
use std::path::PathBuf;

/// What:
///  Whether any program manifest line depends on one library.
/// Why:
///  The program manifest owes a dependency line wherever a program file names
///  a library's crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestNamesLibrary(manifestText, libraries): boolean
/// ```
pub fn manifest_names_library(
    manifest_text: &str,
    libraries: &[String],
) -> bool {
    for line in manifest_text.split('\n') {
        if dependency_on(line, libraries).is_some() {
            return true;
        }
    }
    return false;
}

/// What:
///  The program files naming one library's crate,
///  by their path under the crate's `src` folder.
/// Why:
///  A program file that names the crate proves the program depends on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesNamingOf(program, sources, underOf, library): string[]
/// ```
pub fn program_files_naming_of(
    program: &[PathBuf],
    sources: &CrateSources,
    under_of: &CrateUnderOf,
    library: &str,
) -> Vec<String> {
    // The crate path spelling this library's files write.
    let crate_path: String = crate_path_of(library);
    // The program files that write that path.
    let mut naming: Vec<String> = Vec::new();
    for file in program {
        let mut names: bool = false;
        if let Some(text) = sources.texts.get(file)
            && text.contains(crate_path.as_str())
        {
            names = true;
        }
        if names {
            naming.push(
                under_of
                    .get(file.as_path())
                    .cloned()
                    .unwrap_or_default(),
            );
        }
    }
    return naming;
}

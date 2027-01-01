//! What:
//!  The file each module of the crate is declared in,
//!  read from `#[path]` lines and an index file's `mod` lines,
//!  and the test targets the program manifest names.
//! Why:
//!  A sidecar follows its subject,
//!  and its subject is the file a `#[path]` line or an index `mod` line names.
//!  The manifest names test target roots,
//!  which are no sidecars even when their name ends in `_tests.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-subjects-of-sidecars.ts
//! ```

/// Import the existing manifest test-root parser.
use crate::source_placement_reading_the_crates_manifest::test_target_roots_of;
/// Import Node's dirname for the declaring file's folder.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the declared-file reader and its record.
use crate::split_rust_source_paths_declarations::{
    DeclaredFile,
    declared_files_of,
};
/// Import the declaration record and sidecar predicate.
use crate::split_rust_source_paths_paths::{
    Declaration,
    is_sidecar,
};
/// Import the source walk record and shared names.
use crate::split_rust_source_paths_sources::{
    CrateSources,
    PACKAGE_FOLDER,
    PROGRAM_MANIFEST,
    base_name_of,
};
/// Import ordered maps and sets for subjects and targets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import path types for the repository root.
use std::path::Path;

/// What:
///  How many subjects a chain of sidecars may follow.
/// Why:
///  A sidecar's subject is normally one file,
///  so a longer chain is a circle or a self reference,
///  which the sidecar reading refuses rather than follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SUBJECTS_IN_A_CHAIN = 8;
/// ```
pub const MOST_SUBJECTS_IN_A_CHAIN: usize = 8;

crate::message_only_error!(
    /// What:
    ///  The refusal when the program manifest cannot be read,
    ///  in the plain `Error` form the TypeScript throws.
    /// Why:
    ///  `testTargetsOf` reads the manifest and reports a sentence naming its path,
    ///  while an absent manifest is the one failure callers report directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class TestTargetsError extends Error {}
    /// ```
    TestTargetsError,
    "Error"
);

/// What:
///  Record one declaration in the subject map when it names a standing file.
/// Why:
///  A path line wins over an index `mod` line,
///  and an index line records only a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declare({ file, name, module, sidecarsOnly });
/// ```
fn declare_subject(
    by_folder: &BTreeMap<String, BTreeMap<String, String>>,
    subjects: &mut BTreeMap<String, Declaration>,
    under_of: &BTreeMap<String, String>,
    declaring_file: &str,
    declared: &DeclaredFile,
    sidecars_only: bool,
) {
    // What: the folder the declaring file stands in.
    let folder: String = dirname_of(declaring_file);
    // What: the file the declared name finds in that folder, when one stands.
    let file: &String = match by_folder.get(folder.as_str()) {
        Some(held) => match held.get(declared.name.as_str()) {
            Some(existing) => existing,
            None => return,
        },
        None => return,
    };
    if subjects.contains_key(file) {
        return;
    }
    if sidecars_only {
        // What: the declared file's path under `src`, empty when unlisted.
        let under: &str = under_of.get(file).map(String::as_str).unwrap_or("");
        if !is_sidecar(under) {
            return;
        }
    }
    // What: the module word the declaration supplies, absent when empty.
    let module: Option<String> = match &declared.module {
        Some(word) if !word.is_empty() => Some(word.clone()),
        _ => None,
    };
    let _ = subjects.insert(
        file.clone(),
        Declaration {
            declaring_file: declaring_file.to_string(),
            module,
        },
    );
}

/// What:
///  Every module of the crate another file declares,
///  by the declared file's absolute path.
/// Why:
///  A `#[path]` line makes the named file a module of the declaring file,
///  and an index `mod` line names a sidecar in the index's folder.
///  Keeping the first declaration makes a path line win over an index line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// subjectsOfSidecars({ sources, underOf });
/// ```
pub fn subjects_of_sidecars(
    sources: &CrateSources,
    under_of: &BTreeMap<String, String>,
) -> BTreeMap<String, Declaration> {
    // What: each folder's sources, keyed by their own file names.
    let mut by_folder: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for file in &sources.sources {
        // What: the folder this absolute source path stands in.
        let folder: String = dirname_of(file.as_str());
        // What: the file-name lookup already read for that folder.
        let held = by_folder.entry(folder).or_default();
        let _ = held.insert(base_name_of(file.as_str()).to_string(), file.clone());
    }
    // What: the declaration found for each declared file so far.
    let mut subjects: BTreeMap<String, Declaration> = BTreeMap::new();
    // What: every file the tree declares, read once in source order.
    let declarations: BTreeMap<String, Vec<DeclaredFile>> = declared_files_of(sources);
    // What: path declarations first, in the tree's source order.
    for file in &sources.sources {
        let declared: &Vec<DeclaredFile> = match declarations.get(file) {
            Some(found) => found,
            None => continue,
        };
        for one in declared {
            if one.of_index_file {
                continue;
            }
            declare_subject(
                &by_folder,
                &mut subjects,
                under_of,
                file.as_str(),
                one,
                false,
            );
        }
    }
    // What: index `mod` lines after them, recording sidecars only.
    for file in &sources.sources {
        let declared: &Vec<DeclaredFile> = match declarations.get(file) {
            Some(found) => found,
            None => continue,
        };
        for one in declared {
            if !one.of_index_file {
                continue;
            }
            declare_subject(
                &by_folder,
                &mut subjects,
                under_of,
                file.as_str(),
                one,
                true,
            );
        }
    }
    return subjects;
}

/// What:
///  The test target roots the program manifest names,
///  as their paths under the crate's `src` folder.
/// Why:
///  A test target root ends in `_tests.rs` yet takes its own row rather than following a subject,
///  so the manifest's `[[test]]` sections are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// testTargetsOf({ root });
/// ```
pub fn test_targets_of(root: &Path) -> Result<BTreeSet<String>, TestTargetsError> {
    // What: the program manifest's path under the repository root.
    let manifest_path = root.join(PROGRAM_MANIFEST);
    // What: a read failure is the Error the TypeScript reader throws.
    if let Err(error) = std::fs::read_to_string(manifest_path.as_path()) {
        return Err(TestTargetsError::new(format!(
            "{error}: open '{}'",
            manifest_path.display()
        )));
    }
    // What: the crate root whose manifest the shared parser reads.
    let crate_root = root.join(PACKAGE_FOLDER);
    return test_target_roots_of(crate_root.as_path()).map_err(TestTargetsError::new);
}

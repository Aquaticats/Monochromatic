//! What:
//!  The program files and the lifted libraries' files one placing gives.
//! Why:
//!  The placing reads each file's crate from the plan's data,
//!  so a file the move placed in a library is the library's even while it
//!  still stands under the program crate,
//!  and a crate name folded into the program is the program's.
//!  The lifted library files come from the existing lifted source reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { filesOfTheTwoSides } from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';
//! ```

/// Import the program crate source record and read refusal.
use crate::split_placement_inputs::{
    CrateSources,
    ReadingContext,
};
/// Import the placement data reader and its tree facts.
use crate::split_placement_tree::{
    PlacementDataWithTheFacts,
    PlacementTree,
    placement_data_of,
    placement_tree_of,
};
/// Import the tree source record the placement tree reads.
use crate::split_rust_source_paths_sources::CrateSources as TreeSources;
/// Import the placement reading and its input record.
use crate::split_file_placement::{
    Placements,
    PlacementsInput,
    placements_in,
};
/// Import the shared program predicate.
use crate::split_library_code_uses::is_the_program;
/// Import the lifted source reader and its file list.
use crate::split_library_source_rounds::{
    lifted_library_files_of,
    read_lifted_library_sources,
};
/// Import the source root helper.
use crate::split_placement_inputs::source_root_of;
/// Import the comment and literal blanker.
use crate::split_syntax_in_code_scans::text_outside_its_comments_and_literals;
/// Import the tree-relative path helper.
use crate::split_syntax_in_code_lines::name_in_tree;
/// Import the refusal type of this group.
use crate::split_program_dependencies_error::SplitProgramDependenciesError;
/// Import the returned file records.
use crate::split_program_dependencies_types::{
    LibraryFile,
    ProgramFile,
    TwoSides,
};
/// Import ordered maps for source texts.
use std::collections::BTreeMap;
/// Import the owned path type for the source root and absolute paths.
use std::path::PathBuf;

// Convert the shared program source walk into the placement tree's source record.
fn tree_sources_of(sources: &CrateSources) -> TreeSources {
    // Every file path as text for the tree record.
    let files: Vec<String> = sources
        .files
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // Every Rust source path as text.
    let source_paths: Vec<String> = sources
        .sources
        .iter()
        .map(|path| return path.to_string_lossy().into_owned())
        .collect();
    // Each source's text keyed by its absolute path text.
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in &sources.texts {
        let _ = texts.insert(
            path.to_string_lossy().into_owned(),
            text.clone(),
        );
    }
    return TreeSources {
        files,
        sources: source_paths,
        texts,
    };
}

/// What:
///  The files the placing gives the program and every lifted package's files,
///  each with its blanked code.
/// Why:
///  One placement reading decides which files are the program's,
///  and one lifted source read supplies the packages' files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function filesOfTheTwoSides({ root, sources, folded }) {
///   const sourceRoot = sourceRootOf({ root });
///   const data = await placementDataOf({ root });
///   const placements = placementsIn({ data, tree: placementTreeOf({ sources, sourceRoot }) });
///   ...
/// }
/// ```
pub fn files_of_the_two_sides(
    context: &ReadingContext,
    sources: &CrateSources,
    folded: &[String],
) -> Result<TwoSides, SplitProgramDependenciesError> {
    // The folder holding the program crate's sources.
    let source_root: PathBuf = source_root_of(context);
    // The plan's data and its own tree facts.
    let data: PlacementDataWithTheFacts = placement_data_of(context)?;
    // The tree facts built from the caller's source walk.
    let tree_sources: TreeSources = tree_sources_of(sources);
    let tree: PlacementTree =
        placement_tree_of(&tree_sources, source_root.as_path());
    // Every file's placing over that data and tree.
    let placements: Placements<'_> = placements_in(PlacementsInput {
        data: &data,
        tree: Some(&tree),
        files: None,
    })?;
    // The program files found so far.
    let mut program: Vec<ProgramFile> = Vec::new();
    for file in &sources.sources {
        // This file's path under the crate's `src` folder.
        let under: String = name_in_tree(source_root.as_path(), file.as_path());
        // Where the plan puts this file,
        // and nothing when no rule places it.
        let placed = placements.row_of(under.as_str())?;
        let row = match placed.row {
            Some(found) => found,
            None => continue,
        };
        if !is_the_program(row.crate_name.as_str(), folded) {
            continue;
        }
        // The file's text,
        // or empty text when the walk holds no entry for it.
        let text: &str = match sources.texts.get(file) {
            Some(found) => found.as_str(),
            None => "",
        };
        program.push(ProgramFile {
            file: file.clone(),
            under,
            code: text_outside_its_comments_and_literals(text),
        });
    }
    // Every lifted library's own sources.
    let libraries = read_lifted_library_sources(context)?;
    // Every file of those packages with its library and text.
    let lifted_files = lifted_library_files_of(libraries.as_slice());
    // The package files with their code blanked.
    let mut library_files: Vec<LibraryFile> = Vec::with_capacity(lifted_files.len());
    for file in lifted_files {
        let code: String =
            text_outside_its_comments_and_literals(file.text.as_str());
        library_files.push(LibraryFile {
            library: file.library,
            file: file.file,
            code,
        });
    }
    return Ok(TwoSides {
        program,
        libraries: library_files,
    });
}

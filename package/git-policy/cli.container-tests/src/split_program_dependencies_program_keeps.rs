//! What:
//!  Which dependency lines of the program's manifest step 11 keeps and which
//!  it loses,
//!  read from the tree.
//! Why:
//!  The manifest holds a line for every lifted library a program file names,
//!  and holds no line for a crate a lifted library took that no held program
//!  file writes.
//!  The manifest text is read once for both questions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dependencyLinesTheProgramKeeps } from './the-crate-split-rounds-left-dependency-lines-the-program-keeps.ts';
//! ```

/// Import the shared manifest dependency reader and line splitter.
use crate::split_manifest_syntax::{
    dependency_lines_in,
    dependency_on,
};
/// Import the shared reading constants and records.
use crate::split_placement_inputs::{
    CrateSources,
    PROGRAM_MANIFEST,
    ReadingContext,
    read_crate_sources,
    read_text,
};
/// Import the lifted crate name helper.
use crate::split_lifted_crate_names_library_names::library_crate_name_of;
/// Import the source line splitter.
use crate::split_syntax_in_code_lines::lines_of;
/// Import the comment and literal blanker.
use crate::split_syntax_in_code_scans::text_outside_its_comments_and_literals;
/// Import the crate paths helper for library crate paths.
use crate::split_program_dependencies_crate_paths::{
    library_crates_of,
    written_crate_path_of_a_library,
    writes_crate_path,
};
/// Import the refusal type.
use crate::split_program_dependencies_error::SplitProgramDependenciesError;
/// Import the line list readers.
use crate::split_program_dependencies_line_lists::{
    lines_to_lose,
    took_crates_of,
};
/// Import the two sides reader.
use crate::split_program_dependencies_two_sides::files_of_the_two_sides;
/// Import the returned records.
use crate::split_program_dependencies_types::{
    DependencyLineOwed,
    DependencyLinesReading,
    TwoSides,
};
/// Import ordered maps for the lifted crate map.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import owned path types for the manifest path.
use std::path::PathBuf;

/// What:
///  Read what the program's manifest owes the libraries and which dependency
///  lines the libraries took away.
/// Why:
///  The counts show the reading reached both sides,
///  owed names each library line the manifest lacks,
///  and toLose names each line that must go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dependencyLinesTheProgramKeeps({ root, lifted, folded, sources }): Promise<DependencyLinesReading>
/// ```
pub fn dependency_lines_the_program_keeps(
    context: &ReadingContext,
    lifted: &[String],
    folded: &[String],
    sources: Option<&CrateSources>,
) -> Result<DependencyLinesReading, SplitProgramDependenciesError> {
    // The program crate's sources,
    // taken here when the caller handed none.
    let owned_sources: CrateSources;
    let crate_sources: &CrateSources = match sources {
        Some(found) => found,
        None => {
            owned_sources = read_crate_sources(context)?;
            &owned_sources
        }
    };
    // The files the placing gives the program and every lifted package's files.
    let sides: TwoSides =
        files_of_the_two_sides(context, crate_sources, folded)?;
    // The program's manifest text,
    // read once for both questions asked of it.
    let manifest_path: PathBuf = context.root.join(PROGRAM_MANIFEST);
    let manifest: String = read_text(manifest_path.as_path())?;
    // Every dependency line of the manifest,
    // wherever its tables stand.
    let lines = dependency_lines_in(manifest.as_str());
    // The crate name of each lifted library.
    let library_crates: OrderedStringMap<String> = library_crates_of(lifted);
    // The code of every file the program crate still holds.
    let mut held: Vec<String> = Vec::with_capacity(crate_sources.sources.len());
    for file in &crate_sources.sources {
        // The file's text,
        // or empty text when the walk holds no entry for it.
        let text: &str = match crate_sources.texts.get(file) {
            Some(found) => found.as_str(),
            None => "",
        };
        held.push(text_outside_its_comments_and_literals(text));
    }
    // Which lifted library's files write each crate's path.
    let took = took_crates_of(
        lines.as_slice(),
        sides.libraries.as_slice(),
        &library_crates,
    );
    // The manifest's own lines,
    // which the `dependencyOn` question reads one at a time.
    let manifest_lines: Vec<String> = lines_of(manifest.as_str());
    // The lines the manifest owes.
    let mut owed: Vec<DependencyLineOwed> = Vec::new();
    for library in lifted {
        // The crate path a file of the program writes to name this library.
        let path: String = written_crate_path_of_a_library(library.as_str());
        // The program files that write it.
        let mut named: Vec<String> = Vec::new();
        for file in &sides.program {
            if writes_crate_path(file.code.as_str(), path.as_str()) {
                named.push(file.under.clone());
            }
        }
        if named.is_empty() {
            continue;
        }
        // Whether the manifest holds this library's line.
        let single: [String; 1] = [library.clone()];
        let holds_the_line: bool = manifest_lines.iter().any(|line| {
            let found = dependency_on(line.as_str(), &single);
            return match found {
                Some(found_library) => found_library == *library,
                None => false,
            };
        });
        if holds_the_line {
            continue;
        }
        owed.push(DependencyLineOwed {
            library: library.clone(),
            crate_name: library_crate_name_of(library.as_str()),
            files: named,
        });
    }
    // The lines that must go.
    let to_lose = lines_to_lose(
        lines.as_slice(),
        sides.program.as_slice(),
        held.as_slice(),
        &library_crates,
        &took,
    );
    return Ok(DependencyLinesReading {
        program_files: sides.program.len(),
        library_files: sides.libraries.len(),
        owed,
        to_lose,
    });
}

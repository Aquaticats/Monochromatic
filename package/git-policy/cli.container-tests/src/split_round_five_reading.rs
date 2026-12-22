//! What:
//!  Round five of the crate split:
//!  whether each library stands alone,
//!  with no library file or manifest naming the program or a library the
//!  lift order puts below it.
//! Why:
//!  The reading joins the placement data and tree,
//!  the shared path and manifest use readers,
//!  the lifted library source reader and the shared round reading record.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-the-reading.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundFive } from './the-crate-split-rounds-left-round-five-the-reading.ts';
//! ```

/// Import the placement data and tree readers.
use crate::split_placement_tree::{
    files_of_each_folder_of,
    placement_data_of,
    placement_tree_of,
};
/// Import the shared reading records,
/// source walk and root helper.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    ReadingContext,
    RoundReading,
    source_root_of,
};
/// Import the one-file placement reading.
use crate::split_file_placement::{
    PlacementFolderFiles,
    PlacementsInput,
    placements_in,
};
/// Import the tree source conversion.
use crate::split_sidecar_positions_tree_sources::tree_sources_of_input;
/// Import crate order,
/// file use counting and lifted source reading.
use crate::split_library_code_uses::order_of;
use crate::split_library_source_rounds::read_lifted_library_sources;
/// Import the manifest dependency uses reader.
use crate::split_dependency_uses::library_manifest_uses_of;
/// Import the round five refusal.
use crate::split_round_five_error::RoundFiveError;
/// Import the counted file records.
use crate::split_round_five_files::{
    files_of_the_crate,
    files_of_the_packages,
    program_roots_of,
};
/// Import the found record.
use crate::split_round_five_found::RoundFiveFound;
/// Import the known file collector.
use crate::split_round_five_known::known_files_of;
/// Import the reason and done helpers.
use crate::split_round_five_reason::{
    done_of,
    reason_of,
};
/// Import the tree facts builder and record.
use crate::split_placement_tree::PlacementTree;
/// Import the placement data with facts record.
use crate::split_placement_tree::PlacementDataWithTheFacts;
/// Import the owned path type for the source root and manifest paths.
use std::path::PathBuf;

// The round's number in the plan's order.
const ROUND_FIVE_NUMBER: usize = 5;
// The round's branch name the line prints.
const ROUND_FIVE_NAME: &str = "split-libraries-stand-alone";
// The noun the read count is printed with.
const LIBRARY_FILES_NOUN: &str = "library files";

// The early reading when the lift order could not be read.
fn unreadable_order_reading(problem: &str) -> RoundReading {
    return RoundReading {
        number: ROUND_FIVE_NUMBER,
        round: ROUND_FIVE_NAME.to_string(),
        done: false,
        read: ReadReading {
            count: 0,
            noun: LIBRARY_FILES_NOUN.to_string(),
        },
        reason: format!(
            "no library file can be counted, because the order the libraries stand in could not be read: {problem}"
        ),
        tool_failure: None,
    };
}

// The placement data read for round five.
fn placement_data_for(
    context: &ReadingContext
) -> Result<PlacementDataWithTheFacts, RoundFiveError> {
    return match placement_data_of(context) {
        Ok(found) => Ok(found),
        Err(error) => Err(RoundFiveError::from(error)),
    };
}

// Every source folder's files, as the placement reading consumes them.
fn folder_files_of(
    tree: &PlacementTree,
    data: &PlacementDataWithTheFacts,
) -> PlacementFolderFiles {
    // The manifest test target roots,
    // empty when the tree names none.
    let test_targets = data.test_targets.clone().unwrap_or_default();
    // Each folder's own files and its files below it.
    let files = files_of_each_folder_of(tree, &test_targets);
    return PlacementFolderFiles {
        own: files.own,
        below: files.below,
    };
}

/// What:
///  Round five,
///  `refactor/git-policy-cli-split-libraries-stand-alone`:
///  step five's changes,
///  removing the uses that keep a library from standing alone.
/// Why:
///  Done means at least one library file was counted and no library file or
///  manifest names the program,
///  a library below the file's own,
///  or a path the reading cannot place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundFive({ root, sources });
/// ```
pub fn round_five(
    context: &ReadingContext,
    sources: &CrateSources,
) -> Result<RoundReading, RoundFiveError> {
    // The plan's placement data and its tree facts.
    let data: PlacementDataWithTheFacts = placement_data_for(context)?;
    // The list of lifted libraries when it could not be read.
    if let Some(problem) = &data.lifted_libraries_problem {
        return Ok(unreadable_order_reading(problem.as_str()));
    }
    // The folder the crate's sources sit in.
    let source_root: PathBuf = source_root_of(context);
    // The supplied source walk in the tree facts shape.
    let tree_sources = tree_sources_of_input(sources);
    // The tree facts read from the supplied walk.
    let tree: PlacementTree = placement_tree_of(&tree_sources, source_root.as_path());
    // Each source folder's files for the mover's sidecar rule.
    let folder_files: PlacementFolderFiles = folder_files_of(&tree, &data);
    // The placing of every file of the crate.
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(&tree),
        files: Some(&folder_files),
    })?;
    // The order the crates stand in for one crate's use of another.
    let order: Vec<String> = order_of(data.lifted.as_slice(), data.folded.as_slice());
    // The placed files and module lookups over the supplied walk.
    let known = known_files_of(
        sources,
        &tree,
        &placements,
        source_root.as_path(),
    )?;
    // The library files the placement reading gives a crate.
    let crate_files = files_of_the_crate(&known, data.folded.as_slice(), order.as_slice());
    // Every lifted library's own sources.
    let libraries = read_lifted_library_sources(context)?;
    // The names of the program's root modules.
    let program_roots = program_roots_of(&known.module_chains, data.folded.as_slice());
    // Every file standing in a lifted library's own package.
    let package_files = files_of_the_packages(
        context.root.as_path(),
        libraries.as_slice(),
        &program_roots,
        data.folded.as_slice(),
        order.as_slice(),
    );
    // Every forbidden dependency entry of a standing library's manifest.
    let manifest_uses = library_manifest_uses_of(
        context.root.as_path(),
        data.lifted.as_slice(),
        data.folded.as_slice(),
        order.as_slice(),
    )?;
    // What the reading found over manifests,
    // crate files and package files.
    let mut found: RoundFiveFound = RoundFiveFound::new();
    for one in &manifest_uses {
        found.add_manifest_use(one);
    }
    for file in crate_files.iter().chain(package_files.iter()) {
        found.add_file(file);
    }
    // Whether the tree reads done,
    // and the sentence explaining it.
    let done: bool = done_of(&found);
    let reason: String = reason_of(&found);
    // The library file count,
    // the count the predicate read.
    let count: usize = found.library_files.len();
    return Ok(RoundReading {
        number: ROUND_FIVE_NUMBER,
        round: ROUND_FIVE_NAME.to_string(),
        done,
        read: ReadReading {
            count,
            noun: LIBRARY_FILES_NOUN.to_string(),
        },
        reason,
        tool_failure: None,
    });
}

//! What:
//!  The sidecars and old folder index files the move places by no row of their own:
//!  where a sidecar's subject puts it,
//!  and which old index files the move left behind.
//! Why:
//!  A sidecar follows its subject,
//!  an old index is replaced by a new index,
//!  and round 7 prints the counts and paths of both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-sidecars-and-old-index-files.ts
//! ```

/// Import the sidecar subject read.
use crate::split_rust_source_paths::Declaration;
/// Import the source path helpers.
use crate::split_rust_source_paths::{
    PROGRAM_CRATE,
    crate_and_path_of,
    folder_of,
    is_old_index_file,
    is_sidecar,
    subjects_of_sidecars,
    test_targets_of,
};
/// Import the source walk record and sidecar chain cap.
use crate::split_rust_source_paths::{
    CrateSources as TreeSources,
    MOST_SUBJECTS_IN_A_CHAIN,
};
/// Import the target test reader refusal.
use crate::split_rust_source_paths::TestTargetsError;
/// Import the shared placement data and standings.
use crate::split_rust_source_paths::{
    PlacementDataWithTheFacts,
    WhereEachTargetFolderStands,
};
/// Import one file's placement reading.
use crate::split_file_placement::Placements;
/// Import the placement row,
/// target path and crate folding helpers.
use crate::split_file_placement::{
    PlacementRow,
    crate_of_row,
    target_path_of,
};
/// Import the leftover target folder set.
use crate::split_sidecar_positions_target_folders::leftover_target_folders_of;
/// Import ordered collections for maps and sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import formatting for the manifest read refusal.
use std::fmt;
/// Import the repository root path type.
use std::path::Path;

/// What the sidecar and old-index reading found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftoversReading = { sidecars: number; sidecarsElsewhere: readonly string[]; sidecarsWithoutSubject: readonly string[]; sidecarsUnfollowed: readonly string[]; testTargets: number; oldIndexFiles: number; oldIndexFilesLeftBehind: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftoversReading {
    /// Every file whose name ends in `_tests.rs`.
    pub sidecars: usize,
    /// Sidecars that stand at another folder than their placement names.
    pub sidecars_elsewhere: Vec<String>,
    /// Sidecars whose subject no file of their folder names.
    pub sidecars_without_subject: Vec<String>,
    /// Sidecars whose subject placement the reading cannot follow.
    pub sidecars_unfollowed: Vec<String>,
    /// Sidecars the manifest names as test targets with no placing row.
    pub test_targets: usize,
    /// Every old folder index file.
    pub old_index_files: usize,
    /// Old index files whose folder holds no file in place.
    pub old_index_files_left_behind: Vec<String>,
}

/// Why the sidecar and old-index reading could not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Error;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftoversError {
    /// The manifest read refusal that stopped the reading.
    manifest: TestTargetsError,
}

/// The inherent methods that name,
/// print and describe the leftovers refusal.
impl LeftoversError {
    /// The TypeScript error class name this refusal stands for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return self.manifest.name();
    }

    /// The refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return self.manifest.message().to_string();
    }
}

/// Prints the refusal as its one sentence.
impl fmt::Display for LeftoversError {
    /// Write the refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Marks the refusal as a standard error,
/// so callers can propagate it with `?`.
impl std::error::Error for LeftoversError {}

/// Wraps the manifest read refusal in the leftovers refusal.
impl From<TestTargetsError> for LeftoversError {
    /// Wrap the manifest read refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: TestTargetsError) -> Self {
        return Self {
            manifest: error,
        };
    }
}

/// The prepared facts one sidecar and old-index reading is handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root: string; sources: CrateSources; data: PlacementData; placements: Placements; stands: WhereEachTargetFolderStands; folded: ReadonlySet<string>; underOf: ReadonlyMap<string, string>; inPlace: ReadonlySet<string> };
/// ```
pub struct LeftoversInput<'a, 'p> {
    /// Repository root the program manifest is read from.
    pub root: &'a Path,
    /// The crate's sources,
    /// read once for every predicate.
    pub sources: &'a TreeSources,
    /// The plan's placement data.
    pub data: &'a PlacementDataWithTheFacts,
    /// The placing of one file in the placement guide's order.
    pub placements: &'a Placements<'p>,
    /// Where each target folder of the plan's data stands after the move.
    pub stands: &'a WhereEachTargetFolderStands,
    /// The crate names the plan folds into the program.
    pub folded: &'a BTreeSet<String>,
    /// Each source's path under the crate's `src` folder.
    pub under_of: &'a BTreeMap<String, String>,
    /// The release files that stand at their placement.
    pub in_place: &'a BTreeSet<String>,
}

/// What a sidecar's subject or chain answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { inPlace?: boolean; countedApart?: string };
/// ```
enum SidecarPlacement {
    /// The sidecar stands where the placement names,
    /// or elsewhere.
    InPlace(
        /// Whether the sidecar stands exactly where the placement names it.
        bool,
    ),
    /// The chain cannot be followed to a place.
    Unfollowed,
}

/// The shared facts a sidecar placement and chain read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarPlaces = { placements: Placements; stands: WhereEachTargetFolderStands; folded: ReadonlySet<string>; subjects: ReadonlyMap<string, Declaration>; underOf: ReadonlyMap<string, string>; foldersInPlace: ReadonlySet<string>; targetFolders: ReadonlySet<string>; testTargets: ReadonlySet<string> };
/// ```
struct SidecarPlaces<'a, 'p> {
    /// The placing of one file.
    placements: &'a Placements<'p>,
    /// Where each target folder stands.
    stands: &'a WhereEachTargetFolderStands,
    /// The folded crate names.
    folded: &'a BTreeSet<String>,
    /// Each declared file's declaration,
    /// by its absolute path.
    subjects: &'a BTreeMap<String, Declaration>,
    /// Each source's path under `src`.
    under_of: &'a BTreeMap<String, String>,
    /// The folders that hold a release file in place.
    folders_in_place: &'a BTreeSet<String>,
    /// The target folder paths and their shelves.
    target_folders: &'a BTreeSet<String>,
    /// The manifest's test target roots.
    test_targets: &'a BTreeSet<String>,
}

/// Whether one file or sidecar stands at the whole path a row names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standsAtRow({ own, row, stands, folded });
/// ```
fn stands_at_row(
    own: &crate::split_rust_source_paths::CrateAndPath,
    row: &PlacementRow,
    stands: &WhereEachTargetFolderStands,
    folded: &BTreeSet<String>,
) -> bool {
    // The folder and file the row names, or the missing shelf key.
    let target = target_path_of(row, &stands.stands);
    if target.missing.is_some() {
        return false;
    }
    return own.crate_name == crate_of_row(row, folded)
        && folder_of(own.path.as_str()) == target.folder;
}

/// Where a sidecar whose subject is another sidecar stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeOfSidecarChain({ places, sidecar, subject, chain });
/// ```
fn place_of_sidecar_chain(
    places: &SidecarPlaces<'_, '_>,
    sidecar: &crate::split_rust_source_paths::CrateAndPath,
    subject: &str,
    chain: &BTreeSet<String>,
) -> SidecarPlacement {
    if chain.len() >= MOST_SUBJECTS_IN_A_CHAIN {
        return SidecarPlacement::Unfollowed;
    }
    // The subject of that sidecar, which is the next file of the chain.
    let next: String = match places
        .subjects
        .get(subject)
        .map(|found| return found.declaring_file.clone())
    {
        Some(found) => found,
        None => return SidecarPlacement::Unfollowed,
    };
    if chain.contains(&next) {
        return SidecarPlacement::Unfollowed;
    }
    // The chain with the next subject added.
    let mut next_chain: BTreeSet<String> = chain.clone();
    let _ = next_chain.insert(next.clone());
    return place_of_sidecar(places, sidecar, next.as_str(), &next_chain);
}

/// Where a sidecar's subject puts it,
/// or why the chain cannot say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeOfSidecar({ places, sidecar, subject, chain });
/// ```
fn place_of_sidecar(
    places: &SidecarPlaces<'_, '_>,
    sidecar: &crate::split_rust_source_paths::CrateAndPath,
    subject: &str,
    chain: &BTreeSet<String>,
) -> SidecarPlacement {
    // The subject's path under the crate's `src` folder.
    let under: String = places
        .under_of
        .get(subject)
        .cloned()
        .unwrap_or_default();
    // The subject's own place inside its crate.
    let own = crate_and_path_of(
        under.as_str(),
        places.stands.crate_of_spelled_folder(),
    );
    // The folder the subject's placement names.
    let folder: String = folder_of(own.path.as_str());
    // The row that places the subject standing where it stands.
    let its_row: Option<PlacementRow> = places
        .placements
        .row_of_the_file_standing_here(under.as_str())
        .row;
    if let Some(row) = its_row {
        return SidecarPlacement::InPlace(stands_at_row(
            sidecar,
            &row,
            places.stands,
            places.folded,
        ));
    }
    if is_old_index_file(under.as_str()) {
        let in_place: bool = sidecar.crate_name == PROGRAM_CRATE
            && sidecar.crate_name == own.crate_name
            && (places.folders_in_place.contains(folder.as_str())
                || places.target_folders.contains(folder.as_str()));
        return SidecarPlacement::InPlace(in_place);
    }
    if places.test_targets.contains(under.as_str()) {
        let in_place: bool = sidecar.crate_name == PROGRAM_CRATE
            && folder_of(sidecar.path.as_str()) == folder;
        return SidecarPlacement::InPlace(in_place);
    }
    if is_sidecar(under.as_str()) {
        return place_of_sidecar_chain(places, sidecar, subject, chain);
    }
    return SidecarPlacement::Unfollowed;
}

/// Read the sidecars and old index files the move does not place by a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// leftoversRead({ root, sources, data, placements, stands, folded, underOf, inPlace });
/// ```
pub fn leftovers_read(
    input: &LeftoversInput<'_, '_>,
) -> Result<LeftoversReading, LeftoversError> {
    // The test target roots the program manifest names.
    let test_targets: BTreeSet<String> = test_targets_of(input.root)?;
    // Each declared file's declaration, by its absolute path.
    let subjects: BTreeMap<String, Declaration> =
        subjects_of_sidecars(input.sources, input.under_of);
    // The folders that hold a release file in place.
    let mut folders_in_place: BTreeSet<String> = BTreeSet::new();
    for placed in input.in_place {
        let _ = folders_in_place.insert(folder_of(placed.as_str()));
    }
    // The target folder paths and their shelves.
    let target_folders: BTreeSet<String> =
        leftover_target_folders_of(input.data, input.stands);
    // Everything a sidecar's place is read from.
    let places = SidecarPlaces {
        placements: input.placements,
        stands: input.stands,
        folded: input.folded,
        subjects: &subjects,
        under_of: input.under_of,
        folders_in_place: &folders_in_place,
        target_folders: &target_folders,
        test_targets: &test_targets,
    };
    // What the reading found.
    let mut sidecars: usize = 0;
    let mut sidecars_elsewhere: Vec<String> = Vec::new();
    let mut sidecars_without_subject: Vec<String> = Vec::new();
    let mut sidecars_unfollowed: Vec<String> = Vec::new();
    let mut test_target_count: usize = 0;
    let mut old_index_files: usize = 0;
    let mut old_index_files_left_behind: Vec<String> = Vec::new();
    for file in &input.sources.sources {
        // This file's path under the crate's `src` folder.
        let under: String = input
            .under_of
            .get(file)
            .cloned()
            .unwrap_or_default();
        if is_old_index_file(under.as_str()) {
            old_index_files += 1;
            // The folder the index stands in.
            let folder: String = folder_of(under.as_str());
            if !folders_in_place.contains(folder.as_str())
                && !target_folders.contains(folder.as_str())
            {
                old_index_files_left_behind.push(under);
            }
            continue;
        }
        if !is_sidecar(under.as_str()) {
            continue;
        }
        sidecars += 1;
        // The row that places this sidecar standing where it stands.
        let its_own_row: Option<PlacementRow> = input
            .placements
            .row_of_the_file_standing_here(under.as_str())
            .row;
        if let Some(row) = its_own_row {
            let own = crate_and_path_of(
                under.as_str(),
                input.stands.crate_of_spelled_folder(),
            );
            if !stands_at_row(&own, &row, input.stands, input.folded) {
                sidecars_elsewhere.push(under);
            }
            continue;
        }
        if test_targets.contains(under.as_str()) {
            test_target_count += 1;
            continue;
        }
        // The subject this sidecar's own folder names.
        let subject: String = match places
            .subjects
            .get(file)
            .map(|found| return found.declaring_file.clone())
        {
            Some(found) => found,
            None => {
                sidecars_without_subject.push(under);
                continue;
            }
        };
        // The sidecar's own place inside its crate.
        let sidecar = crate_and_path_of(
            under.as_str(),
            input.stands.crate_of_spelled_folder(),
        );
        // The subjects this sidecar's chain has followed.
        let mut chain: BTreeSet<String> = BTreeSet::new();
        let _ = chain.insert(subject.clone());
        match place_of_sidecar(&places, &sidecar, subject.as_str(), &chain) {
            SidecarPlacement::InPlace(true) => continue,
            SidecarPlacement::InPlace(false) => sidecars_elsewhere.push(under),
            SidecarPlacement::Unfollowed => sidecars_unfollowed.push(under),
        }
    }
    return Ok(LeftoversReading {
        sidecars,
        sidecars_elsewhere,
        sidecars_without_subject,
        sidecars_unfollowed,
        test_targets: test_target_count,
        old_index_files,
        old_index_files_left_behind,
    });
}

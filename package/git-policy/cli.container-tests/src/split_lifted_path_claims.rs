//! What:
//!  The public surface of the split lifted path claims group:
//!  target paths inside a lifted package,
//!  expected file paths,
//!  the paths a lift owes and the combined lifted library readings.
//! Why:
//!  Rounds 3,
//!  9,
//!  10 and 11 import one facade for the typed records and functions this
//!  group ported from the five TypeScript modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from './the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts';
//! // export * from './the-crate-split-rounds-left-the-paths-a-lift-owes.ts';
//! // export * from './the-crate-split-rounds-left-whether-a-library-has-left.ts';
//! ```

/// Re-export the refusals of this group's readings.
pub use crate::split_lifted_path_claims_error::LiftPathClaimsError;
/// Re-export the public records and map aliases.
pub use crate::split_lifted_path_claims_types::{
    CrateUnderOf,
    DeclaredFilesByFile,
    ExpectedFiles,
    GivenFile,
    LiftedLibraryReading,
    NamedRow,
    PathsALiftOwes,
    PlacedPath,
};
/// Re-export the pure path shapes and sentences.
pub use crate::split_lifted_path_claims_shapes::{
    UnplacedFilesSentenceInput,
    library_target_path_of,
    no_expected_files,
    paths_no_file_stands_at_of,
    unplaced_files_sentence_of,
};
/// Re-export the expected-files reader.
pub use crate::split_lifted_path_claims_expected_files::{
    ExpectedFilesInput,
    expected_files_of,
};
/// Re-export the owed-path reader.
pub use crate::split_lifted_path_claims_owed::{
    PathsALiftOwesInput,
    paths_the_placing_gives_a_library,
};
/// Re-export the combined lifted library readings.
pub use crate::split_lifted_path_claims_readings::{
    LiftedLibraryReadingsInput,
    lifted_library_readings_of,
};
/// Re-export the shared types callers name in the records.
pub use crate::split_file_placement::PlacementRow;
/// Re-export the record naming where each target folder stands.
///
/// What:
///     `WhereEachTargetFolderStands` is the crate-split record of each target folder's path and shelf;
///     its sibling a bare folder name would lose the shelf the module paths take.
/// Why:
///     callers of the lifted path readings name it beside the other shared records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { WhereEachTargetFolderStands } from './split-rust-source-paths.ts';
/// ```
pub use crate::split_rust_source_paths::WhereEachTargetFolderStands;

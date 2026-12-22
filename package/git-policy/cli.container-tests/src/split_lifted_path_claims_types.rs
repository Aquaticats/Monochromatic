//! What:
//!  The public records of a lifted library's path claims,
//!  expected files,
//!  owed paths and combined lift reading.
//! Why:
//!  Follow-up rounds bind to these typed records instead of
//!  reading untyped JSON or copying a second row shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // types exported by the-path-a-lifted-file-stands-at*.ts,
//! // the-paths-a-lift-owes.ts and whether-a-library-has-left*.ts
//! ```

/// Import the shared placement row record.
use crate::split_file_placement::PlacementRow;
/// Import the shared declared file record.
use crate::split_rust_source_paths::DeclaredFile;
/// Import serialization for captured answers.
use serde::{
    Deserialize,
    Serialize,
};
/// Import ordered maps.
use std::collections::BTreeMap;
/// Import owned path type.
use std::path::PathBuf;

/// Each declaring file's declared files,
/// keyed by the declaring file's absolute path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, readonly DeclaredFile[]>;
/// ```
pub type DeclaredFilesByFile = BTreeMap<PathBuf, Vec<DeclaredFile>>;

/// Each source file's path under its crate's `src` folder,
/// keyed by the file's absolute path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, string>;
/// ```
pub type CrateUnderOf = BTreeMap<PathBuf, String>;

/// What:
///  One row of the placing that names a library,
///  with the key the plan's data writes it under.
/// Why:
///  A planning row is keyed by module name and a decided row by source path,
///  so the key supplies a file name when the row names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedRow = { readonly key: string; readonly row: PlacementRow };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedRow {
    /// The key the plan's data writes the row under.
    pub key: String,
    /// Where the plan puts the file.
    pub row: PlacementRow,
}

/// What:
///  One file the placing gives a library,
///  with the row or rule that placed it.
/// Why:
///  A given file still stands in the program crate until its lift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GivenFile = { readonly file: string; readonly row: PlacementRow };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenFile {
    /// The file's absolute path.
    pub file: PathBuf,
    /// The row that placed it.
    pub row: PlacementRow,
}

/// What:
///  Where one row's placement puts a file inside a library's package,
///  or the target folder's key the shelf file names no row for.
/// Why:
///  Missing and present paths are exclusive so held results cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacedPath = { readonly path?: string; readonly missing?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacedPath {
    /// The file's path under the library's package folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The target folder's key the shelf file holds no row for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// What:
///  The paths one library's files must stand at,
///  their count and the shelves no row names.
/// Why:
///  Every path is an absolute path inside the library's package,
///  in the order the rows and declarations name them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectedFiles = {
///   readonly paths: readonly string[];
///   readonly count: number;
///   readonly missingShelves: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpectedFiles {
    /// The absolute paths inside the library's package that must stand.
    pub paths: Vec<PathBuf>,
    /// How many paths those are.
    pub count: usize,
    /// The target folders the shelf file holds no row for.
    pub missing_shelves: Vec<String>,
}

/// What:
///  The paths one lift owes and the paths no file stands at.
/// Why:
///  Round eleven compares the expected paths against the lifted package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathsALiftOwes = {
///   readonly expected: ExpectedFiles;
///   readonly pathsNoFileStandsAt: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathsALiftOwes {
    /// The expected paths and missing shelves.
    pub expected: ExpectedFiles,
    /// The expected paths no regular file stands at,
    /// named from the repository root.
    pub paths_no_file_stands_at: Vec<String>,
}

/// What:
///  One library's lift as the facts of the tree answer it.
/// Why:
///  Rounds 3,
///  9,
///  10 and 11 read one typed record per library and print each fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibraryReading = {
///   library: string; manifest: string; manifestStands: boolean;
///   packageSources: number; namedPlaces: number;
///   stillStanding: readonly string[]; pathsNoFileStandsAt: readonly string[];
///   filesExpected: number; programFilesNaming: readonly string[];
///   manifestNames: boolean; readmeStands: boolean; buildStands: boolean;
///   unpinnedDependencies: readonly string[];
///   programDependencies: readonly string[];
///   programPaths: readonly string[];
///   lifted: boolean; why: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedLibraryReading {
    /// The library's job name.
    pub library: String,
    /// Its manifest's path as a reader opens it from the repository root.
    pub manifest: String,
    /// Whether a manifest stands there and declares a package.
    pub manifest_stands: bool,
    /// How many Rust sources its package holds.
    pub package_sources: usize,
    /// How many plan rows name the library.
    pub named_places: usize,
    /// Files the placing gives it that still stand in the program crate.
    pub still_standing: Vec<String>,
    /// Paths inside its package that no file stands at.
    pub paths_no_file_stands_at: Vec<String>,
    /// How many paths the placing names for its files.
    pub files_expected: usize,
    /// Program files naming its crate,
    /// by path under the crate's `src`.
    pub program_files_naming: Vec<String>,
    /// Whether the program manifest names the library as a dependency.
    pub manifest_names: bool,
    /// Whether a README stands beside its manifest.
    pub readme_stands: bool,
    /// Whether a BUILD stands beside its manifest.
    pub build_stands: bool,
    /// Library crates named by its files whose manifest entry is not pinned.
    pub unpinned_dependencies: Vec<String>,
    /// Manifest dependency entries naming the program or a folded crate.
    pub program_dependencies: Vec<String>,
    /// Package files that write the program crate's name.
    pub program_paths: Vec<String>,
    /// Whether every fact the reading answers holds.
    pub lifted: bool,
    /// One sentence for each fact that does not hold.
    pub why: Vec<String>,
}

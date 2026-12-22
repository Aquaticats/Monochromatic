//! What:
//!  The shapes one reading of the crate's loops answers:
//!  file loops,
//!  folder loops,
//!  group loops,
//!  mutual folder pairs and the counts a reader checks them by.
//! Why:
//!  The printed lines and the JSON data are built from one record,
//!  so the words of a line and the fields of the data cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-reading-shapes.ts
//! ```

/// Import the use records.
use crate::crate_loop_use_shapes::{Unfollowed, Use};
/// Import serde's serializer for the branch words.
use serde::ser::{Serialize, Serializer};
use serde::de::{Deserialize, Deserializer, Error};

/// One loop between files,
/// with how many of its own uses stand inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileLoop = { size: number; files: readonly string[]; usesInside: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLoop {
    // How many files the loop holds.
    pub size: usize,
    // The files in code-unit order.
    pub files: Vec<String>,
    // How many uses have both ends in this loop.
    pub uses_inside: usize,
}

/// One loop between target folders,
/// each with the crates it spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderLoop = { size: number; folders: readonly string[]; crates: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FolderLoop {
    // How many folders the loop holds.
    pub size: usize,
    // The folders in code-unit order.
    pub folders: Vec<String>,
    // The distinct crate names of those folders, sorted.
    pub crates: Vec<String>,
}

/// One loop between groups of target folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GroupLoop = { size: number; groups: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GroupLoop {
    // How many groups the loop holds.
    pub size: usize,
    // The group names in code-unit order.
    pub groups: Vec<String>,
}

/// What ends one mutual pair of target folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairEnds = 'ROW' | 'CODE';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairEnds {
    // A placement row moves files to end the pair.
    Row,
    // A change of code ends the pair.
    Code,
}

impl Serialize for PairEnds {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return match self {
            PairEnds::Row => serializer.serialize_str("ROW"),
            PairEnds::Code => serializer.serialize_str("CODE"),
        };
    }
}

impl<'de> Deserialize<'de> for PairEnds {
    fn deserialize<D>(deserializer: D) -> Result<PairEnds, D::Error>
    where
        D: Deserializer<'de>,
    {
        let text: String = String::deserialize(deserializer)?;
        return match text.as_str() {
            "ROW" => Ok(PairEnds::Row),
            "CODE" => Ok(PairEnds::Code),
            _ => Err(D::Error::custom(format!("unknown pair end: {text}"))),
        };
    }
}

/// Why a change of code ends a pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairWhy = 'a loop between files' | 'every file of one folder' | '';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairWhy {
    // A placement row ends the pair, so no code reason applies.
    Empty,
    // Two files of the pair stand in one loop between files.
    LoopBetweenFiles,
    // No set of files ends it without moving every file of one folder.
    EveryFileOfOneFolder,
}

impl Serialize for PairWhy {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return match self {
            PairWhy::Empty => serializer.serialize_str(""),
            PairWhy::LoopBetweenFiles => serializer.serialize_str("a loop between files"),
            PairWhy::EveryFileOfOneFolder => {
                serializer.serialize_str("every file of one folder")
            }
        };
    }
}

impl<'de> Deserialize<'de> for PairWhy {
    fn deserialize<D>(deserializer: D) -> Result<PairWhy, D::Error>
    where
        D: Deserializer<'de>,
    {
        let text: String = String::deserialize(deserializer)?;
        return match text.as_str() {
            "" => Ok(PairWhy::Empty),
            "a loop between files" => Ok(PairWhy::LoopBetweenFiles),
            "every file of one folder" => Ok(PairWhy::EveryFileOfOneFolder),
            _ => Err(D::Error::custom(format!("unknown pair why: {text}"))),
        };
    }
}

/// Uses of each direction after the named files have moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MoveCounts = { firstToSecond: number; secondToFirst: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveCounts {
    // Uses running from the first folder into the second after the move.
    pub first_to_second: usize,
    // Uses running from the second folder into the first after the move.
    pub second_to_first: usize,
}

/// One pair of target folders that use each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderPair = {
///   first: string; second: string; ends: 'ROW' | 'CODE';
///   why: 'a loop between files' | 'every file of one folder' | '';
///   moved: readonly string[]; fileLoop: readonly string[];
///   afterTheMove: { firstToSecond: number; secondToFirst: number };
///   firstToSecond: readonly Use[]; secondToFirst: readonly Use[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderPair {
    // The first folder in code-unit order.
    pub first: String,
    // The second folder in code-unit order.
    pub second: String,
    // What ends the pair.
    pub ends: PairEnds,
    // Why a change of code ends it, or empty for a row.
    pub why: PairWhy,
    // Files to move to the other folder, when a row ends it.
    pub moved: Vec<String>,
    // The file loop that holds two of the pair's files, when it does.
    pub file_loop: Vec<String>,
    // Uses of each direction once the named files have moved.
    pub after_the_move: MoveCounts,
    // Uses running from the first folder into the second.
    pub first_to_second: Vec<Use>,
    // Uses running from the second folder into the first.
    pub second_to_first: Vec<Use>,
}

/// What one reading counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadCounts = { sourceFiles: number; releaseFiles: number; testOnlyFiles: number; unreachedFiles: string[]; pathsWritten: number; usesInsideOneFile: number; pathsOfAnotherCrate: number; targetFolders: number; mutualPairs: number; usesFollowed: number; usesNamingAnUnplacedFile: number; usesNamingATestOnlyFile: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadCounts {
    // Every `.rs` file under the crate's source folder.
    pub source_files: usize,
    // The files the release build compiles, including unreached files.
    pub release_files: usize,
    // The files only a test-gated declaration reaches.
    pub test_only_files: usize,
    // Every `.rs` file no `mod` declaration reaches.
    pub unreached_files: Vec<String>,
    // How many paths the release files wrote.
    pub paths_written: usize,
    // How many paths named only names of the writing file.
    pub uses_inside_one_file: usize,
    // How many paths named another crate.
    pub paths_of_another_crate: usize,
    // Every target folder the placement data gives the release files.
    pub target_folders: usize,
    // How many pairs of target folders use each other.
    pub mutual_pairs: usize,
    // How many uses were followed to a defining file.
    pub uses_followed: usize,
    // How many uses named a file no placement row covers.
    pub uses_naming_an_unplaced_file: usize,
    // How many uses named a file outside the release build.
    pub uses_naming_a_test_only_file: usize,
}

/// What the reading found about the group data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GroupsInfo = { stands: boolean; file: string; ungroupedFolders: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupsInfo {
    // Whether the group data file stood.
    pub stands: bool,
    // The repository-relative path the reading looked for.
    pub file: String,
    // The graph's folders no group names.
    pub ungrouped_folders: Vec<String>,
}

/// The whole reading of one crate's loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LoopsReading = { read: ReadCounts; uses: Use[]; unfollowed: Unfollowed[]; fileLoops: FileLoop[]; folderLoops: FolderLoop[]; groups: GroupsInfo; groupLoops: GroupLoop[]; pairs: FolderPair[]; unplaced: string[]; anyLoop: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoopsReading {
    // What the reading counted.
    pub read: ReadCounts,
    // Every placed use followed to its defining file.
    pub uses: Vec<Use>,
    // Every path the walk could not follow, in source order.
    pub unfollowed: Vec<Unfollowed>,
    // Loops between files, largest first.
    pub file_loops: Vec<FileLoop>,
    // Loops between target folders, largest first.
    pub folder_loops: Vec<FolderLoop>,
    // The group data and ungrouped folders.
    pub groups: GroupsInfo,
    // Loops between groups when the group data stood.
    pub group_loops: Vec<GroupLoop>,
    // Every mutual pair of target folders, code-ended first.
    pub pairs: Vec<FolderPair>,
    // Release files no placement row covers.
    pub unplaced: Vec<String>,
    // Whether any loop of any kind stands.
    pub any_loop: bool,
}

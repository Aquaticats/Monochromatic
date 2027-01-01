//! What:
//!  The tree facts and the mover's data reading a placement is handed.
//! Why:
//!  A placement row alone cannot say where a sidecar's subject stands or
//!  which modules share a folder,
//!  so the reading is handed the walked tree facts beside the plan's data.
//!  The mover's own readers already exist for the planning data,
//!  the decided rows,
//!  the group record and the source layout,
//!  so this file joins them and keeps their refusal classes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-placing-is-handed.ts
//! ```

/// Import the planning data reader and its error type.
use crate::crate_loop_reading_steps::PlacementRow as CrateSplitPlacementRow;
/// Import the existing source layout reader.
use crate::source_layout::read_source_layout;
/// Import the source layout refusal type.
use crate::source_layout_error::SourceLayoutReadError;
/// Import the existing placement data and row records.
use crate::source_placement::PlacementData;
/// Import the placement data refusal type.
use crate::source_placement::PlacementDataError;
/// Import the existing placement row record.
use crate::source_placement::PlacementRow;
/// Import the group record type.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the existing decided rows reader.
use crate::source_placement_reading_the_decided_rows::read_every_decided_row;
/// Import the existing group record reader and error type.
use crate::source_placement_reading_the_group_record::{
    GroupRecordError,
    read_group_record,
};
/// Import the existing planning data reader.
use crate::source_placement_reading_the_planning_data::read_placement_data;
/// Import the shared sidecar declaration record.
use crate::split_rust_source_paths_paths::Declaration;
/// Import the source walk record.
use crate::split_rust_source_paths_sources::{
    CrateSources,
    PROGRAM_CRATE,
};
/// Import the standing folder record.
use crate::split_rust_source_paths_standing::ModulesStandingInFolders;
/// Import the target folder standing record.
use crate::split_rust_source_paths_target_folders::WhereEachTargetFolderStands;
/// Import ordered collections for tree facts and maps.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import formatting for the combined mover reading refusal.
use std::fmt;
/// Import path types for the tree root and injected files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The mover's own reading of the plan's data.
/// Why:
///  One placement rule is asked with the data,
///  the decided rows,
///  the optional group record and the two names a move must not type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMoversReading = { data: PlacementData; decided: ReadonlyMap<string, PlacementRow>; group?: TheGroupOfEachTargetFolder; programCrate: string; sourceFolder: string };
/// ```
#[derive(Debug, Clone)]
pub struct TheMoversReading {
    /// The mover's reading of the planning data.
    pub data: PlacementData,
    /// Every decided row keyed by the path its round wrote.
    pub decided: BTreeMap<String, PlacementRow>,
    /// The group record,
    /// when the tree holds one.
    pub group: Option<TheGroupOfEachTargetFolder>,
    /// The program crate's name,
    /// spelled `cli` in the data.
    pub program_crate: String,
    /// The source root under the crate's `src`,
    /// empty at `src` itself.
    pub source_folder: String,
}

/// What:
///  The tree facts one placement reading is handed beside the plan's data.
/// Why:
///  A sidecar's subject,
///  the modules standing in a folder and every path under `src` are tree facts the plan's data does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementTree = { standing: ModulesStandingInFolders; subjects: ReadonlyMap<string, Declaration>; paths: ReadonlySet<string>; sources: CrateSources; sourceRoot: string; declarers: ReadonlyMap<string, readonly string[]> };
/// ```
#[derive(Debug, Clone)]
pub struct PlacementTree {
    /// The modules standing in each source folder.
    pub standing: ModulesStandingInFolders,
    /// The file declaring each module,
    /// keyed by its path under `src`.
    pub subjects: BTreeMap<String, Declaration>,
    /// Every source path under `src`.
    pub paths: BTreeSet<String>,
    /// The walked source records and their text.
    pub sources: CrateSources,
    /// The folder the sources stand in.
    pub source_root: PathBuf,
    /// The declaring files of each `#[path]` name,
    /// in walk order.
    pub declarers: BTreeMap<String, Vec<String>>,
}

/// What:
///  The plan's data joined with the tree facts and the two readings of it.
/// Why:
///  A caller that reads the crate and the data passes one record,
///  and a reading that could not produce the mover's data keeps the reason rather than refusing the whole tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementDataWithTheFacts = PlacementData & { tree?: PlacementTree; mover?: TheMoversReading; moverProblem?: string };
/// ```
#[derive(Debug, Clone)]
pub struct PlacementDataWithTheFacts {
    /// Each module's crate-split planning row.
    pub placements: BTreeMap<String, CrateSplitPlacementRow>,
    /// Each source folder's target list.
    pub folder_targets: BTreeMap<String, Vec<String>>,
    /// The target folder standings,
    /// when the group file was read.
    pub stands: Option<WhereEachTargetFolderStands>,
    /// The reason the group file could not be read,
    /// when it could not.
    pub stands_problem: Option<String>,
    /// Each crate-split decided row keyed by its source path.
    pub decided: BTreeMap<String, CrateSplitPlacementRow>,
    /// The manifest test target roots,
    /// when a tree was read.
    pub test_targets: Option<BTreeSet<String>>,
    /// The lifted library names,
    /// in lift order.
    pub lifted: Vec<String>,
    /// The folded library names,
    /// in plan order.
    pub folded: Vec<String>,
    /// The reason the lifted libraries list could not be read,
    /// when it could not.
    pub lifted_libraries_problem: Option<String>,
    /// The tree facts read from the walk,
    /// when one was made.
    pub tree: Option<PlacementTree>,
    /// The mover's own reading of the data,
    /// when one was made.
    pub mover: Option<TheMoversReading>,
    /// The reason the mover's reading failed,
    /// when it failed.
    pub mover_problem: Option<String>,
}

/// What:
///  Why the mover's placement facts could not be read.
/// Why:
///  Callers branch on the TypeScript error class,
///  and a missing file or malformed JSON keeps the class the live reader throws
///  rather than the class an existing lower-level helper returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMoversReadingError = PlacementDataError | TheGroupOfEachTargetFolderError | SourceLayoutError | Error | SyntaxError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoversReadingError {
    /// The planning data or decided rows refused their shape.
    PlacementData {
        /// The shared planning data refusal.
        error: PlacementDataError,
    },
    /// The group record refused its shape.
    GroupRecord {
        /// The shared group record refusal.
        error: GroupRecordError,
    },
    /// The source layout reader refused the manifest,
    /// data or lifts.
    Layout {
        /// The shared source layout refusal.
        error: SourceLayoutReadError,
    },
    /// A file the TypeScript reader opens directly could not be read.
    Io {
        /// The file path the message names.
        path: String,
        /// The operating-system reason.
        reason: String,
    },
    /// A JSON file the TypeScript reader parses could not be parsed.
    Json {
        /// The parser detail the refusal sentence carries.
        detail: String,
    },
}

/// What:
///  Helpers on the mover reading refusal.
/// Why:
///  Callers read its TypeScript class name and exact sentence.
impl MoversReadingError {
    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejected readings compare the class name as well as the text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            MoversReadingError::PlacementData {
                error,
            } => error.name(),
            MoversReadingError::GroupRecord {
                error,
            } => error.name(),
            MoversReadingError::Layout {
                error,
            } => error.name(),
            MoversReadingError::Io {
                ..
            } => "Error",
            MoversReadingError::Json {
                ..
            } => "SyntaxError",
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print one sentence and fixtures compare its normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            MoversReadingError::PlacementData {
                error,
            } => error.message().to_string(),
            MoversReadingError::GroupRecord {
                error,
            } => error.to_string(),
            MoversReadingError::Layout {
                error,
            } => error.message(),
            MoversReadingError::Io {
                path,
                reason,
            } => format!("{reason}: open '{path}'"),
            MoversReadingError::Json {
                detail,
            } => detail.clone(),
        };
    }
}

/// What:
///  Render the refusal as its exact sentence.
/// Why:
///  Display and the captured message are one text.
impl fmt::Display for MoversReadingError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Display and the captured message are one text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  The standard error trait for the mover reading refusal.
/// Why:
///  Callers can propagate it like any other reader error.
impl std::error::Error for MoversReadingError {}

/// What:
///  Map one planning data or decided row refusal to its TypeScript class.
/// Why:
///  The existing reader turns a missing file or malformed JSON into `PlacementDataError`,
///  while TypeScript throws `Error` or `SyntaxError` for those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementDataError instanceof ...;
/// ```
fn placement_error_of(error: PlacementDataError) -> MoversReadingError {
    let message: &str = error.message();
    if let Some(rest) = message.strip_prefix("The planning data '")
        && let Some((path, reason)) = rest.split_once("' could not be read: ")
    {
        return MoversReadingError::Io {
            path: path.to_string(),
            reason: reason.to_string(),
        };
    }
    if let Some(rest) = message.strip_prefix("The planning data '")
        && let Some((_, detail)) = rest.split_once("' is not JSON: ")
    {
        return MoversReadingError::Json {
            detail: detail.to_string(),
        };
    }
    if message.starts_with("The decided rows '")
        && let Some((_, detail)) = message.split_once("' are not JSON: ")
    {
        return MoversReadingError::Json {
            detail: detail.to_string(),
        };
    }
    return MoversReadingError::PlacementData {
        error,
    };
}

/// What:
///  Read the group record when one stands,
///  keeping the TypeScript error class for an invalid JSON file.
/// Why:
///  The group file is optional,
///  and its absence is the one error the reading goes on without.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theGroupOrNothing({ groupPath });
/// ```
fn the_group_or_nothing(
    group_path: &Path
) -> Result<Option<TheGroupOfEachTargetFolder>, MoversReadingError> {
    match std::fs::metadata(group_path) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(MoversReadingError::Io {
                path: group_path.to_string_lossy().into_owned(),
                reason: error.to_string(),
            });
        }
    }
    return match read_group_record(group_path) {
        Ok(record) => Ok(Some(record)),
        Err(error) => {
            let path_text: String = group_path.to_string_lossy().into_owned();
            let invalid_json_prefix: String = format!("{path_text} holds no object: ");
            let findings = error.findings();
            if findings.len() == 1
                && let Some(detail) = findings[0].strip_prefix(invalid_json_prefix.as_str())
            {
                return Err(MoversReadingError::Json {
                    detail: detail.to_string(),
                });
            }
            return Err(MoversReadingError::GroupRecord {
                error,
            });
        }
    };
}

/// What:
///  Read the two names a move must not type,
///  falling back when the program manifest is absent.
/// Why:
///  A fixture tree of a reading's own holds the data and no manifest,
///  so its rows name `cli` and its sources stand at `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theNamesOfTheMove({ crateRoot, dataPath });
/// ```
fn the_names_of_the_move(
    crate_root: &Path,
    data_path: &Path,
) -> Result<(String, String), MoversReadingError> {
    // What: the lifts file the move reads beside the crate's placement rows.
    let lifts_path: PathBuf = crate_root
        .join("layout-placement")
        .join("the-libraries-the-split-lifts.json");
    let layout = match read_source_layout(crate_root, data_path, lifts_path.as_path()) {
        Ok(found) => found,
        Err(SourceLayoutReadError::ManifestRead {
            path,
            reason,
        }) => {
            // What: whether the manifest is missing rather than unreadable for another reason.
            let missing: bool = match std::fs::metadata(path.as_str()) {
                Ok(_) => false,
                Err(error) => error.kind() == std::io::ErrorKind::NotFound,
            };
            if missing {
                return Ok((PROGRAM_CRATE.to_string(), String::new()));
            }
            return Err(MoversReadingError::Io {
                path,
                reason,
            });
        }
        Err(SourceLayoutReadError::PlacementData(error)) => {
            return Err(placement_error_of(error));
        }
        Err(error) => {
            return Err(MoversReadingError::Layout {
                error,
            });
        }
    };
    return Ok((layout.program_crate, layout.source_folder));
}

/// What:
///  Read the mover's placement facts from the four files the plan is written in.
/// Why:
///  One call answers the planning data,
///  the decided rows,
///  the optional group record and the two names the move must not type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theMoversReadingOf({ crateRoot, dataPath, decidedPath, groupPath });
/// ```
pub fn the_movers_reading_of(
    crate_root: &Path,
    data_path: &Path,
    decided_path: &Path,
    group_path: &Path,
) -> Result<TheMoversReading, MoversReadingError> {
    // What: the optional group record, read before the data as TypeScript does.
    let group: Option<TheGroupOfEachTargetFolder> = the_group_or_nothing(group_path)?;
    // What: the mover's planning data, with its TypeScript error class kept.
    let data: PlacementData = match read_placement_data(data_path) {
        Ok(found) => found,
        Err(error) => return Err(placement_error_of(error)),
    };
    // What: every decided row, with its TypeScript error class kept.
    let decided: BTreeMap<String, PlacementRow> = match read_every_decided_row(decided_path) {
        Ok(found) => found,
        Err(error) => return Err(placement_error_of(error)),
    };
    // What: the program crate name and source folder, or the fixture fallback.
    let (program_crate, source_folder): (String, String) =
        the_names_of_the_move(crate_root, data_path)?;
    return Ok(TheMoversReading {
        data,
        decided,
        group,
        program_crate,
        source_folder,
    });
}

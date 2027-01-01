//! What:
//!  The narrow boundary round eight asks of the existing placement modules.
//! Why:
//!  Round eight only needs the crate the placement gives one source file,
//!  and the lifted libraries decision that names the libraries the plan lifts.
//!  The placement rows and the crate-source walk stay in their existing owners.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placementDataOf } from './the-crate-split-rounds-left-placement-data.ts';
//! // import { liftedLibrariesReadingOf } from './the-crate-split-rounds-left-lifted-libraries.ts';
//! ```

/// Import the placement data reader.
use crate::crate_loop_placement_data::placement_data_of;
/// Import the placement row reader.
use crate::crate_loop_placement_rows::Placements;
/// Import the existing crate-source record.
use crate::source_layout_repair_placement::RepairCrateSources;
/// Import the existing crate manifest reader.
use crate::source_placement_reading_the_crates_manifest::the_crates_manifest;
/// Import the refusal type.
use crate::split_printed_manifest_names_reading_error::SplitPrintedManifestNamesReadError;
/// Import the path and line helpers.
use crate::split_printed_manifest_names_text_and_paths::{
    name_in_tree,
    one_line,
};
/// Import the JSON value type for the lifts file.
use serde_json::Value;
/// Import the ordered text map the existing placement reader takes.
use std::collections::BTreeMap;
/// Import path types for the root and the lifts file.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The libraries decision file relative to the repository root.
/// Why:
///  Every refusal of the decision names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED_LIBRARIES = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';
/// ```
pub const LIFTED_LIBRARIES: &str =
    "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json";

/// What:
///  The member listing libraries lifted into packages of their own.
/// Why:
///  A file's crate is excused only when this list names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED = 'lifted, in the order of the lifts';
/// ```
const LIFTED: &str = "lifted, in the order of the lifts";

/// What:
///  The member listing crate names folded into the program.
/// Why:
///  A folded crate is the program and keeps no library's excuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDED = 'folded into the program';
/// ```
const FOLDED: &str = "folded into the program";

/// What:
///  The two crate lists the lifted libraries decision answered,
///  and why no list could be read when none could.
/// Why:
///  Round eight turns a missing decision into a printed refusal rather than an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibrariesReading = { lifted: readonly string[]; folded: readonly string[]; problem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiftedLibrariesIn {
    /// The libraries that become packages of their own,
    /// in lift order.
    pub lifted: Vec<String>,
    /// The crate names that fold into the program.
    pub folded: Vec<String>,
    /// Why no list of lifted libraries could be read,
    /// absent when one was read.
    pub problem: Option<String>,
}

/// What:
///  The one member of an object whose value is itself an object or array.
/// Why:
///  The lifts reader treats an array as an object-shaped value and ignores scalars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberOf({ holder, name }: { holder: object; name: string }): { readonly member?: object }
/// ```
fn member_of<'a>(
    holder: &'a Value,
    name: &str,
) -> Option<&'a Value> {
    return match holder {
        Value::Object(object) => match object.get(name) {
            Some(found) if found.is_object() || found.is_array() => Some(found),
            _ => None,
        },
        _ => None,
    };
}

/// What:
///  The string values one member holds,
///  read from their own values.
/// Why:
///  The lifts lists are arrays of crate names and malformed entries are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textsIn({ holder, name }: { holder: object; name: string }): readonly string[]
/// ```
fn texts_in(
    holder: &Value,
    name: &str,
) -> Vec<String> {
    // The member's value, when the holder holds one of that name.
    let member: &Value = match member_of(holder, name) {
        Some(found) => found,
        None => return Vec::new(),
    };
    // The string values the member carries.
    let mut texts: Vec<String> = Vec::new();
    match member {
        Value::Array(items) => {
            for item in items {
                if let Some(text) = item.as_str() {
                    texts.push(text.to_string());
                }
            }
        }
        Value::Object(object) => {
            for item in object.values() {
                if let Some(text) = item.as_str() {
                    texts.push(text.to_string());
                }
            }
        }
        _ => {}
    }
    return texts;
}

/// What:
///  Read which libraries the plan lifts and which crate names fold into the program.
/// Why:
///  Round eight needs the lift list and answers its refusal when the file cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liftedLibrariesReadingOf(context: ReadingContext): LiftedLibrariesReading
/// ```
pub fn lifted_libraries_in(root: &Path) -> LiftedLibrariesIn {
    // The decision's own path, which every refusal names.
    let document: PathBuf = root.join(LIFTED_LIBRARIES);
    if !document.is_file() {
        return LiftedLibrariesIn {
            lifted: Vec::new(),
            folded: Vec::new(),
            problem: Some(format!(
                "no list of lifted libraries stands at {LIFTED_LIBRARIES}"
            )),
        };
    }
    // The decision file's whole text, or the refusal the reading prints.
    let text: String = match std::fs::read_to_string(document.as_path()) {
        Ok(read) => read,
        Err(error) => {
            return LiftedLibrariesIn {
                lifted: Vec::new(),
                folded: Vec::new(),
                problem: Some(format!(
                    "{LIFTED_LIBRARIES} is not valid JSON: {}",
                    one_line(error.to_string().as_str())
                )),
            };
        }
    };
    // What the decision file parsed to.
    let parsed: Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(error) => {
            return LiftedLibrariesIn {
                lifted: Vec::new(),
                folded: Vec::new(),
                problem: Some(format!(
                    "{LIFTED_LIBRARIES} is not valid JSON: {}",
                    one_line(error.to_string().as_str())
                )),
            };
        }
    };
    if !parsed.is_object() && !parsed.is_array() {
        return LiftedLibrariesIn {
            lifted: Vec::new(),
            folded: Vec::new(),
            problem: Some(format!("{LIFTED_LIBRARIES} is not a JSON object")),
        };
    }
    // The two lists the decision holds.
    let lifted: Vec<String> = texts_in(&parsed, LIFTED);
    let folded: Vec<String> = texts_in(&parsed, FOLDED);
    if lifted.is_empty() {
        return LiftedLibrariesIn {
            lifted,
            folded,
            problem: Some(format!("{LIFTED_LIBRARIES} names no lifted library")),
        };
    }
    return LiftedLibrariesIn {
        lifted,
        folded,
        problem: None,
    };
}

/// What:
///  The placement of every file of one crate,
///  read through the existing crate-split placement reader.
/// Why:
///  Round eight asks each source file's crate and reads no placement rule of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placements = { rowOf(pathUnderSource: string): { readonly row?: PlacementRow } };
/// ```
pub struct SplitPrintedManifestNamesPlacement {
    /// The existing placement reader over this tree's rows.
    placements: Placements,
}

/// The methods that answer the crate and the placement a printed manifest name stands in.
impl SplitPrintedManifestNamesPlacement {
    /// What:
    ///  The crate the placement gives one source file.
    /// Why:
    ///  A file in a lifted library keeps its own byte-test line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placements.rowOf(pathUnderSource).row?.crate;
    /// ```
    pub fn placed_crate_of(
        &self,
        path_under_source: &str,
    ) -> Option<String> {
        return self
            .placements
            .row_of(path_under_source)
            .map(|row| return row.crate_name);
    }
}

/// What:
///  Read the placement of every file of one crate through the existing modules.
/// Why:
///  The narrow boundary keeps the placement order and paths in their existing reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data = placementDataOf({ root });
/// const placements = placementsIn({ data, tree: placementTreeOf({ sources, sourceRoot }) });
/// ```
pub fn placement_of(
    root: &Path,
    sources: &RepairCrateSources,
    source_root: &Path,
) -> Result<SplitPrintedManifestNamesPlacement, SplitPrintedManifestNamesReadError> {
    // The plan's placement data, read through the existing reader.
    let data = placement_data_of(root).map_err(SplitPrintedManifestNamesReadError::new)?;
    // Each source's path under the crate's `src` folder.
    let mut relative_files: Vec<String> = Vec::new();
    // Each source's text keyed by its path under `src`.
    let mut relative_texts: BTreeMap<String, String> = BTreeMap::new();
    for source in &sources.sources {
        let relative: String = name_in_tree(source_root, Path::new(source.as_str()));
        let text: String = sources.texts.get(source).cloned().unwrap_or_default();
        let _ = relative_texts.insert(relative.clone(), text);
        relative_files.push(relative);
    }
    // The program crate's manifest text, empty when the fixture holds none.
    let crate_root: PathBuf = root.join("package/git-policy/cli");
    let manifest_text: String = the_crates_manifest(crate_root.as_path())
        .map_err(SplitPrintedManifestNamesReadError::new)?;
    let placements: Placements = Placements::new(
        data,
        &relative_files,
        &relative_texts,
        manifest_text.as_str(),
    );
    return Ok(SplitPrintedManifestNamesPlacement {
        placements,
    });
}

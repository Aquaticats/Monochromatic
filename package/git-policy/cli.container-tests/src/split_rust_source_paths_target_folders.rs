//! What:
//!  Where each target folder of the plan's data stands after the move,
//!  read from the group record that names each shelf.
//! Why:
//!  A row names only a target folder's own name,
//!  while a moved file stands at the shelf path or the lifted library's spelled folder.
//!  The group file is a goal,
//!  and a missing or broken key is a named refusal rather than an empty shelf.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-where-each-target-folder-stands.ts
//! ```

/// Import the shared target shelf record already used by crate-loop placement.
use crate::crate_loop_placement_data::TargetStands;
/// Import the placement row type shared by the crate-split placement readings.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import ordered maps and sets for shelves and libraries.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import path types for the repository root.
use std::path::Path;

/// What:
///  The group file path every refusal names.
/// Why:
///  Reuse the crate-loop reader's constant for this one decision file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_GROUP_OF_EACH_TARGET_FOLDER = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';
/// ```
pub const THE_GROUP_OF_EACH_TARGET_FOLDER: &str = crate::crate_loop_placement_data::GROUPS_FILE;

/// What:
///  The member that holds one row for each target folder.
/// Why:
///  A group file without this member cannot say where a folder stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TARGET_FOLDERS = 'target_folders';
/// ```
const TARGET_FOLDERS: &str = "target_folders";

/// What:
///  The member that holds one row for each crate name.
/// Why:
///  A group file without this member cannot say which libraries lift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARIES = 'libraries';
/// ```
const LIBRARIES: &str = "libraries";

/// What:
///  The member of a target folder row naming its shelf.
/// Why:
///  This shelf word is the path segment a program folder stands under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDS_UNDER = 'stands_under';
/// ```
const STANDS_UNDER: &str = "stands_under";

/// What:
///  The member of a library row naming its spelled folder.
/// Why:
///  A lifted library's files stand under this folder inside its own crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPELLED_AS = 'spelled_as';
/// ```
const SPELLED_AS: &str = "spelled_as";

/// What:
///  The member of a library row saying whether the split lifts it.
/// Why:
///  Only a lifted library gets its own spelled folder;
///  a folded crate stays in the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDS = 'stands';
/// ```
const STANDS: &str = "stands";

/// What:
///  The library row word that marks a lifted library.
/// Why:
///  Any other wording folds the library into the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED = 'lifted';
/// ```
const LIFTED: &str = "lifted";

/// What:
///  Where one target folder stands inside its crate.
/// Why:
///  A caller compares a row's folder path,
///  and separately names the missing key when the group file holds no row.
///  Its fields are `String` rather than `&str` because the caller keeps them beside the row it read from a JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetFolderStanding = { folder: string; missing?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TargetFolderStanding {
    /// The folder path inside its crate,
    /// empty for a crate root row.
    pub folder: String,
    /// The `crate/folder` key the group file holds no row for,
    /// when missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// What:
///  Where every target folder of the plan's data stands after the move.
/// Why:
///  The reading answers one standing per row,
///  the crate each spelled folder names,
///  and how many shelves the file holds.
///  The shelves are the shared `TargetStands` record because the crate-loop
///  placement helper already consumes that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereEachTargetFolderStands = { standingOf(row): TargetFolderStanding; crateOfSpelledFolder: Map<string, string>; rows: number };
/// ```
#[derive(Debug, Clone, Default)]
pub struct WhereEachTargetFolderStands {
    /// The shelves,
    /// spelled folders and lifted crates the file holds.
    pub stands: TargetStands,
    /// How many target folder rows the file holds.
    pub rows: usize,
}

/// What:
///  Helpers on the target folder standing map.
/// Why:
///  A caller asks one row standing and reads the spelled folders.
impl WhereEachTargetFolderStands {
    /// What:
    ///  Where one row's target folder stands inside its crate.
    /// Why:
    ///  A lifted library's folder stands at its own name,
    ///  a one-folder entry stands under its own name,
    ///  and a grouped folder stands under its shelf.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standingOf(row);
    /// ```
    pub fn standing_of(
        &self,
        row: &PlacementRow,
    ) -> TargetFolderStanding {
        if row.folder.is_empty() {
            return TargetFolderStanding {
                folder: String::new(),
                missing: None,
            };
        }
        // What: the key the group file writes this target folder under.
        let key: String = format!("{}/{}", row.crate_name, row.folder);
        // What: the shelf the file names for that key.
        let shelf: &String = match self.stands.shelf_of.get(key.as_str()) {
            Some(found) => found,
            None => {
                return TargetFolderStanding {
                    folder: String::new(),
                    missing: Some(key),
                };
            }
        };
        if self.stands.lifted_crates.contains(row.crate_name.as_str()) {
            return TargetFolderStanding {
                folder: row.folder.clone(),
                missing: None,
            };
        }
        // What: the shelf above the folder, empty for a one-folder entry.
        let above: &str = if shelf == &row.folder {
            ""
        } else {
            shelf.as_str()
        };
        // What: the folder path inside its crate.
        let folder: String = if above.is_empty() {
            row.folder.clone()
        } else {
            format!("{above}/{}", row.folder)
        };
        return TargetFolderStanding {
            folder,
            missing: None,
        };
    }

    /// What:
    ///  The crate each spelled folder names,
    ///  for lifted libraries.
    /// Why:
    ///  The crate split maps a file's first folder segment back to its crate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stands.crateOfSpelledFolder;
    /// ```
    pub fn crate_of_spelled_folder(&self) -> &BTreeMap<String, String> {
        return &self.stands.crate_of_spelled_folder;
    }
}

/// What:
///  The outcome of reading the group file for target folder standings.
/// Why:
///  The reader reports either the stands or one refusal sentence,
///  never both,
///  which the row-7 line prints as its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { stands?: WhereEachTargetFolderStands; problem?: string };
/// ```
#[derive(Debug, Clone)]
pub enum WhereEachTargetFolderStandsReading {
    /// The group file answered its target folder standings.
    Stands {
        /// The target folder standings read from the file.
        stands: WhereEachTargetFolderStands,
    },
    /// The group file could not answer,
    /// with the sentence saying why.
    Problem {
        /// The refusal sentence naming what the file lacked.
        problem: String,
    },
}

/// What:
///  One text folded onto one line with whitespace runs as one space.
/// Why:
///  The refusal line puts a parser's message on one line of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// oneLine({ text });
/// ```
fn one_line(text: &str) -> String {
    // What: the non-whitespace words found so far.
    let mut words: Vec<String> = Vec::new();
    // What: where the current word began, or none between words.
    let mut start: Option<usize> = None;
    for (index, character) in text.char_indices() {
        // What: whether this character separates words.
        let separator: bool = matches!(
            character,
            ' ' | '\t' | '\n' | '\r' | '\u{000c}' | '\u{000b}'
        );
        if !separator {
            if start.is_none() {
                start = Some(index);
            }
            continue;
        }
        if let Some(begin) = start {
            words.push(text[begin..index].to_string());
            start = None;
        }
    }
    if let Some(begin) = start {
        words.push(text[begin..].to_string());
    }
    return words.join(" ");
}

/// What:
///  One text member of a JSON row,
///  when the row is an object holding text.
/// Why:
///  A non-text shelf or library member is treated as absent,
///  as the TypeScript reader's `typeof value === 'string'` check does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// textOf({ holder, name });
/// ```
fn text_of(
    holder: &serde_json::Value,
    name: &str,
) -> Option<String> {
    let object = holder.as_object()?;
    let value: &serde_json::Value = object.get(name)?;
    return value.as_str().map(str::to_string);
}

/// What:
///  The named entries of a JSON object,
///  with arrays read by their numeric indexes.
/// Why:
///  JavaScript's `Object.entries` answers both objects and arrays,
///  and `isAnObject` admits arrays too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(value);
/// ```
fn object_members(value: &serde_json::Value) -> Vec<(String, &serde_json::Value)> {
    // What: the key and value pairs found so far.
    let mut members: Vec<(String, &serde_json::Value)> = Vec::new();
    if let Some(object) = value.as_object() {
        for (key, held) in object {
            members.push((key.clone(), held));
        }
        return members;
    }
    if let Some(items) = value.as_array() {
        for (index, held) in items.iter().enumerate() {
            members.push((index.to_string(), held));
        }
    }
    return members;
}

/// What:
///  One named member of a JSON object when its value is an object or array.
/// Why:
///  The TypeScript `memberOf` accepts arrays because they are objects,
///  and refuses a scalar member.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memberOf({ holder, name });
/// ```
fn member_object<'a>(
    holder: &'a serde_json::Value,
    name: &str,
) -> Option<&'a serde_json::Value> {
    let object = holder.as_object()?;
    let value: &serde_json::Value = object.get(name)?;
    if value.is_object() || value.is_array() {
        return Some(value);
    }
    return None;
}

/// What:
///  Read the shelves,
///  spelled folders and lifted crates from one parsed value.
/// Why:
///  Every key this reading needs is asked for,
///  and the first missing key answers a refusal naming its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shelvesIn({ written });
/// ```
fn shelves_in(written: &serde_json::Value) -> Result<WhereEachTargetFolderStands, String> {
    // What: the target folder rows, when the file holds them as an object.
    let target_folders: &serde_json::Value = match member_object(written, TARGET_FOLDERS) {
        Some(found) => found,
        None => {
            return Err(format!(
                "{THE_GROUP_OF_EACH_TARGET_FOLDER} holds no {TARGET_FOLDERS} object"
            ));
        }
    };
    // What: the library rows, when the file holds them as an object.
    let libraries: &serde_json::Value = match member_object(written, LIBRARIES) {
        Some(found) => found,
        None => {
            return Err(format!(
                "{THE_GROUP_OF_EACH_TARGET_FOLDER} holds no {LIBRARIES} object"
            ));
        }
    };
    // What: the shelf each target folder stands under.
    let mut shelf_of: BTreeMap<String, String> = BTreeMap::new();
    for (key, row) in object_members(target_folders) {
        // What: the shelf word this row names, when it holds a text.
        let shelf: Option<String> = text_of(row, STANDS_UNDER);
        let found: String = match shelf {
            Some(text) => text,
            None => {
                return Err(format!(
                    "the row '{key}' of {THE_GROUP_OF_EACH_TARGET_FOLDER} holds no {STANDS_UNDER} text"
                ));
            }
        };
        let _ = shelf_of.insert(key, found);
    }
    // What: the crate each spelled folder names, for lifted libraries.
    let mut crate_of_spelled_folder: BTreeMap<String, String> = BTreeMap::new();
    // What: the crate names the split lifts into packages of their own.
    let mut lifted_crates: BTreeSet<String> = BTreeSet::new();
    for (crate_name, row) in object_members(libraries) {
        // What: the folder this crate's files stand under until its lift.
        let spelled: Option<String> = text_of(row, SPELLED_AS);
        // What: whether the split lifts this crate or folds it in.
        let stands: Option<String> = text_of(row, STANDS);
        let (spelled_text, stands_text) = match (spelled, stands) {
            (Some(spelled_name), Some(stands_name)) => (spelled_name, stands_name),
            _ => {
                return Err(format!(
                    "the library '{crate_name}' of {THE_GROUP_OF_EACH_TARGET_FOLDER} holds no {SPELLED_AS} or no {STANDS} text"
                ));
            }
        };
        if stands_text != LIFTED {
            continue;
        }
        let _ = lifted_crates.insert(crate_name.clone());
        let _ = crate_of_spelled_folder.insert(spelled_text, crate_name);
    }
    // What: how many target folder rows the file holds.
    let rows: usize = shelf_of.len();
    return Ok(WhereEachTargetFolderStands {
        stands: TargetStands {
            shelf_of,
            crate_of_spelled_folder,
            lifted_crates,
        },
        rows,
    });
}

/// What:
///  Read where each target folder of the plan's data stands after the move.
/// Why:
///  The decision file is read from the repository root and its first missing
///  or malformed key becomes the refusal sentence the command prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// whereEachTargetFolderStandsOf({ root });
/// ```
pub fn where_each_target_folder_stands_of(root: &Path) -> WhereEachTargetFolderStandsReading {
    // What: the group decision file under the repository root.
    let document = root.join(THE_GROUP_OF_EACH_TARGET_FOLDER);
    if !document.is_file() {
        return WhereEachTargetFolderStandsReading::Problem {
            problem: format!(
                "no file names the shelf of each target folder at {THE_GROUP_OF_EACH_TARGET_FOLDER}"
            ),
        };
    }
    // What: the file's text, or the refusal naming the unreadable file.
    let text: String = match std::fs::read_to_string(document.as_path()) {
        Ok(read) => read,
        Err(error) => {
            return WhereEachTargetFolderStandsReading::Problem {
                problem: format!(
                    "{THE_GROUP_OF_EACH_TARGET_FOLDER} is not valid JSON: {}",
                    one_line(error.to_string().as_str())
                ),
            };
        }
    };
    // What: the file parsed as JSON, or the refusal naming invalid JSON.
    let parsed: serde_json::Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(error) => {
            return WhereEachTargetFolderStandsReading::Problem {
                problem: format!(
                    "{THE_GROUP_OF_EACH_TARGET_FOLDER} is not valid JSON: {}",
                    one_line(error.to_string().as_str())
                ),
            };
        }
    };
    // What: whether the parsed value is an object or an array, as TS's guard sees it.
    if !parsed.is_object() && !parsed.is_array() {
        return WhereEachTargetFolderStandsReading::Problem {
            problem: format!("{THE_GROUP_OF_EACH_TARGET_FOLDER} is not a JSON object"),
        };
    }
    return match shelves_in(&parsed) {
        Ok(stands) => WhereEachTargetFolderStandsReading::Stands {
            stands,
        },
        Err(problem) => WhereEachTargetFolderStandsReading::Problem {
            problem,
        },
    };
}

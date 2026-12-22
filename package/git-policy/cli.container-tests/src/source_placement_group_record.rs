//! What:
//!  Pure records of the group file the placement reading consumes.
//! Why:
//!  The target-folder path rules read each shelf's kind,
//!  each library's lift state and each row's
//!  `stands_under` and `what_it_holds` sentences.
//!  Reading and validating the group file is owned by the group-record module,
//!  so this file carries only the record shapes the placement cycle takes as input.
//!  Captured from `the-group-of-each-target-folder-what-the-record-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type TheGroupOfEachTargetFolder = { shelves: Map<string, Shelf>; libraries: Map<string, Library>; rows: Map<string, TargetRow> };
//! ```

/// Import sorted maps for deterministic record order.
use std::collections::BTreeMap;

/// Whether a shelf is a group of folders or an entry of one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShelfKind = 'group' | 'entry';
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShelfKind {
    /// A group shelf adds its own folder to its children.
    Group,
    /// An entry shelf places its folder directly in the source root.
    Entry,
}

/// One shelf:
/// its kind,
/// purpose sentence and child folder names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shelf = { kind: ShelfKind; purpose: string; children: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    /// Whether the shelf groups folders or names one entry folder.
    pub kind: ShelfKind,
    /// The sentence saying what the shelf is for.
    pub purpose: String,
    /// The folder names the shelf holds.
    pub children: Vec<String>,
}

/// One library crate's spelling and lift state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Library = { spelled_as: string; stands: string; holds_target_folders: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    /// The folder name the library is spelled as.
    pub spelled_as: String,
    /// Whether the library is lifted or folded into the program.
    pub stands: String,
    /// Whether the data places a target folder under the library.
    pub holds_target_folders: bool,
}

/// One target folder's row in the group file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetRow = { crate: string; folder: string; stands_under: string; why: string; what_it_holds?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRow {
    /// The crate the folder belongs to.
    pub crate_name: String,
    /// The folder's own name.
    pub folder: String,
    /// The shelf the folder stands under.
    pub stands_under: String,
    /// The sentence saying why the folder stands there.
    pub why: String,
    /// The sentence the folder's new index opens with,
    /// when present.
    pub what_it_holds: Option<String>,
}

/// The group file as the placement cycle reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheGroupOfEachTargetFolder = { shelves: Map<string, Shelf>; libraries: Map<string, Library>; rows: Map<string, TargetRow> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TheGroupOfEachTargetFolder {
    /// Each shelf by its own name.
    pub shelves: BTreeMap<String, Shelf>,
    /// Each library by its crate name.
    pub libraries: BTreeMap<String, Library>,
    /// Each target folder row by its `crate/folder` key.
    pub rows: BTreeMap<String, TargetRow>,
}
